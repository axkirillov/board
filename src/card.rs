use chrono::{DateTime, Local, NaiveDate, TimeDelta, Utc};
use clap::ValueEnum;
use serde::{Deserialize, Serialize};

pub const NOTE: &str = "Note";

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Todo,
    Progress,
    Review,
    Done,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Column {
    Todo,
    Blocked,
    Progress,
    Review,
    Done,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Card {
    pub key: String,
    pub title: String,
    pub status: Status,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub priority: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub blockers: Vec<String>,
    #[serde(default)]
    pub flagged: bool,
    #[serde(default)]
    pub updated: Option<DateTime<Utc>>,
    #[serde(default)]
    pub finished: Option<DateTime<Utc>>,
    #[serde(default)]
    pub when: String,
}

impl Card {
    pub fn is_note(&self) -> bool {
        self.kind == NOTE
    }

    pub fn is_blocked(&self) -> bool {
        self.status == Status::Todo && (self.flagged || !self.blockers.is_empty())
    }

    pub fn column(&self) -> Column {
        match self.status {
            Status::Todo if self.is_blocked() => Column::Blocked,
            Status::Todo => Column::Todo,
            Status::Progress => Column::Progress,
            Status::Review => Column::Review,
            Status::Done => Column::Done,
        }
    }

    pub fn matches(&self, words: &str) -> bool {
        let hay = format!("{} {} {}", self.key, self.title, self.kind).to_lowercase();
        words.to_lowercase().split_whitespace().all(|word| hay.contains(word))
    }

    pub fn dated(&self, now: DateTime<Local>) -> String {
        if !self.when.is_empty() {
            return self.when.clone();
        }
        match (self.finished, self.updated) {
            (Some(finished), _) if self.status == Status::Done => {
                let finished = finished.with_timezone(&Local);
                let today = finished.date_naive() == now.date_naive();
                finished.format(if today { "Finished at %H:%M" } else { "Finished %-d %b" }).to_string()
            }
            (_, Some(updated)) if self.is_note() => format!("Written {}", ago(updated, now)),
            (_, Some(updated)) => format!("Updated {}", ago(updated, now)),
            _ => String::new(),
        }
    }
}

pub fn ago(then: DateTime<Utc>, now: DateTime<Local>) -> String {
    let past = now.signed_duration_since(then);
    if past < TimeDelta::minutes(1) {
        "just now".into()
    } else if past < TimeDelta::hours(1) {
        format!("{}m ago", past.num_minutes())
    } else if past < TimeDelta::days(1) {
        format!("{}h ago", past.num_hours())
    } else {
        format!("{}d ago", past.num_days())
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Since {
    Today,
    Yesterday,
    Week,
    Month,
    All,
    Day(NaiveDate),
}

impl Since {
    pub fn title(self) -> String {
        match self {
            Since::Today => "Today".into(),
            Since::Yesterday => "Yesterday".into(),
            Since::Week => "7 days".into(),
            Since::Month => "30 days".into(),
            Since::All => "All".into(),
            Since::Day(day) => day.to_string(),
        }
    }

    pub fn next(self) -> Self {
        match self {
            Since::Today => Since::Yesterday,
            Since::Yesterday => Since::Week,
            Since::Week => Since::Month,
            Since::Month => Since::All,
            Since::All | Since::Day(_) => Since::Today,
        }
    }

    pub fn holds(self, card: &Card, now: DateTime<Local>) -> bool {
        let Some(finished) = card.finished.filter(|_| card.status == Status::Done) else { return true };
        let day = finished.with_timezone(&Local).date_naive();
        let today = now.date_naive();
        match self {
            Since::Today => day == today,
            Since::Yesterday => day == today - TimeDelta::days(1),
            Since::Week => day > today - TimeDelta::days(7),
            Since::Month => day > today - TimeDelta::days(30),
            Since::All => true,
            Since::Day(from) => day >= from,
        }
    }
}

impl std::str::FromStr for Since {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        match text {
            "today" => Ok(Since::Today),
            "yesterday" => Ok(Since::Yesterday),
            "7d" => Ok(Since::Week),
            "30d" => Ok(Since::Month),
            "all" => Ok(Since::All),
            day => day
                .parse()
                .map(Since::Day)
                .map_err(|_| "use today, yesterday, 7d, 30d, all or a date like 2027-01-31".into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(status: Status) -> Card {
        serde_json::from_value(serde_json::json!({"key": "SHOP-1", "title": "Fix the footer", "status": status}))
            .unwrap()
    }

    #[test]
    fn only_waiting_tickets_count_as_blocked() {
        let blocked = Card { blockers: vec!["SHOP-2".into()], ..card(Status::Todo) };
        assert_eq!(blocked.column(), Column::Blocked);
        assert_eq!(Card { status: Status::Progress, ..blocked }.column(), Column::Progress);
        assert_eq!(Card { flagged: true, ..card(Status::Todo) }.column(), Column::Blocked);
    }

    #[test]
    fn ranges_follow_the_calendar() {
        let now = Local::now();
        let finished = |days| Card {
            finished: Some((now - TimeDelta::days(days)).with_timezone(&Utc)),
            ..card(Status::Done)
        };
        assert!(Since::Today.holds(&finished(0), now) && !Since::Today.holds(&finished(2), now));
        assert!(Since::Week.holds(&finished(5), now) && !Since::Week.holds(&finished(9), now));
        assert!(Since::All.holds(&finished(400), now));
        assert_eq!("2027-01-31".parse::<Since>().unwrap().title(), "2027-01-31");
        assert!("soon".parse::<Since>().is_err());
    }
}
