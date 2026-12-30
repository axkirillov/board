use std::{collections::HashSet, path::PathBuf, process::Command};

use chrono::{DateTime, Utc};
use serde::Deserialize;

use crate::{
    card::{Card, Status},
    shell,
};

const PAGE: &str = "100";
const MOST_PAGES: usize = 50;
const FIELDS: &str = "summary,status,issuelinks,priority,issuetype,updated,statuscategorychangedate";
const FLAGGED: &str = "Flagged is not EMPTY";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Reply {
    data: Data,
    page_info: Option<PageInfo>,
}

#[derive(Deserialize)]
struct Data {
    issues: Vec<Issue>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PageInfo {
    has_next_page: bool,
    next_cursor: Option<String>,
}

#[derive(Deserialize)]
struct Issue {
    key: String,
    #[serde(default)]
    summary: String,
    #[serde(default)]
    url: String,
    status: JiraStatus,
    issuetype: Option<Named>,
    priority: Option<Named>,
    updated: Option<String>,
    statuscategorychangedate: Option<String>,
    issuelinks: Option<Vec<Link>>,
}

#[derive(Deserialize)]
struct Named {
    name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct JiraStatus {
    name: String,
    status_category: Category,
}

#[derive(Deserialize)]
struct Category {
    key: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Link {
    #[serde(rename = "type")]
    kind: LinkKind,
    inward_issue: Option<Linked>,
}

#[derive(Deserialize)]
struct LinkKind {
    #[serde(default)]
    inward: String,
}

#[derive(Deserialize)]
struct Linked {
    key: String,
    fields: LinkedFields,
}

#[derive(Deserialize)]
struct LinkedFields {
    status: JiraStatus,
}

impl JiraStatus {
    fn column(&self) -> Status {
        match self.status_category.key.as_str() {
            "done" => Status::Done,
            "new" => Status::Todo,
            _ if self.name.to_lowercase().contains("review") => Status::Review,
            _ => Status::Progress,
        }
    }
}

fn moment(text: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_str(text, "%Y-%m-%dT%H:%M:%S%.f%z").ok().map(|at| at.to_utc())
}

impl Issue {
    fn card(self, flagged: &HashSet<String>) -> Card {
        let status = self.status.column();
        Card {
            status,
            kind: self.issuetype.map(|kind| kind.name).unwrap_or_default(),
            priority: self.priority.map(|priority| priority.name).unwrap_or_default(),
            blockers: self
                .issuelinks
                .unwrap_or_default()
                .into_iter()
                .filter(|link| link.kind.inward == "is blocked by")
                .filter_map(|link| link.inward_issue)
                .filter(|linked| linked.fields.status.column() != Status::Done)
                .map(|linked| linked.key)
                .collect(),
            flagged: flagged.contains(&self.key),
            updated: self.updated.as_deref().and_then(moment),
            finished: self.statuscategorychangedate.as_deref().filter(|_| status == Status::Done).and_then(moment),
            when: String::new(),
            key: self.key,
            title: self.summary,
            url: self.url,
        }
    }
}

fn twg() -> PathBuf {
    let own = std::env::home_dir().map(|home| home.join(".local/bin/twg")).filter(|path| path.exists());
    let on_path = std::env::var_os("PATH")
        .and_then(|paths| std::env::split_paths(&paths).map(|folder| folder.join("twg")).find(|path| path.exists()));
    on_path.or(own).unwrap_or_else(|| "twg".into())
}

fn issues(jql: &str, fields: &str) -> anyhow::Result<Vec<Issue>> {
    let mut found = Vec::new();
    let mut after: Option<String> = None;
    for _ in 0..MOST_PAGES {
        let mut command = Command::new(twg());
        command.args(["jira", "workitem", "query", "--jql", jql, "--fields", fields, "--limit", PAGE]);
        command.args(["--output", "json", "--output-summary", "none"]);
        if let Some(cursor) = &after {
            command.args(["--after", cursor]);
        }
        let reply: Reply = serde_json::from_str(&shell::output(&mut command, "twg")?)?;
        found.extend(reply.data.issues);
        let next = reply.page_info.filter(|page| page.has_next_page).map(|page| page.next_cursor);
        match next {
            None => return Ok(found),
            Some(cursor) => {
                anyhow::ensure!(cursor.is_some() && cursor != after, "Jira did not say where the next page starts");
                after = cursor;
            }
        }
    }
    anyhow::bail!("Jira listed more than {} tickets for {jql}", MOST_PAGES * 100)
}

fn narrowed(jql: &str, by: &str) -> String {
    let end = jql.to_lowercase().rfind("order by").unwrap_or(jql.len());
    format!("({}) AND {by}", jql[..end].trim())
}

pub fn fetch(jql: &str, flagged: Option<&str>) -> anyhow::Result<Vec<Card>> {
    let marked = match flagged.unwrap_or(FLAGGED) {
        "" => HashSet::new(),
        by => issues(&narrowed(jql, by), "status")?.into_iter().map(|issue| issue.key).collect(),
    };
    Ok(issues(jql, FIELDS)?.into_iter().map(|issue| issue.card(&marked)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn narrows_before_the_order() {
        assert_eq!(narrowed("a = 1 OR b = 2 ORDER BY updated DESC", "c = 3"), "(a = 1 OR b = 2) AND c = 3");
        assert_eq!(narrowed("a = 1", "c = 3"), "(a = 1) AND c = 3");
    }

    #[test]
    fn reads_jira_times() {
        assert_eq!(moment("2026-12-30T15:05:40.510+0100").unwrap().to_rfc3339(), "2026-12-30T14:05:40.510+00:00");
    }
}
