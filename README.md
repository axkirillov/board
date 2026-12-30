# board

A kanban window for your tickets, written in Rust with [GPUI](https://www.gpui.rs).

This is a prototype. It shows tickets from a JSON file and nothing it does leaves the window: Start and Open only show a message. A command-line interface and a configuration file that decide which tickets load and what Start does are planned.

## Run it

It has been built on macOS only. `rustup` installs the pinned toolchain on the first build.

```sh
cargo run -- --data example.json
```

Add `--tab blocked` to open the Blocked tab, or `--select SHOP-14` to select a ticket.

## Tabs

- **Board** has the columns To do, In progress, In review and Done.
- **Blocked** has the tickets from To do that cannot be started: those that wait for another ticket, and those that are flagged.

## Tickets

`example.json` is a list of tickets like this one:

```json
{
  "key": "SHOP-14",
  "title": "Move the basket to the new price service",
  "status": "todo",
  "kind": "Task",
  "priority": "Medium",
  "when": "Updated 1d ago",
  "url": "https://example.com/browse/SHOP-14",
  "blockers": ["SHOP-9"],
  "flagged": false
}
```

`status` is `todo`, `progress`, `review` or `done`. `when` is shown as written. `url`, `blockers` and `flagged` can be left out.

## Keys

| Key | What it does |
|---|---|
| Arrow keys, or h j k l | Move between tickets |
| Return | Start or open the ticket |
| / or ⌘F | Find a ticket |
| n | Write a note |
| o | Open the ticket in the browser |
| Escape | Leave the search or the note |
| ⌘1, ⌘2 | Switch between Board and Blocked |

## Pictures without a window

Built with `--features capture`, the program can draw into a file and act on simulated input:

```sh
cargo run --features capture -- --data example.json --step key:down --capture board.png
```

The [Pictures workflow](.github/workflows/pictures.yml) draws the example on every push and keeps the result as an artifact.

## Font

The window uses [Inter](https://rsms.me/inter/), which is included under the [SIL Open Font License](assets/Inter-LICENSE.txt).
