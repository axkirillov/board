use std::collections::{HashMap, HashSet};

use gpui::{Context, FocusHandle, KeyDownEvent, ScrollHandle, Window};

use crate::card::{Card, Column, Turn};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Layout {
    Board,
    Finder,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Browse,
    Find,
    Note,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum Spot {
    Card(usize),
    Group(Turn, String),
    Section(Column),
}

pub struct Group {
    pub name: String,
    pub cards: Vec<usize>,
}

pub struct Started {
    pub turn: Turn,
    pub title: &'static str,
    pub groups: Vec<Group>,
}

impl Started {
    pub fn count(&self) -> usize {
        self.groups.iter().map(|group| group.cards.len()).sum()
    }
}

fn fold_singles(groups: &mut Vec<Group>) {
    groups.sort_by_key(|group| std::cmp::Reverse(group.cards.len()));
    let from = groups.partition_point(|group| group.cards.len() > 1);
    if groups.len() - from > 2 {
        let cards = groups.drain(from..).flat_map(|group| group.cards).collect();
        groups.push(Group { name: SINGLES.into(), cards });
    }
}

const SINGLES: &str = "Others, one each";

pub struct Link {
    pub card: usize,
    pub above: bool,
    pub below: bool,
}

pub const COLUMNS: [Column; 4] = [Column::Todo, Column::Blocked, Column::Started, Column::Done];

pub struct Board {
    pub cards: Vec<Card>,
    pub layout: Layout,
    pub at: Option<Spot>,
    pub mode: Mode,
    pub words: String,
    pub note: String,
    pub message: Option<String>,
    pub open: HashSet<Spot>,
    pub scrolls: HashMap<Column, ScrollHandle>,
    pub focus: FocusHandle,
}

impl Board {
    pub fn new(cards: Vec<Card>, layout: Layout, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let mut board = Self {
            cards,
            layout,
            at: None,
            mode: Mode::Browse,
            words: String::new(),
            note: String::new(),
            message: None,
            open: HashSet::from([Spot::Section(Column::Todo)]),
            scrolls: COLUMNS.into_iter().map(|column| (column, ScrollHandle::new())).collect(),
            focus,
        };
        board.at = board.first();
        board
    }

    #[cfg(feature = "capture")]
    pub fn state(&self) -> String {
        format!(
            "{:?} at={:?} words={:?} shown={} message={}",
            self.layout,
            self.at.as_ref().map(|spot| match spot {
                Spot::Card(index) => self.cards[*index].name().to_string(),
                other => format!("{other:?}"),
            }),
            self.words,
            COLUMNS.iter().map(|column| self.count(*column)).sum::<usize>(),
            self.message.as_deref().unwrap_or("-"),
        )
    }

    pub fn first(&self) -> Option<Spot> {
        self.rows().into_iter().flatten().find(|spot| matches!(spot, Spot::Card(_)))
    }

    pub fn select_key(&mut self, key: &str) {
        let Some(index) = self.cards.iter().position(|card| card.key == key) else { return };
        if self.cards[index].column == Column::Started {
            let home = self.started().into_iter().find_map(|part| {
                let group = part.groups.into_iter().find(|group| group.cards.contains(&index))?;
                Some(Spot::Group(part.turn, group.name))
            });
            self.open.extend(home);
        }
        self.open.insert(Spot::Section(self.cards[index].column));
        self.at = Some(Spot::Card(index));
    }

    pub fn pick(&self, wanted: impl Fn(&Card) -> bool) -> Vec<usize> {
        let shown = |card: &Card| wanted(card) && card.matches(&self.words);
        (0..self.cards.len()).filter(|index| shown(&self.cards[*index])).collect()
    }

    pub fn count(&self, column: Column) -> usize {
        self.pick(|card| card.column == column).len()
    }

    pub fn started(&self) -> Vec<Started> {
        [
            (Turn::Running, "Agent working"),
            (Turn::You, "Waiting for you"),
            (Turn::Others, "Waiting for someone else"),
            (Turn::Date, "Waiting for a date or an event"),
            (Turn::None, "No session"),
        ]
        .into_iter()
        .map(|(turn, title)| {
            let mut groups: Vec<Group> = Vec::new();
            for index in self.pick(|card| card.column == Column::Started && card.turn == turn) {
                let name = &self.cards[index].group;
                match groups.iter_mut().find(|group| &group.name == name) {
                    Some(group) => group.cards.push(index),
                    None => groups.push(Group { name: name.clone(), cards: vec![index] }),
                }
            }
            match turn {
                Turn::Date => groups.sort_by_key(|group| (!group.name.starts_with(char::is_numeric), group.name.clone())),
                _ => fold_singles(&mut groups),
            }
            Started { turn, title, groups }
        })
        .filter(|part| !part.groups.is_empty())
        .collect()
    }

    pub fn chains(&self) -> (Vec<Link>, Vec<usize>) {
        let blocked = self.pick(|card| card.column == Column::Blocked);
        let waits_on = |card: usize, other: usize| {
            self.cards[card].blockers.iter().any(|blocker| blocker.key == self.cards[other].key)
        };
        let root = |card: usize| !blocked.iter().any(|other| waits_on(card, *other));
        let mut links = Vec::new();
        let mut alone = Vec::new();
        for start in blocked.iter().copied().filter(|card| root(*card)) {
            let mut chain = vec![start];
            while let Some(next) =
                blocked.iter().copied().find(|card| !chain.contains(card) && waits_on(*card, chain[chain.len() - 1]))
            {
                chain.push(next);
            }
            if chain.len() == 1 && self.cards[start].blockers.is_empty() {
                alone.push(start);
                continue;
            }
            let last = chain.len() - 1;
            links.extend(chain.into_iter().enumerate().map(|(place, card)| Link {
                card,
                above: place > 0,
                below: place < last,
            }));
        }
        (links, alone)
    }

    pub fn is_open(&self, spot: &Spot) -> bool {
        !self.words.is_empty() || self.open.contains(spot)
    }

    pub fn rows(&self) -> Vec<Vec<Spot>> {
        let cards = |list: Vec<usize>| list.into_iter().map(Spot::Card).collect::<Vec<_>>();
        let (links, alone) = self.chains();
        let blocked = links.into_iter().map(|link| link.card).chain(alone).collect();
        let mut started = Vec::new();
        for part in self.started() {
            for group in part.groups {
                let spot = Spot::Group(part.turn, group.name);
                let open = self.is_open(&spot);
                if self.layout == Layout::Board || self.words.is_empty() {
                    started.push(spot);
                }
                if open {
                    started.extend(cards(group.cards));
                }
            }
        }
        let columns = [
            cards(self.pick(|card| card.column == Column::Todo)),
            cards(blocked),
            started,
            cards(self.pick(|card| card.column == Column::Done)),
        ];
        if self.layout == Layout::Board {
            return columns.into();
        }
        let mut list = Vec::new();
        for (column, spots) in COLUMNS.into_iter().zip(columns) {
            if spots.is_empty() {
                continue;
            }
            let section = Spot::Section(column);
            let open = self.is_open(&section);
            if column != Column::Todo {
                list.push(section);
            }
            if open {
                list.extend(spots);
            }
        }
        vec![list]
    }

    fn place(&self) -> Option<(usize, usize, Vec<Vec<Spot>>)> {
        let rows = self.rows();
        let at = self.at.as_ref()?;
        let found = rows
            .iter()
            .enumerate()
            .find_map(|(column, spots)| spots.iter().position(|spot| spot == at).map(|row| (column, row)))?;
        Some((found.0, found.1, rows))
    }

    fn step(&mut self, by: isize) {
        self.at = match self.place() {
            Some((column, row, rows)) => {
                let last = rows[column].len() as isize - 1;
                Some(rows[column][(row as isize + by).clamp(0, last) as usize].clone())
            }
            None => self.first(),
        };
        self.reveal();
    }

    fn cross(&mut self, by: isize) {
        let Some((column, row, rows)) = self.place() else {
            self.at = self.first();
            return;
        };
        let mut next = column as isize + by;
        while let Some(spots) = usize::try_from(next).ok().and_then(|next| rows.get(next)) {
            if !spots.is_empty() {
                self.at = Some(spots[row.min(spots.len() - 1)].clone());
                return self.reveal();
            }
            next += by;
        }
    }

    pub fn reveal(&mut self) {
        let Some((column, row, rows)) = self.place() else { return };
        let (column, item) = match self.layout {
            Layout::Finder => (Column::Todo, row),
            Layout::Board => (COLUMNS[column], row + self.headings_before(column, &rows[column][row])),
        };
        self.scrolls[&column].scroll_to_item(item);
    }

    fn headings_before(&self, column: usize, spot: &Spot) -> usize {
        match COLUMNS[column] {
            Column::Blocked => {
                let (links, alone) = self.chains();
                usize::from(!links.is_empty())
                    + usize::from(matches!(spot, Spot::Card(index) if alone.contains(index)))
            }
            Column::Started => {
                let turn = match spot {
                    Spot::Card(index) => self.cards[*index].turn,
                    Spot::Group(turn, _) => *turn,
                    Spot::Section(_) => return 0,
                };
                self.started().iter().position(|part| part.turn == turn).map_or(0, |place| place + 1)
            }
            _ => 0,
        }
    }

    pub fn toggle(&mut self, spot: &Spot) {
        if !self.open.remove(spot) {
            self.open.insert(spot.clone());
        }
    }

    pub fn act(&mut self, spot: &Spot, cx: &mut Context<Self>) {
        self.at = Some(spot.clone());
        let Spot::Card(index) = spot else { return self.toggle(spot) };
        let name = self.cards[*index].name().to_string();
        match self.cards[*index].column {
            Column::Todo | Column::Blocked => {
                let card = &mut self.cards[*index];
                card.column = Column::Started;
                card.turn = Turn::Running;
                card.group = "An agent".into();
                self.open.insert(Spot::Group(Turn::Running, "An agent".into()));
                self.message = Some(format!("Prototype: your start command would run for {name}"));
            }
            Column::Started => self.message = Some(format!("Prototype: your open command would run for {name}")),
            Column::Done => cx.open_url(&self.cards[*index].url),
        }
    }

    pub fn action(&self, index: usize) -> &'static str {
        match self.cards[index].column {
            Column::Todo => "Start",
            Column::Blocked => "Start anyway",
            Column::Started => "Open",
            Column::Done => "Open in Jira",
        }
    }

    pub fn show(&mut self, layout: Layout) {
        self.layout = layout;
        self.message = None;
        self.words.clear();
        self.mode = if layout == Layout::Finder { Mode::Find } else { Mode::Browse };
        if self.place().is_none() {
            self.at = self.first();
        }
        self.reveal();
    }

    fn write_note(&mut self, text: String) {
        if !text.trim().is_empty() {
            self.cards.insert(0, Card::note(text.trim().to_string()));
            self.at = Some(Spot::Card(0));
        }
    }

    fn type_key(&mut self, event: &KeyDownEvent) {
        let noting = self.mode == Mode::Note;
        let text = if noting { &mut self.note } else { &mut self.words };
        match event.keystroke.key.as_str() {
            "backspace" => {
                text.pop();
            }
            _ => {
                if let Some(typed) = &event.keystroke.key_char {
                    text.push_str(typed);
                }
            }
        }
        if !noting {
            self.at = self.first();
            self.reveal();
        }
    }

    pub fn on_key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        cx.notify();
        let keys = &event.keystroke;
        self.message = None;
        if keys.modifiers.platform {
            match keys.key.as_str() {
                "q" | "w" => cx.quit(),
                "1" => self.show(Layout::Board),
                "2" => self.show(Layout::Finder),
                "o" => self.open_url(cx),
                "enter" if self.mode == Mode::Find => {
                    let text = std::mem::take(&mut self.words);
                    self.write_note(text);
                }
                _ => {}
            }
            return;
        }
        match (self.mode, keys.key.as_str()) {
            (_, "down") => self.step(1),
            (_, "up") => self.step(-1),
            (Mode::Note, "enter") => {
                self.mode = Mode::Browse;
                let text = std::mem::take(&mut self.note);
                self.write_note(text);
            }
            (_, "enter") => {
                if let Some(spot) = self.at.clone() {
                    self.act(&spot, cx);
                }
            }
            (_, "escape") => {
                self.words.clear();
                self.note.clear();
                if self.layout == Layout::Board {
                    self.mode = Mode::Browse;
                }
                if self.place().is_none() {
                    self.at = self.first();
                }
            }
            (Mode::Browse, "j") => self.step(1),
            (Mode::Browse, "k") => self.step(-1),
            (Mode::Browse, "left" | "h") => self.cross(-1),
            (Mode::Browse, "right" | "l") => self.cross(1),
            (Mode::Browse, "o") => self.open_url(cx),
            (Mode::Browse, "n") => self.mode = Mode::Note,
            (Mode::Browse, "/") => self.mode = Mode::Find,
            (Mode::Browse, _) => {}
            _ => self.type_key(event),
        }
    }

    pub fn open_url(&self, cx: &mut Context<Self>) {
        if let Some(Spot::Card(index)) = self.at
            && !self.cards[index].url.is_empty()
        {
            cx.open_url(&self.cards[index].url);
        }
    }
}
