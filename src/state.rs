use gpui::{Context, FocusHandle, KeyDownEvent, ScrollHandle, Window};

use crate::card::{Card, Status};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Board,
    Blocked,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Browse,
    Find,
    Note,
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
    pub fn new(cards: Vec<Card>, tab: Tab, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let mut board = Self {
            cards,
            tab,
            at: None,
            mode: Mode::Browse,
            words: String::new(),
            note: String::new(),
            message: None,
            scrolls: std::array::from_fn(|_| ScrollHandle::new()),
            focus,
        };
        board.at = board.first();
        board
    }

    #[cfg(feature = "capture")]
    pub fn state(&self) -> String {
        format!(
            "{:?} at={:?} words={:?} shown={:?} message={}",
            self.tab,
            self.at.map(|index| self.cards[index].name()),
            self.words,
            self.rows().iter().map(Vec::len).collect::<Vec<_>>(),
            self.message.as_deref().unwrap_or("-"),
        )
    }

    pub fn pick(&self, lane: Lane) -> Vec<usize> {
        (0..self.cards.len())
            .filter(|index| lane.holds(&self.cards[*index]) && self.cards[*index].matches(&self.words))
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

    pub fn select_key(&mut self, key: &str) {
        let Some(index) = self.cards.iter().position(|card| card.key == key) else { return };
        self.tab = if self.cards[index].is_blocked() { Tab::Blocked } else { Tab::Board };
        self.at = Some(index);
        self.reveal();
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
        let card = &mut self.cards[index];
        let name = card.name().to_string();
        match card.status {
            Status::Todo => {
                card.status = Status::Progress;
                card.when = "Started just now".into();
                self.tab = Tab::Board;
                self.message = Some(format!("Prototype: your start command would run for {name}"));
                self.reveal();
            }
            Status::Progress | Status::Review => {
                self.message = Some(format!("Prototype: your open command would run for {name}"));
            }
            Status::Done => cx.open_url(&card.url),
        }
    }

    pub fn action(&self, index: usize) -> &'static str {
        match self.cards[index].status {
            Status::Todo => "Start",
            Status::Progress | Status::Review => "Open",
            Status::Done => "Open in Jira",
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

    fn write_note(&mut self) {
        let text = std::mem::take(&mut self.note);
        self.mode = Mode::Browse;
        if !text.trim().is_empty() {
            self.words.clear();
            self.cards.insert(0, Card::note(text.trim().to_string()));
            self.at = Some(0);
            self.reveal();
        }
    }

    fn type_key(&mut self, event: &KeyDownEvent) {
        let noting = self.mode == Mode::Note;
        let text = if noting { &mut self.note } else { &mut self.words };
        if event.keystroke.key == "backspace" {
            text.pop();
        } else if let Some(typed) = &event.keystroke.key_char {
            text.push_str(typed);
        }
        if !noting {
            self.settle();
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
                _ => {}
            }
            return;
        }
        match (self.mode, keys.key.as_str()) {
            (Mode::Note, "enter") => self.write_note(),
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
            (_, "down") => self.step(1),
            (_, "up") => self.step(-1),
            (Mode::Browse, "j") => self.step(1),
            (Mode::Browse, "k") => self.step(-1),
            (Mode::Browse, "left" | "h") => self.cross(-1),
            (Mode::Browse, "right" | "l") => self.cross(1),
            (Mode::Browse, "o") => self.open_url(cx),
            (Mode::Browse, "n") => self.begin_note(),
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
