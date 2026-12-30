use std::time::Duration;

use gpui::{
    AsyncApp, Keystroke, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, PlatformInput,
    OperatingSystem, Point, WindowHandle, point, px,
};

use crate::state::Board;

pub async fn run(window: WindowHandle<Board>, target: String, steps: Vec<String>, cx: &mut AsyncApp) {
    travel(window, point(px(1.), px(1.)), None, cx).ok();
    settle(window, cx).await;
    for step in &steps {
        match perform(window, step, cx).await {
            Ok(()) => {
                settle(window, cx).await;
                let state = window.update(cx, |board, _, _| board.state());
                println!("{step:<28} {}", state.unwrap_or_else(|error| format!("{error:#}")));
            }
            Err(error) => eprintln!("{step}: {error:#}"),
        }
    }
    if let Err(error) = save(window, &target, cx) {
        eprintln!("{error:#}");
    }
    cx.update(|cx| cx.quit());
}

async fn settle(window: WindowHandle<Board>, cx: &mut AsyncApp) {
    for _ in 0..3 {
        cx.background_executor().timer(Duration::from_millis(60)).await;
        gpui::AnyWindowHandle::from(window)
            .update(cx, |_, window, cx| {
                window.refresh();
                window.draw(cx).clear(cx);
            })
            .ok();
    }
}

fn save(window: WindowHandle<Board>, path: &str, cx: &mut AsyncApp) -> anyhow::Result<()> {
    let image = gpui::AnyWindowHandle::from(window).update(cx, |_, window, _| window.render_to_image())??;
    image.save(path)?;
    println!("{path}");
    Ok(())
}

async fn perform(window: WindowHandle<Board>, step: &str, cx: &mut AsyncApp) -> anyhow::Result<()> {
    let (kind, value) = step.split_once(':').ok_or_else(|| anyhow::anyhow!("expected kind:value"))?;
    match kind {
        "key" => send_key(window, keystroke(value)?, cx),
        "type" => {
            for letter in value.chars() {
                let key = if letter == ' ' { "space".into() } else { letter.to_string() };
                send_key(window, keystroke(&key)?, cx)?;
            }
            Ok(())
        }
        "click" => click(window, place(value)?, 1, cx),
        "double" => {
            let at = place(value)?;
            click(window, at, 1, cx)?;
            click(window, at, 2, cx)
        }
        "drag" => {
            let (from, to) = value.split_once('>').ok_or_else(|| anyhow::anyhow!("expected x,y>x,y"))?;
            drag(window, place(from)?, place(to)?, cx).await
        }
        "shot" => save(window, value, cx),
        other => anyhow::bail!("unknown step {other}"),
    }
}

fn keystroke(text: &str) -> anyhow::Result<Keystroke> {
    Keystroke::parse_with_os(text, OperatingSystem::Mac).map_err(|error| anyhow::anyhow!("{error}"))
}

fn place(text: &str) -> anyhow::Result<Point<Pixels>> {
    let (x, y) = text.split_once(',').ok_or_else(|| anyhow::anyhow!("expected x,y"))?;
    Ok(point(px(x.parse()?), px(y.parse()?)))
}

fn send_key(window: WindowHandle<Board>, key: Keystroke, cx: &mut AsyncApp) -> anyhow::Result<()> {
    gpui::AnyWindowHandle::from(window).update(cx, |_, window, cx| {
        window.dispatch_keystroke(key, cx);
    })
}

fn send(window: WindowHandle<Board>, event: PlatformInput, cx: &mut AsyncApp) -> anyhow::Result<()> {
    gpui::AnyWindowHandle::from(window).update(cx, |_, window, cx| {
        let _ = window.dispatch_event(event, cx);
    })
}

fn press(window: WindowHandle<Board>, position: Point<Pixels>, click_count: usize, cx: &mut AsyncApp) -> anyhow::Result<()> {
    travel(window, position, None, cx)?;
    send(
        window,
        PlatformInput::MouseDown(MouseDownEvent {
            button: MouseButton::Left,
            position,
            modifiers: Modifiers::default(),
            click_count,
            first_mouse: false,
        }),
        cx,
    )
}

fn release(window: WindowHandle<Board>, position: Point<Pixels>, click_count: usize, cx: &mut AsyncApp) -> anyhow::Result<()> {
    send(
        window,
        PlatformInput::MouseUp(MouseUpEvent {
            button: MouseButton::Left,
            position,
            modifiers: Modifiers::default(),
            click_count,
        }),
        cx,
    )
}

fn travel(
    window: WindowHandle<Board>,
    position: Point<Pixels>,
    pressed_button: Option<MouseButton>,
    cx: &mut AsyncApp,
) -> anyhow::Result<()> {
    send(window, PlatformInput::MouseMove(MouseMoveEvent { position, pressed_button, modifiers: Modifiers::default() }), cx)
}

fn click(window: WindowHandle<Board>, position: Point<Pixels>, click_count: usize, cx: &mut AsyncApp) -> anyhow::Result<()> {
    press(window, position, click_count, cx)?;
    release(window, position, click_count, cx)
}

async fn drag(window: WindowHandle<Board>, from: Point<Pixels>, to: Point<Pixels>, cx: &mut AsyncApp) -> anyhow::Result<()> {
    press(window, from, 1, cx)?;
    for part in 1..=5 {
        let at = from + (to - from) * (part as f32 / 5.);
        travel(window, at, Some(MouseButton::Left), cx)?;
        settle(window, cx).await;
    }
    release(window, to, 1, cx)
}
