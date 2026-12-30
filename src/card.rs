use serde::Deserialize;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Column {
    Todo,
    Blocked,
    Started,
    Done,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Turn {
    Running,
    You,
    Others,
    Date,
    None,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Blocker {
    pub key: String,
    pub title: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Card {
    pub key: String,
    pub title: String,
    pub lead: String,
    pub column: Column,
    pub review: bool,
    pub kind: String,
    pub priority: String,
    pub at: String,
    pub blockers: Vec<Blocker>,
    pub url: String,
    pub turn: Turn,
    pub group: String,
}

impl Card {
    pub fn note(title: String) -> Self {
        Self {
            key: String::new(),
            title,
            lead: String::new(),
            column: Column::Todo,
            review: false,
            kind: "Note".into(),
            priority: String::new(),
            at: String::new(),
            blockers: Vec::new(),
            url: String::new(),
            turn: Turn::None,
            group: String::new(),
        }
    }

    pub fn name(&self) -> &str {
        if self.key.is_empty() { &self.title } else { &self.key }
    }

    pub fn matches(&self, words: &str) -> bool {
        let hay = format!("{} {} {} {}", self.key, self.title, self.group, self.kind).to_lowercase();
        words.to_lowercase().split_whitespace().all(|word| hay.contains(word))
    }
}

pub fn load(path: &str) -> anyhow::Result<Vec<Card>> {
    Ok(serde_json::from_slice(&std::fs::read(path)?)?)
}
