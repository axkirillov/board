use gpui::{
    AnyElement, Context, Div, ElementId, FontWeight, Hsla, SharedString, Stateful, Window, div, prelude::*, px, svg,
};

use crate::{
    menu,
    state::{Board, Lane, Mode, Tab},
    theme,
};

pub fn icon(name: &str, size: f32, color: Hsla) -> AnyElement {
    svg().path(theme::icon_path(name)).size(px(size)).flex_none().text_color(color).into_any_element()
}

pub fn lane_icon(lane: Lane) -> AnyElement {
    match lane {
        Lane::Todo => icon("todo", 14., theme::loud()),
        Lane::Progress => icon("progress", 14., theme::yellow()),
        Lane::Review => icon("review", 14., theme::green()),
        Lane::Done => icon("done", 14., theme::accent()),
        Lane::Waiting => icon("blocked", 14., theme::red()),
        Lane::Flagged => icon("flag", 14., theme::orange()),
    }
}

pub fn dot(kind: &str) -> AnyElement {
    let color = match kind {
        "Bug" => theme::red(),
        "Story" | "Epic" => theme::purple(),
        "Note" => theme::yellow(),
        _ => theme::blue(),
    };
    div().size(px(9.)).flex_none().rounded_full().bg(color).into_any_element()
}

fn outline() -> Div {
    div().flex().flex_none().items_center().h(px(24.)).rounded_full().border(px(0.5)).border_color(theme::chip_line())
}

pub fn chip(mark: AnyElement, name: impl Into<SharedString>) -> Div {
    outline().gap(px(7.)).pl(px(9.)).pr(px(10.)).text_size(px(12.)).child(mark).child(name.into())
}

pub fn priority(name: &str) -> Option<Div> {
    let (mark, color) = match name {
        "Highest" => ("high", theme::orange()),
        "High" => ("high", theme::quiet()),
        "Medium" => ("medium", theme::quiet()),
        "Low" | "Lowest" => ("low", theme::quiet()),
        _ => return None,
    };
    Some(outline().w(px(24.)).justify_center().child(icon(mark, 12., color)))
}

pub fn pill(id: &'static str, name: &'static str, count: Option<usize>, active: bool) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .gap(px(7.))
        .h(px(28.))
        .px(px(12.))
        .rounded_full()
        .border(px(0.5))
        .border_color(theme::chip_line())
        .bg(theme::raised())
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .map(|view| {
            if active {
                view.bg(theme::pill()).text_color(theme::loud())
            } else {
                view.hover(|style| style.bg(theme::pill()))
            }
        })
        .child(name)
        .children(count.map(|count| div().text_color(theme::quiet()).child(count.to_string())))
}

pub fn round(id: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(28.))
        .rounded_full()
        .border(px(0.5))
        .border_color(theme::chip_line())
        .bg(theme::raised())
        .cursor_pointer()
        .hover(|style| style.bg(theme::pill()))
}

pub fn button(id: impl Into<ElementId>, name: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.))
        .h(px(24.))
        .px(px(9.))
        .rounded(px(6.))
        .bg(theme::accent())
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(gpui::white())
        .cursor_pointer()
        .hover(|style| style.bg(theme::accent().opacity(0.85)))
        .child(name)
        .child(div().text_color(gpui::white().opacity(0.65)).child("↵"))
}

pub fn typed(text: &str, hint: &'static str, active: bool) -> impl IntoElement + use<> {
    div()
        .flex()
        .flex_1()
        .items_center()
        .min_w_0()
        .line_height(px(18.))
        .when(!text.is_empty(), |view| view.child(div().text_color(theme::loud()).child(text.to_string())))
        .when(active, |view| view.child(div().flex_none().w(px(1.)).h(px(16.)).mx(px(1.)).bg(theme::loud())))
        .when(text.is_empty(), |view| view.child(hint))
}

impl Board {
    fn toast(&self) -> Option<AnyElement> {
        self.message.clone().or_else(|| self.first_load.then(|| "Loading your tickets".into())).map(|message| {
            div()
                .absolute()
                .bottom(px(24.))
                .left_0()
                .right_0()
                .flex()
                .justify_center()
                .child(
                    div()
                        .px(px(14.))
                        .py(px(9.))
                        .rounded(px(8.))
                        .bg(theme::pill())
                        .border(px(0.5))
                        .border_color(theme::focus_line())
                        .shadow_lg()
                        .text_color(theme::loud())
                        .child(message),
                )
                .into_any_element()
        })
    }
}

impl Render for Board {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .key_context("Board")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .on_action(cx.listener(|board, _: &menu::NewNote, _, cx| {
                board.begin_note();
                cx.notify();
            }))
            .on_action(cx.listener(|board, _: &menu::Find, _, cx| {
                board.mode = Mode::Find;
                cx.notify();
            }))
            .on_action(cx.listener(|board, _: &menu::Refresh, _, cx| board.refresh(true, cx)))
            .on_action(cx.listener(|board, _: &menu::ShowBoard, _, cx| {
                board.show(Tab::Board);
                cx.notify();
            }))
            .on_action(cx.listener(|board, _: &menu::ShowBlocked, _, cx| {
                board.show(Tab::Blocked);
                cx.notify();
            }))
            .relative()
            .size_full()
            .p(px(8.))
            .bg(theme::frame())
            .font_family(theme::FONT)
            .text_size(px(13.))
            .line_height(px(18.))
            .text_color(theme::quiet())
            .child(
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .rounded(px(10.))
                    .border(px(0.5))
                    .border_color(theme::line())
                    .bg(theme::panel())
                    .child(self.heading(cx))
                    .child(self.tabs(cx))
                    .child(self.lanes(cx)),
            )
            .children(self.toast())
    }
}
