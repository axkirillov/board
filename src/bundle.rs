use std::{
    os::unix::process::parent_id,
    path::{Path, PathBuf},
    process::Command,
};

use crate::shell;

const LAUNCHD: u32 = 1;

pub fn opened_from_finder() -> bool {
    parent_id() == LAUNCHD && app().is_some()
}

fn app() -> Option<PathBuf> {
    let program = std::env::current_exe().ok()?.canonicalize().ok()?;
    around(&program).map(Path::to_path_buf)
}

fn around(program: &Path) -> Option<&Path> {
    program.ancestors().find(|folder| folder.extension().is_some_and(|extension| extension == "app"))
}

pub fn hand_over(config: Option<&Path>) -> anyhow::Result<bool> {
    let Some(app) = app().filter(|_| !opened_from_finder()) else { return Ok(false) };
    let mut command = Command::new("/usr/bin/open");
    command.arg(app);
    if let Some(config) = config {
        command.arg("--args").arg("--config").arg(std::path::absolute(config)?);
    }
    shell::output(&mut command, "open").map(|_| true)
}

pub fn complain(error: &anyhow::Error) {
    let script = "on run told\ndisplay alert \"Board could not open\" message (item 1 of told) as critical\nend run";
    Command::new("/usr/bin/osascript").args(["-e", script, &format!("{error:#}")]).status().ok();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_app_around_the_program() {
        assert_eq!(around(Path::new("/A/Board.app/Contents/MacOS/board")), Some(Path::new("/A/Board.app")));
        assert_eq!(around(Path::new("/usr/local/bin/board")), None);
    }
}
