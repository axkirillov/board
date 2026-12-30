use std::{
    path::Path,
    process::{Command, Stdio},
};

use anyhow::Context;

use crate::card::{Card, Status};

pub fn output(command: &mut Command, name: &str) -> anyhow::Result<String> {
    let done = command.stdin(Stdio::null()).output().with_context(|| format!("{name} could not run"))?;
    if done.status.success() {
        return Ok(String::from_utf8(done.stdout)?.trim().to_string());
    }
    let said = String::from_utf8_lossy(&done.stderr);
    let why = said.lines().rev().find(|line| !line.trim().is_empty()).unwrap_or("it gave no reason");
    anyhow::bail!("{name} failed: {}", why.trim())
}

pub fn script(run: &str, folder: &Path) -> Command {
    let mut command = Command::new("/bin/sh");
    command.args(["-c", run]).current_dir(folder);
    command
}

pub fn for_card(run: &str, folder: &Path, card: &Card, target: Option<Status>) -> Command {
    let mut command = script(run, folder);
    command
        .env("BOARD_KEY", &card.key)
        .env("BOARD_TITLE", &card.title)
        .env("BOARD_URL", &card.url)
        .env("BOARD_KIND", &card.kind)
        .env("BOARD_PRIORITY", &card.priority);
    if let Some(target) = target {
        command.env("BOARD_TARGET", format!("{target:?}").to_lowercase());
    }
    command
}
