use std::{
    collections::HashMap,
    fs::File,
    io::Write,
    path::{Path, PathBuf},
    thread,
};

use anyhow::Context;
use chrono::{DateTime, Local, TimeDelta, Utc};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::{
    card::{Card, NOTE, Status, ago},
    config::{Config, Source},
    jira, shell,
};

const NOTE_PREFIX: &str = "NOTE-";

pub struct Book {
    pub config: Config,
    folder: PathBuf,
}

#[derive(Serialize, Deserialize)]
struct Shelf {
    source: String,
    fetched: DateTime<Utc>,
    cards: Vec<Card>,
}

#[derive(Default, Serialize, Deserialize)]
struct Notes {
    last: u64,
    notes: Vec<Note>,
}

#[derive(Serialize, Deserialize)]
struct Note {
    number: u64,
    text: String,
    written: DateTime<Utc>,
}

#[derive(Serialize, Deserialize)]
struct Shift {
    from: Status,
    to: Status,
    at: DateTime<Utc>,
}

type Shifts = HashMap<String, Shift>;

fn read<T: DeserializeOwned + Default>(path: &Path) -> anyhow::Result<T> {
    match std::fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes).with_context(|| format!("{} is damaged", path.display())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(T::default()),
        Err(error) => Err(error).with_context(|| path.display().to_string()),
    }
}

fn write<T: Serialize>(path: &Path, value: &T) -> anyhow::Result<()> {
    let fresh = path.with_extension("new");
    let mut file = File::create(&fresh)?;
    file.write_all(&serde_json::to_vec_pretty(value)?)?;
    file.sync_all()?;
    Ok(std::fs::rename(fresh, path)?)
}

fn number(key: &str) -> Option<u64> {
    key.strip_prefix(NOTE_PREFIX)?.parse().ok()
}

impl Book {
    pub fn open(config: Config) -> anyhow::Result<Self> {
        let folder = config.state()?;
        std::fs::create_dir_all(&folder).with_context(|| folder.display().to_string())?;
        Ok(Self { config, folder })
    }

    pub fn socket(&self) -> PathBuf {
        self.folder.join("window.sock")
    }

    fn change<T: DeserializeOwned + Default + Serialize, R>(
        &self,
        name: &str,
        edit: impl FnOnce(&mut T) -> anyhow::Result<R>,
    ) -> anyhow::Result<R> {
        let lock = File::create(self.folder.join("lock"))?;
        lock.lock()?;
        let path = self.folder.join(name);
        let mut value = read(&path)?;
        let result = edit(&mut value)?;
        write(&path, &value)?;
        Ok(result)
    }

    fn shelves(&self) -> anyhow::Result<Vec<Shelf>> {
        read(&self.folder.join("tickets.json"))
    }

    pub fn has_loaded(&self) -> bool {
        self.shelves().is_ok_and(|shelves| !shelves.is_empty())
    }

    pub fn refresh(&self, everything: bool) -> anyhow::Result<Vec<String>> {
        let shelves = self.shelves()?;
        let now = Utc::now();
        let mut due = Vec::new();
        for source in &self.config.tickets {
            let every = TimeDelta::from_std(source.every()?)?;
            let name = source.name();
            let fresh = shelves.iter().any(|shelf| shelf.source == name && now - shelf.fetched < every);
            if everything || !fresh {
                due.push(source);
            }
        }
        if due.is_empty() {
            return Ok(Vec::new());
        }
        let fetched: Vec<_> = thread::scope(|scope| {
            let running: Vec<_> = due.iter().map(|source| scope.spawn(|| self.fetch(source))).collect();
            running.into_iter().map(|one| one.join().expect("fetching does not panic")).collect()
        });
        let mut problems = Vec::new();
        self.change("tickets.json", |shelves: &mut Vec<Shelf>| {
            for (source, result) in due.iter().zip(fetched) {
                match result {
                    Ok(cards) => {
                        shelves.retain(|shelf| shelf.source != source.name());
                        shelves.push(Shelf { source: source.name(), fetched: now, cards });
                    }
                    Err(error) => problems.push(format!("{error:#}")),
                }
            }
            shelves.retain(|shelf| self.config.tickets.iter().any(|source| source.name() == shelf.source));
            Ok(())
        })?;
        problems.dedup();
        Ok(problems)
    }

    fn fetch(&self, source: &Source) -> anyhow::Result<Vec<Card>> {
        if let Some(jql) = &source.jql {
            return jira::fetch(jql, source.flagged.as_deref());
        }
        let run = source.run.as_deref().unwrap_or_default();
        let said = shell::output(&mut shell::script(run, &self.config.folder), run)?;
        serde_json::from_str(&said).with_context(|| format!("{run} did not print a list of tickets"))
    }

    pub fn cards(&self) -> anyhow::Result<Vec<Card>> {
        let notes: Notes = read(&self.folder.join("notes.json"))?;
        let mut cards: Vec<Card> = notes.notes.iter().rev().map(Note::card).collect();
        let mut places: HashMap<String, usize> = HashMap::new();
        let shelves = self.shelves()?;
        let ordered = self.config.tickets.iter().filter_map(|source| {
            let name = source.name();
            shelves.iter().find(|shelf| shelf.source == name)
        });
        for card in ordered.flat_map(|shelf| &shelf.cards) {
            match places.get(&card.key) {
                None => {
                    places.insert(card.key.clone(), cards.len());
                    cards.push(card.clone());
                }
                Some(place) if card.updated > cards[*place].updated => cards[*place] = card.clone(),
                Some(_) => {}
            }
        }
        let shifts: Shifts = read(&self.folder.join("moves.json"))?;
        let now = Local::now();
        for card in &mut cards {
            if let Some(shift) = shifts.get(&card.key)
                && card.status == shift.from
                && now.signed_duration_since(shift.at) < TimeDelta::hours(1)
            {
                card.status = shift.to;
                card.when = format!("Moved {}", ago(shift.at, now));
            }
        }
        Ok(cards)
    }

    pub fn card(&self, key: &str) -> anyhow::Result<Card> {
        self.cards()?
            .into_iter()
            .find(|card| card.key.eq_ignore_ascii_case(key))
            .with_context(|| format!("{key} is not on the board"))
    }

    fn remember(&self, card: &Card, to: Status) -> anyhow::Result<()> {
        self.change("moves.json", |shifts: &mut Shifts| {
            let now = Utc::now();
            shifts.retain(|_, shift| now - shift.at < TimeDelta::hours(1));
            shifts.insert(card.key.clone(), Shift { from: card.status, to, at: now });
            Ok(())
        })
    }

    pub fn start(&self, key: &str) -> anyhow::Result<String> {
        let card = self.card(key)?;
        anyhow::ensure!(card.status == Status::Todo, "{} was already started", card.key);
        let action = self.config.start.as_ref().context("the configuration has no [start]")?;
        let said = shell::output(&mut shell::for_card(&action.run, &self.config.folder, &card, None), "The start command")?;
        if card.is_note() {
            self.remove_note(&card.key)?;
        } else {
            self.remember(&card, Status::Progress)?;
        }
        Ok(said)
    }

    pub fn open_card(&self, key: &str) -> anyhow::Result<String> {
        let card = self.card(key)?;
        match &self.config.open {
            Some(action) if matches!(card.status, Status::Progress | Status::Review) => {
                shell::output(&mut shell::for_card(&action.run, &self.config.folder, &card, None), "The open command")
            }
            _ => {
                anyhow::ensure!(!card.url.is_empty(), "{} has no page to open", card.key);
                let opener = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
                shell::output(std::process::Command::new(opener).arg(&card.url), opener)
            }
        }
    }

    pub fn shift(&self, key: &str, to: Status) -> anyhow::Result<String> {
        let card = self.card(key)?;
        anyhow::ensure!(!card.is_note(), "{} is a note, so it cannot be moved", card.key);
        anyhow::ensure!(card.status != to, "{} is already there", card.key);
        let action = self.config.shift.as_ref().context("the configuration has no [move]")?;
        let mut command = shell::for_card(&action.run, &self.config.folder, &card, Some(to));
        let said = shell::output(&mut command, "The move command")?;
        self.remember(&card, to)?;
        Ok(said)
    }

    pub fn add_note(&self, text: &str) -> anyhow::Result<String> {
        let text = text.trim();
        anyhow::ensure!(!text.is_empty(), "the note is empty");
        self.change("notes.json", |notes: &mut Notes| {
            notes.last += 1;
            notes.notes.push(Note { number: notes.last, text: text.into(), written: Utc::now() });
            Ok(format!("{NOTE_PREFIX}{}", notes.last))
        })
    }

    pub fn edit_note(&self, key: &str, text: &str) -> anyhow::Result<()> {
        let text = text.trim();
        anyhow::ensure!(!text.is_empty(), "the note is empty; use remove to delete it");
        self.change("notes.json", |notes: &mut Notes| {
            let found = notes.notes.iter_mut().find(|note| Some(note.number) == number(key));
            found.with_context(|| format!("there is no note {key}"))?.text = text.into();
            Ok(())
        })
    }

    pub fn remove_note(&self, key: &str) -> anyhow::Result<()> {
        self.change("notes.json", |notes: &mut Notes| {
            let before = notes.notes.len();
            notes.notes.retain(|note| Some(note.number) != number(key));
            anyhow::ensure!(notes.notes.len() < before, "there is no note {key}");
            Ok(())
        })
    }
}

impl Note {
    fn card(&self) -> Card {
        Card {
            key: format!("{NOTE_PREFIX}{}", self.number),
            title: self.text.clone(),
            status: Status::Todo,
            kind: NOTE.into(),
            priority: String::new(),
            url: String::new(),
            blockers: Vec::new(),
            flagged: false,
            updated: Some(self.written),
            finished: None,
            when: String::new(),
        }
    }
}
