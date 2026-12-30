use std::{collections::HashSet, sync::Arc, time::Duration};

use chrono::Local;
use clap::ValueEnum;
use gpui::{Context, FocusHandle, KeyDownEvent, ScrollHandle, Window, prelude::*};
use serde::{Deserialize, Serialize};

use crate::{
    book::Book,
    card::{Card, Since, Status},
    link::{Call, Reply, Request, View},
};

const TICK: Duration = Duration::from_secs(15);

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Tab {
    #[default]
    Board,
    Blocked,
}

#[derive(Clone, PartialEq, Eq)]
pub enum Mode {
    Browse,
    Find,
    Note,
    Rewrite(String),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lane {
    Todo,
    Progress,
    Review,
    Done,
    Waiting,
    Flagged,
}

impl Lane {
    pub fn title(self) -> &'static str {
        match self {
            Lane::Todo => "To do",
            Lane::Progress => "In progress",
            Lane::Review => "In review",
            Lane::Done => "Done",
            Lane::Waiting => "Waiting for a ticket",
            Lane::Flagged => "Flagged",
        }
    }

    pub fn status(self) -> Status {
        match self {
            Lane::Todo | Lane::Waiting | Lane::Flagged => Status::Todo,
            Lane::Progress => Status::Progress,
            Lane::Review => Status::Review,
            Lane::Done => Status::Done,
        }
    }

    fn holds(self, card: &Card) -> bool {
        match self {
            Lane::Todo => card.status == Status::Todo && !card.is_blocked(),
            Lane::Progress => card.status == Status::Progress,
            Lane::Review => card.status == Status::Review,
            Lane::Done => card.status == Status::Done,
            Lane::Waiting => card.is_blocked() && !card.blockers.is_empty(),
            Lane::Flagged => card.is_blocked() && card.blockers.is_empty(),
        }
    }
}

impl Tab {
    pub fn lanes(self) -> &'static [Lane] {
        match self {
            Tab::Board => &[Lane::Todo, Lane::Progress, Lane::Review, Lane::Done],
            Tab::Blocked => &[Lane::Waiting, Lane::Flagged],
        }
    }
}

pub struct Board {
    pub book: Arc<Book>,
    pub since: Since,
    pub busy: HashSet<String>,
    pub refreshing: bool,
    pub first_load: bool,
    pub trouble: Option<String>,
    pub cards: Vec<Card>,
    pub tab: Tab,
    pub at: Option<usize>,
    pub mode: Mode,
    pub words: String,
    pub note: String,
    pub message: Option<String>,
    pub scrolls: [ScrollHandle; 4],
    pub focus: FocusHandle,
}

impl Board {
    pub fn new(book: Arc<Book>, tab: Tab, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let mut board = Self {
            book,
            since: Since::Today,
            busy: HashSet::new(),
            refreshing: false,
            first_load: false,
            trouble: None,
            cards: Vec::new(),
            tab,
            at: None,
            mode: Mode::Browse,
            words: String::new(),
            note: String::new(),
            message: None,
            scrolls: std::array::from_fn(|_| ScrollHandle::new()),
            focus,
        };
        board.reload();
        board
    }

    pub fn reload(&mut self) {
        let selected = self.at.map(|index| self.cards[index].key.clone());
        match self.book.cards() {
            Ok(cards) => self.cards = cards,
            Err(error) => self.trouble = Some(format!("{error:#}")),
        }
        self.at = selected.and_then(|key| self.cards.iter().position(|card| card.key == key));
        if self.place().is_none() {
            self.at = self.first();
        }
    }

    pub fn refresh(&mut self, everything: bool, cx: &mut Context<Self>) {
        if self.refreshing {
            return;
        }
        self.refreshing = true;
        self.first_load = !self.book.has_loaded();
        cx.notify();
        let book = self.book.clone();
        let work = cx.background_spawn(async move { book.refresh(everything) });
        cx.spawn(async move |board, cx| {
            let result = work.await;
            board.update(cx, |board, cx| {
                board.refreshing = false;
                board.first_load = false;
                board.trouble = match result {
                    Ok(problems) if problems.is_empty() => None,
                    Ok(problems) => Some(problems.join("; ")),
                    Err(error) => Some(format!("{error:#}")),
                };
                board.reload();
                cx.notify();
            })
        })
        .detach();
    }

    pub fn keep_fresh(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |board, cx| {
            while board.update(cx, |board, cx| board.refresh(false, cx)).is_ok() {
                cx.background_executor().timer(TICK).await;
            }
        })
        .detach();
    }

    pub fn answer(&mut self, calls: async_channel::Receiver<Call>, window: &Window, cx: &mut Context<Self>) {
        cx.spawn_in(window, async move |board, cx| {
            while let Ok(call) = calls.recv().await {
                let done = board.update_in(cx, |board, window, cx| {
                    let reply = board.obey(call.request, window, cx);
                    cx.notify();
                    call.answer.send(reply).ok();
                });
                if done.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    fn obey(&mut self, request: Request, window: &mut Window, cx: &mut Context<Self>) -> Reply {
        match request {
            Request::Show => {
                cx.activate(true);
                window.activate_window();
            }
            Request::Reload => self.reload(),
            Request::View => {}
            Request::Tab(tab) => self.show(tab),
            Request::Find(words) => {
                self.words = words;
                self.settle();
            }
            Request::Select(key) => {
                if !self.select_key(&key) {
                    return Err(format!("{key} is not on the board"));
                }
            }
        }
        Ok(self.view())
    }

    fn view(&self) -> View {
        View {
            tab: self.tab,
            selected: self.at.map(|index| self.cards[index].key.clone()),
            words: self.words.clone(),
        }
    }

    #[cfg(feature = "capture")]
    pub fn state(&self) -> String {
        format!(
            "{:?} at={:?} words={:?} shown={:?} message={}",
            self.tab,
            self.at.map(|index| &self.cards[index].key),
            self.words,
            self.rows().iter().map(Vec::len).collect::<Vec<_>>(),
            self.message.as_deref().unwrap_or("-"),
        )
    }

    pub fn pick(&self, lane: Lane) -> Vec<usize> {
        let now = Local::now();
        (0..self.cards.len())
            .filter(|index| {
                let card = &self.cards[*index];
                lane.holds(card) && card.matches(&self.words) && self.since.holds(card, now)
            })
            .collect()
    }

    pub fn blocked(&self) -> usize {
        self.cards.iter().filter(|card| card.is_blocked() && card.matches(&self.words)).count()
    }

    fn rows(&self) -> Vec<Vec<usize>> {
        self.tab.lanes().iter().map(|lane| self.pick(*lane)).collect()
    }

    fn first(&self) -> Option<usize> {
        self.rows().into_iter().flatten().next()
    }

    pub fn select_key(&mut self, key: &str) -> bool {
        let Some(index) = self.cards.iter().position(|card| card.key.eq_ignore_ascii_case(key)) else {
            return false;
        };
        if !self.cards[index].matches(&self.words) {
            self.words.clear();
        }
        if !self.since.holds(&self.cards[index], Local::now()) {
            self.since = Since::All;
        }
        self.tab = if self.cards[index].is_blocked() { Tab::Blocked } else { Tab::Board };
        self.at = Some(index);
        self.reveal();
        true
    }

    pub fn change_range(&mut self) {
        self.since = self.since.next();
        self.settle();
    }

    fn place(&self) -> Option<(usize, usize, Vec<Vec<usize>>)> {
        let rows = self.rows();
        let at = self.at?;
        let (lane, row) = rows
            .iter()
            .enumerate()
            .find_map(|(lane, cards)| cards.iter().position(|card| *card == at).map(|row| (lane, row)))?;
        Some((lane, row, rows))
    }

    fn settle(&mut self) {
        if self.place().is_none() {
            self.at = self.first();
        }
        self.reveal();
    }

    fn step(&mut self, by: isize) {
        self.at = match self.place() {
            Some((lane, row, rows)) => {
                let last = rows[lane].len() as isize - 1;
                Some(rows[lane][(row as isize + by).clamp(0, last) as usize])
            }
            None => self.first(),
        };
        self.reveal();
    }

    fn cross(&mut self, by: isize) {
        let Some((lane, row, rows)) = self.place() else {
            self.at = self.first();
            return;
        };
        let mut next = lane as isize + by;
        while let Some(cards) = usize::try_from(next).ok().and_then(|next| rows.get(next)) {
            if !cards.is_empty() {
                self.at = Some(cards[row.min(cards.len() - 1)]);
                return self.reveal();
            }
            next += by;
        }
    }

    fn reveal(&self) {
        if let Some((lane, row, _)) = self.place() {
            self.scrolls[lane].scroll_to_item(row);
        }
    }

    pub fn act(&mut self, index: usize, cx: &mut Context<Self>) {
        self.at = Some(index);
        let key = self.cards[index].key.clone();
        if self.cards[index].status == Status::Todo {
            self.run(key, "Started", |book, key| book.start(key), cx);
        } else {
            self.run(key, "Opened", |book, key| book.open_card(key), cx);
        }
    }

    pub fn shift(&mut self, key: String, to: Status, cx: &mut Context<Self>) {
        if self.cards.iter().any(|card| card.key == key && card.status != to) {
            self.run(key, "Moved", move |book, key| book.shift(key, to), cx);
        }
    }

    fn run(
        &mut self,
        key: String,
        done: &'static str,
        work: impl FnOnce(&Book, &str) -> anyhow::Result<String> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        if !self.busy.insert(key.clone()) {
            return;
        }
        cx.notify();
        let book = self.book.clone();
        let working = cx.background_spawn({
            let key = key.clone();
            async move { work(&book, &key) }
        });
        cx.spawn(async move |board, cx| {
            let result = working.await;
            board.update(cx, |board, cx| {
                board.busy.remove(&key);
                board.message = Some(match result {
                    Ok(_) => format!("{done} {key}"),
                    Err(error) => format!("{error:#}"),
                });
                board.reload();
                cx.notify();
            })
        })
        .detach();
    }

    pub fn action(&self, index: usize) -> &'static str {
        let busy = self.busy.contains(&self.cards[index].key);
        match self.cards[index].status {
            Status::Todo if busy => "Starting…",
            _ if busy => "Working…",
            Status::Todo => "Start",
            Status::Progress | Status::Review => "Open",
            Status::Done => "Open page",
        }
    }

    pub fn show(&mut self, tab: Tab) {
        self.tab = tab;
        self.message = None;
        self.mode = Mode::Browse;
        self.settle();
    }

    pub fn begin_note(&mut self) {
        self.show(Tab::Board);
        self.mode = Mode::Note;
        self.scrolls[0].scroll_to_item(0);
    }

    fn rewrite_note(&mut self) {
        let Some(card) = self.at.map(|index| &self.cards[index]).filter(|card| card.is_note()) else { return };
        let (key, text) = (card.key.clone(), card.title.clone());
        self.begin_note();
        self.note = text;
        self.mode = Mode::Rewrite(key);
    }

    pub fn write_note(&mut self) {
        let text = std::mem::take(&mut self.note);
        let empty = text.trim().is_empty();
        let result = match std::mem::replace(&mut self.mode, Mode::Browse) {
            Mode::Rewrite(key) if empty => self.book.remove_note(&key).map(|()| None),
            Mode::Rewrite(key) => self.book.edit_note(&key, &text).map(|()| Some(key)),
            _ if empty => Ok(None),
            _ => self.book.add_note(&text).map(Some),
        };
        self.reload();
        match result {
            Ok(Some(key)) => {
                self.select_key(&key);
            }
            Ok(None) => {}
            Err(error) => {
                self.note = text;
                self.mode = Mode::Note;
                self.message = Some(format!("{error:#}"));
            }
        }
    }

    pub fn is_writing(&self) -> bool {
        matches!(self.mode, Mode::Note | Mode::Rewrite(_))
    }

    fn insert(&mut self, text: &str) {
        if self.is_writing() {
            self.note.push_str(text);
        } else {
            self.words.push_str(text);
            self.settle();
        }
    }

    fn type_key(&mut self, event: &KeyDownEvent) {
        if event.keystroke.key == "backspace" {
            if self.is_writing() {
                self.note.pop();
            } else {
                self.words.pop();
                self.settle();
            }
        } else if let Some(typed) = &event.keystroke.key_char {
            self.insert(typed);
        }
    }

    pub fn on_key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        cx.notify();
        let keys = &event.keystroke;
        self.message = None;
        if keys.modifiers.platform {
            match keys.key.as_str() {
                "q" | "w" => cx.quit(),
                "1" => self.show(Tab::Board),
                "2" => self.show(Tab::Blocked),
                "f" => self.mode = Mode::Find,
                "r" => self.refresh(true, cx),
                "v" if self.mode != Mode::Browse => {
                    if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                        self.insert(&text);
                    }
                }
                _ => {}
            }
            return;
        }
        match (&self.mode, keys.key.as_str()) {
            (Mode::Note | Mode::Rewrite(_), "enter") => self.write_note(),
            (_, "enter") => {
                if let Some(index) = self.at {
                    self.act(index, cx);
                }
            }
            (_, "escape") => {
                self.words.clear();
                self.note.clear();
                self.mode = Mode::Browse;
                self.settle();
            }
            (Mode::Browse | Mode::Find, "down") => self.step(1),
            (Mode::Browse | Mode::Find, "up") => self.step(-1),
            (Mode::Browse, "j") => self.step(1),
            (Mode::Browse, "k") => self.step(-1),
            (Mode::Browse, "left" | "h") => self.cross(-1),
            (Mode::Browse, "right" | "l") => self.cross(1),
            (Mode::Browse, "o") => self.open_url(cx),
            (Mode::Browse, "n") => self.begin_note(),
            (Mode::Browse, "e") => self.rewrite_note(),
            (Mode::Browse, "r") => self.refresh(true, cx),
            (Mode::Browse, "d") => self.change_range(),
            (Mode::Browse, "/") => self.mode = Mode::Find,
            (Mode::Browse, _) => {}
            _ => self.type_key(event),
        }
    }

    fn open_url(&self, cx: &mut Context<Self>) {
        if let Some(index) = self.at
            && !self.cards[index].url.is_empty()
        {
            cx.open_url(&self.cards[index].url);
        }
    }
}
