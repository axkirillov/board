# board

A kanban window for your tickets, written in Rust with [GPUI](https://www.gpui.rs). A configuration file decides which tickets load and what happens when you start one. Everything the window does is also a command, so scripts and agents can use it.

## Try it

It has been built on macOS only. `rustup` installs the pinned toolchain on the first build.

```sh
cargo run -- --config example.toml
```

The example uses invented tickets, and its commands only print what they would do.

## Install the app

```sh
scripts/install
```

This builds `Board.app`, puts it into `~/Applications` and links the `board` command into `~/.local/bin`. Write `~/.config/board/config.toml` first, then open Board like any other app.

The app does not see the `PATH` of your terminal, so your commands should use full paths or set `PATH` themselves.

## Configuration

```toml
[[tickets]]
jql = "assignee = currentUser() AND statusCategory != Done ORDER BY Rank ASC"

[[tickets]]
jql = "assignee = currentUser() AND statusCategory = Done AND statusCategoryChangedDate >= -30d"
every = "15m"

[start]
run = "my-start-script \"$BOARD_KEY\""

[open]
run = "my-open-script \"$BOARD_KEY\""

[move]
run = "my-move-script \"$BOARD_KEY\" \"$BOARD_TARGET\""
```

- `[[tickets]]` loads tickets, either from Jira with `jql` or from a command with `run`. You can have several. A ticket found more than once keeps its first place.
  - `jql` needs Atlassian's `twg` command, signed in.
  - `every` says how often to load, such as `30s`, `5m` or `1h`. The default is `5m`.
  - `flagged` is the JQL condition that finds flagged tickets. The default is `Flagged is not EMPTY`; an empty text turns it off.
- `[start]` runs when you start a ticket or a note. A note is removed once it has started.
- `[open]` runs when you open a ticket that is in progress or in review. Without it, the ticket's page opens.
- `[move]` runs when you drag a ticket to another column. Without it, tickets cannot be dragged.
- `state = "path"` at the top of the file changes where notes and loaded tickets are stored. The default is `~/.local/state/board`.

Commands run in the folder of the configuration file. They receive `BOARD_KEY`, `BOARD_TITLE`, `BOARD_URL`, `BOARD_KIND` and `BOARD_PRIORITY`. `[move]` also receives `BOARD_TARGET`, which is `todo`, `progress`, `review` or `done`. A command that fails leaves the ticket where it was, and the window shows the last line of its error output.

After a start or a move, the ticket shows its new column for up to one hour, or until its source reports a change.

## Tickets from a command

The command prints a list of tickets like this one:

```json
[
  {
    "key": "SHOP-14",
    "title": "Move the basket to the new price service",
    "status": "todo",
    "kind": "Task",
    "priority": "Medium",
    "url": "https://example.com/browse/SHOP-14",
    "blockers": ["SHOP-9"],
    "flagged": false,
    "updated": "2026-12-30T14:05:00Z"
  }
]
```

Only `key`, `title` and `status` are required. `status` is `todo`, `progress`, `review` or `done`. A finished ticket can have `finished`, a time like `updated`. `when` replaces the date line with your own text.

## Tabs

- **Board** has the columns To do, In progress, In review and Done. The button on Done changes how far back it goes.
- **Blocked** has the tickets from To do that cannot be started: those that wait for another ticket, and those that are flagged.

## Commands

| Command | What it does |
|---|---|
| `board` | Opens the window, or brings it to the front |
| `board list` | Lists tickets and notes; narrow it with `--column`, `--find` and `--done-since` |
| `board show SHOP-14` | Shows one ticket |
| `board start SHOP-14` | Runs your start command |
| `board open SHOP-14` | Runs your open command, or opens the page |
| `board move SHOP-14 review` | Runs your move command |
| `board note add`, `edit`, `remove`, `list` | Works with notes |
| `board refresh` | Loads every ticket again |
| `board select SHOP-14` | Selects a ticket in the open window |
| `board tab blocked` | Switches the tab in the open window |
| `board find basket` | Searches in the open window; without words it ends the search |
| `board shot board.png` | Draws the board into a file, without a window |

`list`, `show` and `note list` print JSON with `--json`.

## Keys

| Key | What it does |
|---|---|
| Arrow keys, or h j k l | Move between tickets |
| Return | Start or open the ticket |
| / or ⌘F | Find a ticket |
| n or ⌘N | Write a note |
| e | Edit the note; saving it empty removes it |
| o | Open the ticket in the browser |
| d | Change how far back Done goes |
| r or ⌘R | Load every ticket again |
| Escape | Leave the search or the note |
| ⌘1, ⌘2 | Switch between Board and Blocked |

## Font

The window uses [Inter](https://rsms.me/inter/), which is included under the [SIL Open Font License](assets/Inter-LICENSE.txt).
