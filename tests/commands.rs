use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};

use serde_json::{Value, json};

const TWG: &str = r#"#!/bin/sh
here=$(dirname "$0")/..
echo "$*" >> "$here/asked"
[ ! -e "$here/broken" ] || { echo "you are signed out" >&2; exit 1; }
case "$*" in
  *"Flagged is not EMPTY"*) cat "$here/flagged.json" ;;
  *"--after second"*) cat "$here/second.json" ;;
  *) cat "$here/first.json" ;;
esac
"#;

const CONFIG: &str = r#"
state = "state"
[[tickets]]
jql = "assignee = currentUser() ORDER BY updated DESC"
[start]
run = "echo \"$BOARD_KEY|$BOARD_TITLE|$BOARD_KIND|$BOARD_PRIORITY\" >> started; echo begun"
[open]
run = "echo \"$BOARD_KEY\" >> opened"
[move]
run = "echo \"$BOARD_KEY $BOARD_TARGET\" >> moved"
"#;

struct Place(PathBuf);

impl Place {
    fn new(config: &str) -> Self {
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        let count = COUNT.fetch_add(1, Ordering::Relaxed);
        let folder = std::env::temp_dir().join(format!("board-test-{}-{count}", std::process::id()));
        fs::create_dir_all(folder.join("bin")).unwrap();
        let place = Self(folder);
        place.put("config.toml", config);
        place.program("twg", TWG);
        place.program("open", "#!/bin/sh\necho \"$1\" >> \"$(dirname \"$0\")/../pages\"\n");
        place.program("xdg-open", "#!/bin/sh\necho \"$1\" >> \"$(dirname \"$0\")/../pages\"\n");
        let waiting = json!([
            {"type": {"inward": "is blocked by"}, "inwardIssue": issue("SHOP-9", "To Do", "new")},
            {"type": {"inward": "is blocked by"}, "inwardIssue": issue("SHOP-8", "Done", "done")},
            {"type": {"inward": "relates to"}, "inwardIssue": issue("SHOP-7", "To Do", "new")},
            {"type": {"inward": "is blocked by"}, "outwardIssue": issue("SHOP-6", "To Do", "new")}
        ]);
        let mut held = issue("SHOP-2", "To Do", "new");
        held["issuelinks"] = waiting;
        place.page("first.json", &[issue("SHOP-1", "To Do", "new"), held], Some("second"));
        place.page(
            "second.json",
            &[
                issue("SHOP-3", "To Do", "new"),
                issue("SHOP-4", "In Progress", "indeterminate"),
                issue("SHOP-5", "In Review", "indeterminate"),
                issue("SHOP-8", "Done", "done"),
            ],
            None,
        );
        place.page("flagged.json", &[issue("SHOP-3", "To Do", "new")], None);
        place
    }

    fn put(&self, name: &str, text: &str) {
        fs::write(self.0.join(name), text).unwrap();
    }

    fn program(&self, name: &str, text: &str) {
        let path = self.0.join("bin").join(name);
        fs::write(&path, text).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn page(&self, name: &str, issues: &[Value], next: Option<&str>) {
        let reply = json!({
            "data": {"issues": issues},
            "pageInfo": {"hasNextPage": next.is_some(), "nextCursor": next}
        });
        self.put(name, &reply.to_string());
    }

    fn lines(&self, name: &str) -> Vec<String> {
        let text = fs::read_to_string(self.0.join(name)).unwrap_or_default();
        text.lines().map(String::from).collect()
    }

    fn run(&self, args: &[&str]) -> Output {
        let path = std::env::var("PATH").unwrap();
        Command::new(env!("CARGO_BIN_EXE_board"))
            .arg("--config")
            .arg(self.0.join("config.toml"))
            .args(args)
            .env("PATH", format!("{}:{path}", self.0.join("bin").display()))
            .output()
            .unwrap()
    }

    fn says(&self, args: &[&str]) -> String {
        let done = self.run(args);
        assert!(done.status.success(), "{args:?}: {}", String::from_utf8_lossy(&done.stderr));
        String::from_utf8(done.stdout).unwrap().trim().into()
    }

    fn refuses(&self, args: &[&str]) -> String {
        let done = self.run(args);
        assert!(!done.status.success(), "{args:?} should fail");
        String::from_utf8(done.stderr).unwrap()
    }

    fn columns(&self) -> Vec<(String, String)> {
        let listed: Vec<Value> =
            serde_json::from_str(&self.says(&["list", "--done-since", "all", "--json"])).unwrap();
        let text = |card: &Value, field: &str| card[field].as_str().unwrap().to_string();
        listed.iter().map(|card| (text(card, "key"), text(card, "column"))).collect()
    }

    fn column(&self, key: &str) -> String {
        self.columns().into_iter().find(|(other, _)| other == key).unwrap_or_else(|| panic!("{key} is missing")).1
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}

fn issue(key: &str, status: &str, category: &str) -> Value {
    let status = json!({"name": status, "statusCategory": {"key": category}});
    json!({
        "key": key,
        "summary": format!("Title of {key}"),
        "url": format!("https://example.com/browse/{key}"),
        "status": status,
        "fields": {"status": status},
        "issuetype": {"name": "Task"},
        "priority": {"name": "High"},
        "updated": "2026-12-01T10:00:00.000+0100",
        "statuscategorychangedate": "2026-12-01T10:00:00.000+0100",
        "issuelinks": []
    })
}

fn pairs(expected: &[(&str, &str)]) -> Vec<(String, String)> {
    expected.iter().map(|(key, column)| (key.to_string(), column.to_string())).collect()
}

#[test]
fn loads_every_page_into_columns() {
    let place = Place::new(CONFIG);
    let expected = [
        ("SHOP-1", "todo"),
        ("SHOP-2", "blocked"),
        ("SHOP-3", "blocked"),
        ("SHOP-4", "progress"),
        ("SHOP-5", "review"),
        ("SHOP-8", "done"),
    ];
    assert_eq!(place.columns(), pairs(&expected));
    let waiting: Value = serde_json::from_str(&place.says(&["show", "shop-2", "--json"])).unwrap();
    assert_eq!(waiting["blockers"], json!(["SHOP-9"]));
    let flagged: Value = serde_json::from_str(&place.says(&["show", "SHOP-3", "--json"])).unwrap();
    assert_eq!(flagged["flagged"], json!(true));
}

#[test]
fn asks_jira_only_when_needed() {
    let place = Place::new(CONFIG);
    place.says(&["list"]);
    let asked = place.lines("asked");
    assert_eq!(asked.len(), 3, "{asked:?}");
    assert!(asked.iter().any(|line| line.contains("(assignee = currentUser()) AND Flagged is not EMPTY")));
    place.says(&["list"]);
    assert_eq!(place.lines("asked").len(), 3);
    place.says(&["refresh"]);
    assert_eq!(place.lines("asked").len(), 6);
}

#[test]
fn keeps_the_last_tickets_when_jira_fails() {
    let place = Place::new(CONFIG);
    place.says(&["list"]);
    place.put("broken", "");
    assert!(place.refuses(&["refresh"]).contains("you are signed out"));
    assert_eq!(place.columns().len(), 6);
}

#[test]
fn starts_a_ticket_once() {
    let place = Place::new(CONFIG);
    assert_eq!(place.says(&["start", "shop-1"]), "begun");
    assert_eq!(place.lines("started"), ["SHOP-1|Title of SHOP-1|Task|High"]);
    assert_eq!(place.column("SHOP-1"), "progress");
    assert!(place.refuses(&["start", "SHOP-1"]).contains("already started"));
    assert!(place.refuses(&["start", "SHOP-99"]).contains("not on the board"));
    assert_eq!(place.lines("started").len(), 1);
}

#[test]
fn follows_jira_after_a_move() {
    let place = Place::new(CONFIG);
    place.says(&["move", "SHOP-4", "review"]);
    assert_eq!(place.lines("moved"), ["SHOP-4 review"]);
    assert_eq!(place.column("SHOP-4"), "review");
    place.page("second.json", &[issue("SHOP-4", "Done", "done")], None);
    place.says(&["refresh"]);
    assert_eq!(place.column("SHOP-4"), "done");
}

#[test]
fn leaves_the_ticket_when_a_command_fails() {
    let place = Place::new(&CONFIG.replace("echo begun", "echo no room >&2; exit 3"));
    assert!(place.refuses(&["start", "SHOP-1"]).contains("no room"));
    assert_eq!(place.column("SHOP-1"), "todo");
}

#[test]
fn opens_work_or_the_page() {
    let place = Place::new(CONFIG);
    place.says(&["open", "SHOP-4"]);
    place.says(&["open", "SHOP-8"]);
    assert_eq!(place.lines("opened"), ["SHOP-4"]);
    assert_eq!(place.lines("pages"), ["https://example.com/browse/SHOP-8"]);
}

#[test]
fn keeps_notes_until_they_start() {
    let place = Place::new(CONFIG);
    assert_eq!(place.says(&["note", "add", "Ask", "about", "gift", "cards"]), "NOTE-1");
    assert_eq!(place.says(&["note", "add", "Second"]), "NOTE-2");
    place.says(&["note", "edit", "note-1", "Ask about vouchers"]);
    place.says(&["note", "remove", "NOTE-2"]);
    let notes: Vec<Value> = serde_json::from_str(&place.says(&["note", "list", "--json"])).unwrap();
    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0]["title"], "Ask about vouchers");
    assert!(place.refuses(&["move", "NOTE-1", "done"]).contains("cannot be moved"));
    place.says(&["start", "NOTE-1"]);
    assert_eq!(place.lines("started"), ["NOTE-1|Ask about vouchers|Note|"]);
    assert_eq!(place.says(&["note", "list"]), "");
    assert_eq!(place.says(&["note", "add", "Third"]), "NOTE-3");
}

#[test]
fn filters_the_list() {
    let place = Place::new(CONFIG);
    assert_eq!(place.says(&["list", "--column", "review"]), "review    SHOP-5     Title of SHOP-5");
    assert_eq!(place.says(&["list", "--find", "title shop-4"]), "progress  SHOP-4     Title of SHOP-4");
    assert_eq!(place.says(&["list", "--column", "done"]), "");
    assert_eq!(place.says(&["list", "--column", "done", "--done-since", "2026-11-30"]), "done      SHOP-8     Title of SHOP-8");
}

#[test]
fn needs_a_window_to_control() {
    let place = Place::new(CONFIG);
    for args in [["select", "SHOP-1"], ["tab", "blocked"], ["find", "basket"]] {
        assert!(place.refuses(&args).contains("no board window is open"));
    }
}

#[test]
fn runs_the_example() {
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("example.toml");
    let place = Place::new(&fs::read_to_string(example).unwrap());
    place.put("example.json", include_str!("../example.json"));
    assert_eq!(place.columns().len(), 17);
    assert_eq!(place.says(&["start", "SHOP-21"]), "Would start SHOP-21");
}
