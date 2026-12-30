mod book;
mod bundle;
#[cfg(feature = "capture")]
mod capture;
mod card;
mod columns;
mod config;
mod jira;
mod link;
mod menu;
mod parts;
mod shell;
mod state;
mod theme;

use std::{path::PathBuf, sync::Arc};

use anyhow::Context;
use book::Book;
use card::{Card, Column, Since, Status};
use chrono::Local;
use clap::{Parser, Subcommand};
use config::Config;
use gpui::{App, Bounds, Entity, Pixels, Size, TitlebarOptions, Window, WindowBounds, WindowOptions, point, prelude::*, px, size};
use link::{Request, View};
use serde::Serialize;
use state::{Board, Tab};

const WINDOW_SIZE: Size<Pixels> = size(px(1440.), px(900.));

/// A kanban window for your tickets. Without a command it opens the window.
#[derive(Parser)]
#[command(version)]
struct Args {
    /// Configuration file, instead of ~/.config/board/config.toml
    #[arg(long, global = true, env = "BOARD_CONFIG")]
    config: Option<PathBuf>,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// List tickets and notes
    List {
        #[arg(long)]
        column: Option<Column>,
        /// Which finished tickets to list: today, yesterday, 7d, 30d, all or a date
        #[arg(long, default_value = "today")]
        done_since: Since,
        /// Only list tickets that contain these words
        #[arg(long, default_value = "")]
        find: String,
        #[arg(long)]
        json: bool,
    },
    /// Show one ticket or note
    Show {
        key: String,
        #[arg(long)]
        json: bool,
    },
    /// Run your start command for a ticket or note
    Start { key: String },
    /// Run your open command, or open the ticket's page
    Open { key: String },
    /// Run your move command for a ticket
    Move { key: String, status: Status },
    /// Write, change, remove or list notes
    #[command(subcommand)]
    Note(NoteCommand),
    /// Load every ticket again
    Refresh,
    /// Select a ticket in the open window
    Select { key: String },
    /// Switch the tab in the open window
    Tab { tab: Tab },
    /// Search in the open window; no words end the search
    Find { words: Vec<String> },
    /// Draw the board into a PNG file, without opening a window
    #[cfg(feature = "capture")]
    Shot {
        file: String,
        #[arg(long)]
        tab: Option<Tab>,
        #[arg(long)]
        select: Option<String>,
        /// Simulated input such as key:down, type:words, click:x,y or drag:x,y>x,y
        #[arg(long)]
        step: Vec<String>,
    },
}

#[derive(Subcommand)]
enum NoteCommand {
    Add {
        #[arg(required = true)]
        text: Vec<String>,
    },
    Edit {
        key: String,
        #[arg(required = true)]
        text: Vec<String>,
    },
    Remove {
        key: String,
    },
    List {
        #[arg(long)]
        json: bool,
    },
}

#[derive(Serialize)]
struct Listed<'a> {
    #[serde(flatten)]
    card: &'a Card,
    column: Column,
}

fn main() -> anyhow::Result<()> {
    let result = run(Args::parse());
    if let Err(error) = &result
        && bundle::opened_from_finder()
    {
        bundle::complain(error);
    }
    result
}

fn run(args: Args) -> anyhow::Result<()> {
    let chosen = args.config;
    let path = chosen.clone().map_or_else(config::default_path, Ok)?;
    let book = Book::open(Config::load(&path)?)?;
    let Some(command) = args.command else {
        if link::send(&book.socket(), &Request::Show)?.is_some() || bundle::hand_over(chosen.as_deref())? {
            return Ok(());
        }
        return show(book);
    };
    match command {
        Command::List { column, done_since, find, json } => {
            freshen(&book)?;
            let now = Local::now();
            let cards = book.cards()?;
            let listed = cards
                .iter()
                .filter(|card| column.is_none_or(|column| card.column() == column))
                .filter(|card| card.matches(&find) && done_since.holds(card, now));
            print(listed.collect(), json)
        }
        Command::Show { key, json } => {
            freshen(&book)?;
            let card = book.card(&key)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&Listed { column: card.column(), card: &card })?);
            } else {
                describe(&card, &book.cards()?);
            }
            Ok(())
        }
        Command::Start { key } => {
            freshen(&book)?;
            say(&book.start(&key)?);
            tell(&book, Request::Reload)
        }
        Command::Open { key } => {
            freshen(&book)?;
            say(&book.open_card(&key)?);
            Ok(())
        }
        Command::Move { key, status } => {
            freshen(&book)?;
            say(&book.shift(&key, status)?);
            tell(&book, Request::Reload)
        }
        Command::Note(note) => match note {
            NoteCommand::Add { text } => {
                println!("{}", book.add_note(&text.join(" "))?);
                tell(&book, Request::Reload)
            }
            NoteCommand::Edit { key, text } => {
                book.edit_note(&key.to_uppercase(), &text.join(" "))?;
                tell(&book, Request::Reload)
            }
            NoteCommand::Remove { key } => {
                book.remove_note(&key.to_uppercase())?;
                tell(&book, Request::Reload)
            }
            NoteCommand::List { json } => {
                print(book.cards()?.iter().filter(|card| card.is_note()).collect(), json)
            }
        },
        Command::Refresh => {
            let problems = book.refresh(true)?;
            tell(&book, Request::Reload)?;
            anyhow::ensure!(problems.is_empty(), "{}", problems.join("\n"));
            Ok(())
        }
        Command::Select { key } => control(&book, Request::Select(key)),
        Command::Tab { tab } => control(&book, Request::Tab(tab)),
        Command::Find { words } => control(&book, Request::Find(words.join(" "))),
        #[cfg(feature = "capture")]
        Command::Shot { file, tab, select, step } => {
            freshen(&book)?;
            let mut view = link::send(&book.socket(), &Request::View)?.unwrap_or_default();
            if tab.is_some() || select.is_some() {
                view = View { tab: tab.unwrap_or_default(), selected: select, words: String::new() };
            }
            theme::draw_text_as_thin_as_browsers_do();
            capture::run(move |window, cx| build(Arc::new(book), view, window, cx), &file, &step)
        }
    }
}

fn freshen(book: &Book) -> anyhow::Result<()> {
    let problems = book.refresh(false)?;
    if !problems.is_empty() {
        eprintln!("board: some tickets are not up to date: {}", problems.join("; "));
    }
    Ok(())
}

fn say(text: &str) {
    if !text.is_empty() {
        println!("{text}");
    }
}

fn tell(book: &Book, request: Request) -> anyhow::Result<()> {
    link::send(&book.socket(), &request).map(|_| ())
}

fn control(book: &Book, request: Request) -> anyhow::Result<()> {
    link::send(&book.socket(), &request)?.context("no board window is open").map(|_| ())
}

fn name(column: Column) -> String {
    format!("{column:?}").to_lowercase()
}

fn print(cards: Vec<&Card>, json: bool) -> anyhow::Result<()> {
    if json {
        let listed: Vec<_> = cards.iter().map(|card| Listed { column: card.column(), card }).collect();
        println!("{}", serde_json::to_string_pretty(&listed)?);
    } else {
        for card in cards {
            println!("{:<9} {:<10} {}", name(card.column()), card.key, card.title.replace('\n', " "));
        }
    }
    Ok(())
}

fn describe(card: &Card, all: &[Card]) {
    println!("{}  {}", card.key, card.title);
    println!("Column: {}", name(card.column()));
    for (label, value) in [("Kind", &card.kind), ("Priority", &card.priority), ("Page", &card.url)] {
        if !value.is_empty() {
            println!("{label}: {value}");
        }
    }
    say(&card.dated(Local::now()));
    for key in &card.blockers {
        match all.iter().find(|other| other.key == *key) {
            Some(blocker) => println!("Waits for {key} ({}): {}", name(blocker.column()), blocker.title),
            None => println!("Waits for {key}"),
        }
    }
    if card.flagged {
        println!("Flagged");
    }
}

fn build(book: Arc<Book>, view: View, window: &mut Window, cx: &mut App) -> Entity<Board> {
    cx.new(|cx| {
        let mut board = Board::new(book, view.tab, window, cx);
        board.words = view.words;
        if let Some(key) = &view.selected {
            board.select_key(key);
        }
        board
    })
}

fn show(book: Book) -> anyhow::Result<()> {
    let calls = link::listen(&book.socket())?;
    theme::draw_text_as_thin_as_browsers_do();
    gpui_platform::application().with_assets(theme::Icons).run(move |cx: &mut App| {
        cx.text_system().add_fonts(theme::fonts()).expect("the bundled fonts load");
        menu::install(cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, WINDOW_SIZE, cx))),
            titlebar: Some(TitlebarOptions {
                title: Some("Board".into()),
                appears_transparent: true,
                traffic_light_position: Some(point(px(22.), px(23.))),
            }),
            window_min_size: Some(size(px(640.), px(480.))),
            ..Default::default()
        };
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let window = cx.open_window(options, move |window, cx| {
            let board = build(Arc::new(book), View::default(), window, cx);
            board.update(cx, |board, cx| {
                board.keep_fresh(cx);
                board.answer(calls, window, cx);
            });
            board
        });
        cx.activate(true);
        cx.spawn(async move |_| {
            window.await.expect("the window opens");
        })
        .detach();
    });
    Ok(())
}
