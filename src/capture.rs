use std::sync::Arc;

use gpui::{
    AnyWindowHandle, HeadlessAppContext, Keystroke, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, OperatingSystem, Pixels, PlatformInput, Point, WindowHandle, point, px,
};

use crate::{WINDOW_SIZE, state::Board, theme};

pub fn run(
    build: impl FnOnce(&mut gpui::Window, &mut gpui::App) -> gpui::Entity<Board>,
    target: &str,
    steps: &[String],
) -> anyhow::Result<()> {
    let mut cx = HeadlessAppContext::with_platform(
        gpui_platform::current_platform(true).text_system(),
        Arc::new(theme::Icons),
        gpui_platform::current_headless_renderer,
    );
    cx.update(|cx| cx.text_system().add_fonts(theme::fonts()))?;
    let window = cx.open_window(WINDOW_SIZE, build)?;
    let mut stage = Stage { window, cx };
    stage.travel(point(px(1.), px(1.)), None)?;
    stage.settle()?;
    for step in steps {
        stage.perform(step).map_err(|error| error.context(step.clone()))?;
        stage.settle()?;
        println!("{step:<28} {}", stage.state()?);
    }
    stage.save(target)
}

struct Stage {
    window: WindowHandle<Board>,
    cx: HeadlessAppContext,
}

impl Stage {
    fn handle(&self) -> AnyWindowHandle {
        self.window.into()
    }

    fn state(&mut self) -> anyhow::Result<String> {
        let window = self.window;
        self.cx.update(|cx| window.update(cx, |board, _, _| board.state()))
    }

    fn settle(&mut self) -> anyhow::Result<()> {
        for _ in 0..3 {
            self.cx.run_until_parked();
            self.cx.update_window(self.handle(), |_, window, cx| {
                window.refresh();
                window.draw(cx).clear(cx);
            })?;
        }
        Ok(())
    }

    fn save(&mut self, path: &str) -> anyhow::Result<()> {
        self.cx.capture_screenshot(self.handle())?.save(path)?;
        println!("{path}");
        Ok(())
    }

    fn perform(&mut self, step: &str) -> anyhow::Result<()> {
        let (kind, value) = step.split_once(':').ok_or_else(|| anyhow::anyhow!("expected kind:value"))?;
        match kind {
            "key" => self.press_key(value),
            "type" => value.chars().try_for_each(|letter| match letter {
                ' ' => self.press_key("space"),
                letter => self.press_key(&letter.to_string()),
            }),
            "move" => self.travel(place(value)?, None),
            "click" => self.click(place(value)?, 1),
            "double" => {
                let at = place(value)?;
                self.click(at, 1)?;
                self.click(at, 2)
            }
            "shot" => self.save(value),
            other => anyhow::bail!("unknown step {other}"),
        }
    }

    fn press_key(&mut self, text: &str) -> anyhow::Result<()> {
        let key = Keystroke::parse_with_os(text, OperatingSystem::Mac).map_err(|error| anyhow::anyhow!("{error}"))?;
        self.cx.update_window(self.handle(), |_, window, cx| {
            window.dispatch_keystroke(key, cx);
        })
    }

    fn send(&mut self, event: PlatformInput) -> anyhow::Result<()> {
        self.cx.update_window(self.handle(), |_, window, cx| {
            window.dispatch_event(event, cx);
        })
    }

    fn travel(&mut self, position: Point<Pixels>, pressed_button: Option<MouseButton>) -> anyhow::Result<()> {
        self.send(PlatformInput::MouseMove(MouseMoveEvent {
            position,
            pressed_button,
            modifiers: Modifiers::default(),
        }))
    }

    fn click(&mut self, position: Point<Pixels>, click_count: usize) -> anyhow::Result<()> {
        self.travel(position, None)?;
        self.send(PlatformInput::MouseDown(MouseDownEvent {
            button: MouseButton::Left,
            position,
            modifiers: Modifiers::default(),
            click_count,
            first_mouse: false,
        }))?;
        self.send(PlatformInput::MouseUp(MouseUpEvent {
            button: MouseButton::Left,
            position,
            modifiers: Modifiers::default(),
            click_count,
        }))
    }
}

fn place(text: &str) -> anyhow::Result<Point<Pixels>> {
    let (x, y) = text.split_once(',').ok_or_else(|| anyhow::anyhow!("expected x,y"))?;
    Ok(point(px(x.parse()?), px(y.parse()?)))
}
