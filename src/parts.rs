use gpui::{
    AnyElement, ClickEvent, Context, Div, ElementId, FontWeight, HighlightStyle, Hsla, SharedString, Stateful,
    StyledText, Window, div, linear_color_stop, linear_gradient, prelude::*, px, svg,
};

use crate::{
    card::{Card, Turn},
    state::{Board, Layout, Mode, Spot},
    theme,
};

type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut gpui::App)>;

pub fn icon(name: &str, size: f32, color: Hsla) -> impl IntoElement + use<> {
    svg().path(theme::icon_path(name)).size(px(size)).flex_none().text_color(color)
}

pub fn claim(turn: Turn) -> Hsla {
    match turn {
        Turn::Running => theme::green(),
        Turn::You => theme::peach(),
        Turn::Others => theme::lavender(),
        Turn::Date => theme::yellow(),
        Turn::None => theme::quiet(),
    }
}

pub fn with_key(card: &Card) -> StyledText {
    let mut text = card.title.clone();
    let mut marks = Vec::new();
    if !card.key.is_empty() {
        let from = text.len();
        text.push_str(&format!("  {}", card.key.replace('-', "\u{2011}")));
        marks.push((
            from..text.len(),
            HighlightStyle { color: Some(theme::faint()), font_weight: Some(FontWeight::NORMAL), ..Default::default() },
        ));
    }
    if card.priority == "High" {
        let from = text.len();
        text.push_str("  High");
        marks.push((from..text.len(), HighlightStyle { color: Some(theme::peach()), ..Default::default() }));
    }
    StyledText::new(text).with_highlights(marks)
}

pub fn key_chip(name: &'static str, ground: Hsla, ink: Hsla) -> Div {
    div()
        .h(px(18.))
        .min_w(px(18.))
        .px(px(5.))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(px(5.))
        .bg(ground)
        .text_color(ink)
        .text_size(px(11.))
        .font_weight(FontWeight::MEDIUM)
        .child(name)
}

pub fn filled(id: impl Into<ElementId>, name: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .h(px(32.))
        .pl(px(14.))
        .pr(px(8.))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(10.))
        .rounded(px(9.))
        .bg(theme::accent())
        .text_color(theme::ground())
        .text_size(px(14.))
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .hover(|style| style.bg(theme::accent().opacity(0.88)))
        .child(name)
        .child(key_chip("↵", theme::ground().opacity(0.16), theme::ground()))
}

pub fn quiet_button(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Stateful<Div> {
    div()
        .id(id)
        .text_size(px(13.))
        .text_color(theme::reference())
        .cursor_pointer()
        .hover(|style| style.text_color(theme::loud()))
        .child(name.into())
}

pub fn typed(text: &str, hint: &'static str, active: bool, caret: f32) -> impl IntoElement + use<> {
    div()
        .flex()
        .items_center()
        .min_w_0()
        .when(!text.is_empty(), |view| view.child(div().text_color(theme::loud()).child(text.to_string())))
        .when(active, |view| view.child(div().flex_none().w(px(1.5)).h(px(caret)).mx(px(1.)).bg(theme::accent())))
        .when(text.is_empty(), |view| view.child(div().text_color(theme::faint()).child(hint)))
}

pub fn fade(ground: Hsla) -> Div {
    div().absolute().left_0().right_0().bottom_0().h(px(48.)).bg(linear_gradient(
        180.,
        linear_color_stop(ground.opacity(0.), 0.),
        linear_color_stop(ground, 1.),
    ))
}

impl Board {
    pub fn on_spot(
        &self,
        spot: Spot,
        cx: &mut Context<Self>,
    ) -> OnClick {
        Box::new(cx.listener(move |board, event: &ClickEvent, _, cx| {
            board.message = None;
            board.at = Some(spot.clone());
            if !matches!(spot, Spot::Card(_)) {
                board.toggle(&spot);
            } else if event.click_count() > 1 {
                board.act(&spot, cx);
            }
            cx.notify();
        }))
    }

    pub fn act_on(
        &self,
        index: usize,
        cx: &mut Context<Self>,
    ) -> OnClick {
        Box::new(cx.listener(move |board, _, _, cx| {
            cx.stop_propagation();
            board.act(&Spot::Card(index), cx);
            cx.notify();
        }))
    }

    fn toast(&self) -> Option<AnyElement> {
        self.message.clone().map(|message| {
            div()
                .absolute()
                .bottom(px(24.))
                .left_0()
                .right_0()
                .flex()
                .justify_center()
                .child(
                    div()
                        .px(px(16.))
                        .py(px(10.))
                        .rounded(px(10.))
                        .bg(theme::chip())
                        .shadow_lg()
                        .text_size(px(13.))
                        .text_color(theme::loud())
                        .child(message),
                )
                .into_any_element()
        })
    }
}

impl Render for Board {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = match self.layout {
            Layout::Board => self.columns(cx),
            Layout::Finder => self.finder(cx),
        };
        div()
            .key_context("Board")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .relative()
            .size_full()
            .bg(theme::ground())
            .font_family(".SystemUIFont")
            .text_color(theme::quiet())
            .child(content)
            .children(self.toast())
    }
}

impl Board {
    pub fn finding(&self) -> bool {
        self.mode == Mode::Find
    }
}
