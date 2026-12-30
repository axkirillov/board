#[cfg(feature = "capture")]
mod capture;
mod card;
mod columns;
mod finder;
mod parts;
mod state;
mod theme;

use gpui::{App, Bounds, TitlebarOptions, WindowBounds, WindowOptions, point, prelude::*, px, size};
use state::{Board, Layout};

struct Args {
    data: String,
    layout: Layout,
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
        layout: Layout::Board,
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
            "--layout" => {
                parsed.layout = match value()?.as_str() {
                    "board" => Layout::Board,
                    "finder" => Layout::Finder,
                    other => anyhow::bail!("unknown layout {other}: use board or finder"),
                }
            }
            "--select" => parsed.select = Some(value()?),
            "--background" => parsed.background = true,
            "--capture" => parsed.capture = Some(value()?),
            "--step" => parsed.steps.push(value()?),
            other => anyhow::bail!("unknown option {other}"),
        }
    }
    anyhow::ensure!(!parsed.data.is_empty(), "usage: board --data <snapshot.json> [--layout board|finder] [--select <key>] [--background]");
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
            let extent = match args.layout {
                Layout::Board => size(px(1440.), px(900.)),
                Layout::Finder => size(px(780.), px(772.)),
            };
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    extent,
                    cx,
                ))),
                titlebar: Some(TitlebarOptions {
                    title: Some("Board".into()),
                    appears_transparent: true,
                    traffic_light_position: Some(point(px(16.), px(17.))),
                }),
                show: !hidden,
                focus: !quiet,
                window_min_size: Some(size(px(640.), px(480.))),
                ..Default::default()
            };
            let Args { layout, select, capture: target, steps: _steps, .. } = args;
            let window = cx.open_window(options, move |window, cx| {
                cx.new(|cx| {
                    let mut board = Board::new(cards, layout, window, cx);
                    board.show(layout);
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
