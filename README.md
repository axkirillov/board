# board

A kanban window for your tickets, written in Rust with [GPUI](https://www.gpui.rs).

This is a prototype. It shows tickets from a JSON file and nothing it does leaves the window: Start and Open only show a message. A command-line interface and a configuration file that decide which tickets load and what Start does are planned.

## Run it

It has been built on macOS only. `rustup` installs the pinned toolchain on the first build.

```sh
cargo run -- --data example.json
```

`example.json` shows the ticket format. Add `--layout finder` for the compact window, or `--select SHOP-14` to select a ticket.

## Keys

| Key | What it does |
|---|---|
| Arrow keys, or h j k l | Move between tickets |
| Return | Start or open the ticket, or unfold a group |
| / | Find a ticket |
| n | Write a note |
| o | Open the ticket in the browser |
| ⌘1, ⌘2 | Switch between the board and the compact window |

## Pictures without a window

Built with `--features capture`, the program can draw into a file and act on simulated input:

```sh
cargo run --features capture -- --data example.json --step key:down --capture board.png
```
