use serde::Deserialize;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Todo,
    Progress,
    Review,
    Done,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Card {
    pub key: String,
    pub title: String,
    pub status: Status,
    pub kind: String,
    pub priority: String,
    pub when: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub blockers: Vec<String>,
    #[serde(default)]
    pub flagged: bool,
}

impl Card {
    pub fn note(title: String) -> Self {
        Self {
            key: String::new(),
            title,
            status: Status::Todo,
            kind: "Note".into(),
            priority: String::new(),
            when: "Written just now".into(),
            url: String::new(),
            blockers: Vec::new(),
            flagged: false,
        }
    }

    pub fn is_blocked(&self) -> bool {
        self.status == Status::Todo && (self.flagged || !self.blockers.is_empty())
    }

    pub fn name(&self) -> &str {
        if self.key.is_empty() { &self.title } else { &self.key }
    }

    pub fn matches(&self, words: &str) -> bool {
        let hay = format!("{} {} {}", self.key, self.title, self.kind).to_lowercase();
        words.to_lowercase().split_whitespace().all(|word| hay.contains(word))
    }
}

pub fn load(path: &str) -> anyhow::Result<Vec<Card>> {
    Ok(serde_json::from_slice(&std::fs::read(path)?)?)
}
