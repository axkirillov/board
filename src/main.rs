#[cfg(feature = "capture")]
mod capture;
mod card;
mod columns;
mod parts;
mod state;
mod theme;

use gpui::{App, Bounds, TitlebarOptions, WindowBounds, WindowOptions, point, prelude::*, px, size};
use state::{Board, Tab};

struct Args {
    data: String,
    tab: Tab,
    select: Option<String>,
    background: bool,
    #[cfg_attr(not(feature = "capture"), allow(dead_code))]
    capture: Option<String>,
    #[cfg_attr(not(feature = "capture"), allow(dead_code))]
    steps: Vec<String>,
}

fn args() -> anyhow::Result<Args> {
    let mut parsed = Args {
        data: String::new(),
        tab: Tab::Board,
        select: None,
        background: false,
        capture: None,
        steps: Vec::new(),
    };
    let mut words = std::env::args().skip(1);
    while let Some(word) = words.next() {
        let mut value = || words.next().ok_or_else(|| anyhow::anyhow!("{word} needs a value"));
        match word.as_str() {
            "--data" => parsed.data = value()?,
            "--tab" => {
                parsed.tab = match value()?.as_str() {
                    "board" => Tab::Board,
                    "blocked" => Tab::Blocked,
                    other => anyhow::bail!("unknown tab {other}: use board or blocked"),
                }
            }
            "--select" => parsed.select = Some(value()?),
            "--background" => parsed.background = true,
            "--capture" => parsed.capture = Some(value()?),
            "--step" => parsed.steps.push(value()?),
            other => anyhow::bail!("unknown option {other}"),
        }
    }
    anyhow::ensure!(!parsed.data.is_empty(), "usage: board --data <tickets.json> [--tab board|blocked] [--select <key>] [--background]");
    Ok(parsed)
}

fn main() -> anyhow::Result<()> {
    let args = args()?;
    let cards = card::load(&args.data)?;
    gpui_platform::application()
        .with_assets(theme::Icons)
        .run(move |cx: &mut App| {
            let hidden = args.capture.is_some();
            let quiet = hidden || args.background;
            cx.text_system().add_fonts(theme::fonts()).expect("the bundled fonts load");
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(1440.), px(900.)),
                    cx,
                ))),
                titlebar: Some(TitlebarOptions {
                    title: Some("Board".into()),
                    appears_transparent: true,
                    traffic_light_position: Some(point(px(22.), px(23.))),
                }),
                show: !hidden,
                focus: !quiet,
                window_min_size: Some(size(px(640.), px(480.))),
                ..Default::default()
            };
            let Args { tab, select, capture: target, steps: _steps, .. } = args;
            let window = cx.open_window(options, move |window, cx| {
                cx.new(|cx| {
                    let mut board = Board::new(cards, tab, window, cx);
                    if let Some(key) = &select {
                        board.select_key(key);
                    }
                    board
                })
            });
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();
            if !quiet {
                cx.activate(true);
            }
            cx.spawn(async move |_cx| {
                let _window = window.await.expect("the window opens");
                #[cfg(feature = "capture")]
                if let Some(path) = target {
                    capture::run(_window, path, _steps, _cx).await;
                }
            })
            .detach();
        });
    Ok(())
}
