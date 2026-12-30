use std::{
    path::{Path, PathBuf},
    time::Duration,
};

use anyhow::Context;
use serde::Deserialize;

const DEFAULT_REFRESH: Duration = Duration::from_secs(5 * 60);

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(skip)]
    pub folder: PathBuf,
    state: Option<PathBuf>,
    #[serde(default)]
    pub tickets: Vec<Source>,
    pub start: Option<Action>,
    pub open: Option<Action>,
    #[serde(rename = "move")]
    pub shift: Option<Action>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub jql: Option<String>,
    pub flagged: Option<String>,
    pub run: Option<String>,
    every: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Action {
    pub run: String,
}

impl Source {
    pub fn name(&self) -> String {
        match (&self.jql, &self.run) {
            (Some(jql), _) => format!("jql: {jql} | flagged: {}", self.flagged.as_deref().unwrap_or_default()),
            (_, Some(run)) => format!("run: {run}"),
            _ => String::new(),
        }
    }

    pub fn every(&self) -> anyhow::Result<Duration> {
        self.every.as_deref().map_or(Ok(DEFAULT_REFRESH), span)
    }

    fn check(&self) -> anyhow::Result<()> {
        anyhow::ensure!(self.jql.is_some() != self.run.is_some(), "each [[tickets]] needs either jql or run");
        anyhow::ensure!(self.flagged.is_none() || self.jql.is_some(), "flagged only works together with jql");
        self.every().map(|_| ())
    }
}

fn span(text: &str) -> anyhow::Result<Duration> {
    let wrong = || anyhow::anyhow!("every = \"{text}\" is not a time like 30s, 5m or 1h");
    let unit = text.chars().last().ok_or_else(wrong)?;
    let count: u64 = text[..text.len() - unit.len_utf8()].parse().map_err(|_| wrong())?;
    let seconds = match unit {
        's' => 1,
        'm' => 60,
        'h' => 60 * 60,
        _ => return Err(wrong()),
    };
    anyhow::ensure!(count > 0, wrong());
    Ok(Duration::from_secs(count * seconds))
}

fn home() -> anyhow::Result<PathBuf> {
    std::env::home_dir().context("the home folder is unknown")
}

fn base(variable: &str, fallback: &str) -> anyhow::Result<PathBuf> {
    match std::env::var_os(variable).filter(|value| !value.is_empty()) {
        Some(value) => Ok(value.into()),
        None => Ok(home()?.join(fallback)),
    }
}

pub fn default_path() -> anyhow::Result<PathBuf> {
    Ok(base("XDG_CONFIG_HOME", ".config")?.join("board/config.toml"))
}

impl Config {
    pub fn load(path: &Path) -> anyhow::Result<Self> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("no configuration could be read from {}", path.display()))?;
        let folder = std::path::absolute(path)?.parent().context("the configuration has no folder")?.to_path_buf();
        Self::parse(&text, folder).with_context(|| path.display().to_string())
    }

    pub fn parse(text: &str, folder: PathBuf) -> anyhow::Result<Self> {
        let config = Self { folder, ..toml::from_str(text)? };
        config.tickets.iter().try_for_each(Source::check)?;
        Ok(config)
    }

    pub fn state(&self) -> anyhow::Result<PathBuf> {
        match &self.state {
            Some(path) => Ok(self.folder.join(path)),
            None => Ok(base("XDG_STATE_HOME", ".local/state")?.join("board")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> anyhow::Result<Config> {
        Config::parse(text, "/somewhere".into())
    }

    #[test]
    fn reads_every_part() {
        let config = parse(
            r#"
            state = "here"
            [[tickets]]
            jql = "assignee = currentUser()"
            every = "30s"
            [[tickets]]
            run = "cat more.json"
            [start]
            run = "echo start"
            [move]
            run = "echo move"
            "#,
        )
        .unwrap();
        assert_eq!(config.state().unwrap(), Path::new("/somewhere/here"));
        assert_eq!(config.tickets[0].every().unwrap(), Duration::from_secs(30));
        assert_eq!(config.tickets[1].every().unwrap(), DEFAULT_REFRESH);
        assert!(config.start.is_some() && config.shift.is_some() && config.open.is_none());
    }

    #[test]
    fn refuses_mistakes() {
        for text in [
            "[[tickets]]",
            "[[tickets]]\njql = 'a'\nrun = 'b'",
            "[[tickets]]\nrun = 'b'\nevery = '5'",
            "[[tickets]]\nrun = 'b'\nevery = '0m'",
            "[[tickets]]\nrun = 'b'\nflagged = 'c'",
            "[strat]\nrun = 'b'",
        ] {
            assert!(parse(text).is_err(), "{text}");
        }
    }
}
