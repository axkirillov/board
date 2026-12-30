#[cfg(feature = "capture")]
mod capture;
mod card;
mod columns;
mod parts;
mod state;
mod theme;

use gpui::{App, Bounds, Entity, Pixels, Size, TitlebarOptions, Window, WindowBounds, WindowOptions, point, prelude::*, px, size};
use state::{Board, Tab};

const WINDOW_SIZE: Size<Pixels> = size(px(1440.), px(900.));

struct Args {
    data: String,
    tab: Tab,
    select: Option<String>,
    #[cfg(feature = "capture")]
    capture: Option<String>,
    #[cfg(feature = "capture")]
    steps: Vec<String>,
}

fn args() -> anyhow::Result<Args> {
    let mut parsed = Args {
        data: String::new(),
        tab: Tab::Board,
        select: None,
        #[cfg(feature = "capture")]
        capture: None,
        #[cfg(feature = "capture")]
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
            #[cfg(feature = "capture")]
            "--capture" => parsed.capture = Some(value()?),
            #[cfg(feature = "capture")]
            "--step" => parsed.steps.push(value()?),
            other => anyhow::bail!("unknown option {other}"),
        }
    }
    anyhow::ensure!(!parsed.data.is_empty(), "usage: board --data <tickets.json> [--tab board|blocked] [--select <key>]");
    Ok(parsed)
}

fn main() -> anyhow::Result<()> {
    let args = args()?;
    theme::draw_text_as_thin_as_browsers_do();
    let cards = card::load(&args.data)?;
    let build = move |window: &mut Window, cx: &mut App| -> Entity<Board> {
        cx.new(|cx| {
            let mut board = Board::new(cards, args.tab, window, cx);
            if let Some(key) = &args.select {
                board.select_key(key);
            }
            board
        })
    };
    #[cfg(feature = "capture")]
    if let Some(target) = &args.capture {
        return capture::run(build, target, &args.steps);
    }
    show(build);
    Ok(())
}

fn show(build: impl FnOnce(&mut Window, &mut App) -> Entity<Board> + 'static) {
    gpui_platform::application().with_assets(theme::Icons).run(move |cx: &mut App| {
        cx.text_system().add_fonts(theme::fonts()).expect("the bundled fonts load");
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
        let window = cx.open_window(options, build);
        cx.activate(true);
        cx.spawn(async move |_| {
            window.await.expect("the window opens");
        })
        .detach();
    });
}
