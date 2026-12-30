use chrono::Local;
use gpui::{AnyElement, ClickEvent, Context, FontWeight, Window, div, prelude::*, px};

use crate::{
    parts::{button, chip, dot, icon, lane_icon, pill, priority, round, typed},
    state::{Board, Lane, Mode, Tab},
    theme,
};

const LANE_WIDTH: f32 = 344.;

#[derive(Clone)]
struct Dragged {
    key: String,
    title: String,
}

impl Render for Dragged {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(300.))
            .p(px(12.))
            .rounded(px(7.))
            .bg(theme::card_active())
            .border(px(0.5))
            .border_color(theme::focus_line())
            .shadow_lg()
            .font_family(theme::FONT)
            .text_size(px(13.))
            .text_color(theme::loud())
            .child(self.title.clone())
    }
}

impl Board {
    pub fn heading(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        div()
            .flex()
            .flex_none()
            .items_center()
            .h(px(44.))
            .pl(px(82.))
            .pr(px(12.))
            .border_b(px(0.5))
            .border_color(theme::line())
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme::loud())
            .child("My tickets")
            .child(div().flex_1())
            .children(self.trouble.clone().map(|trouble| {
                div()
                    .max_w(px(640.))
                    .px(px(12.))
                    .truncate()
                    .text_size(px(12.))
                    .text_color(theme::orange())
                    .child(format!("Not refreshed: {trouble}"))
            }))
            .child(
                div()
                    .id("new-note")
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .h(px(28.))
                    .px(px(8.))
                    .rounded(px(6.))
                    .cursor_pointer()
                    .text_size(px(12.))
                    .text_color(theme::quiet())
                    .hover(|style| style.bg(theme::card()).text_color(theme::loud()))
                    .child(icon("add", 14., theme::quiet()))
                    .child("New note")
                    .on_click(cx.listener(|board, _, _, cx| {
                        board.begin_note();
                        cx.notify();
                    })),
            )
    }

    pub fn tabs(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let finding = self.mode == Mode::Find || !self.words.is_empty();
        div()
            .flex()
            .flex_none()
            .items_start()
            .gap(px(4.))
            .h(px(47.5))
            .pt(px(8.5))
            .px(px(8.))
            .child(pill("board", "Board", None, self.tab == Tab::Board).on_click(cx.listener(|board, _, _, cx| {
                board.show(Tab::Board);
                cx.notify();
            })))
            .child(pill("blocked", "Blocked", Some(self.blocked()), self.tab == Tab::Blocked).on_click(cx.listener(
                |board, _, _, cx| {
                    board.show(Tab::Blocked);
                    cx.notify();
                },
            )))
            .child(div().flex_1())
            .child(
                round("refresh")
                    .child(icon("refresh", 14., if self.refreshing { theme::accent() } else { theme::quiet() }))
                    .on_click(cx.listener(|board, _, _, cx| board.refresh(true, cx))),
            )
            .child(
                round("find")
                    .when(finding, |view| {
                        view.w(px(260.)).justify_start().px(px(10.)).gap(px(8.))
                    })
                    .child(icon("find", 14., theme::quiet()))
                    .when(finding, |view| {
                        view.child(typed(&self.words, "Find a ticket", self.mode == Mode::Find))
                    })
                    .on_click(cx.listener(|board, _, _, cx| {
                        board.mode = Mode::Find;
                        cx.notify();
                    })),
            )
    }

    pub fn lanes(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let lanes: Vec<_> =
            self.tab.lanes().iter().enumerate().map(|(place, lane)| self.lane(place, *lane, cx)).collect();
        div()
            .id("lanes")
            .flex_1()
            .min_h_0()
            .flex()
            .gap(px(8.))
            .px(px(8.))
            .overflow_x_scroll()
            .children(lanes)
    }

    fn lane(&self, place: usize, lane: Lane, cx: &mut Context<Self>) -> AnyElement {
        let cards = self.pick(lane);
        let noting = lane == Lane::Todo && self.is_writing();
        let movable = self.tab == Tab::Board && self.book.config.shift.is_some();
        div()
            .flex()
            .flex_none()
            .flex_col()
            .w(px(LANE_WIDTH))
            .h_full()
            .rounded_t(px(8.))
            .bg(theme::lane())
            .when(movable, |view| {
                view.drag_over::<Dragged>(|style, _, _, _| style.bg(theme::card()))
                    .on_drop(cx.listener(move |board, dragged: &Dragged, _, cx| {
                        board.shift(dragged.key.clone(), lane.status(), cx);
                    }))
            })
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .h(px(45.))
                    .pl(px(14.))
                    .pr(px(8.))
                    .child(lane_icon(lane))
                    .child(
                        div()
                            .pl(px(10.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme::loud())
                            .child(lane.title()),
                    )
                    .child(div().pl(px(9.)).child(cards.len().to_string()))
                    .child(div().flex_1())
                    .when(lane == Lane::Done, |view| {
                        view.child(
                            div()
                                .id("range")
                                .flex()
                                .items_center()
                                .h(px(24.))
                                .px(px(8.))
                                .rounded(px(6.))
                                .text_size(px(12.))
                                .cursor_pointer()
                                .hover(|style| style.bg(theme::card()).text_color(theme::loud()))
                                .child(self.since.title())
                                .on_click(cx.listener(|board, _, _, cx| {
                                    board.change_range();
                                    cx.notify();
                                })),
                        )
                    })
                    .when(lane == Lane::Todo, |view| {
                        view.child(
                            div()
                                .id("add")
                                .flex()
                                .items_center()
                                .justify_center()
                                .size(px(28.))
                                .rounded(px(6.))
                                .cursor_pointer()
                                .hover(|style| style.bg(theme::card()))
                                .child(icon("add", 14., theme::quiet()))
                                .on_click(cx.listener(|board, _, _, cx| {
                                    board.begin_note();
                                    cx.notify();
                                })),
                        )
                    }),
            )
            .child(
                div()
                    .id(lane.title())
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .gap(px(7.))
                    .pt(px(9.5))
                    .pb(px(24.))
                    .px(px(8.5))
                    .overflow_y_scroll()
                    .track_scroll(&self.scrolls[place])
                    .when(noting, |view| view.child(self.composer(cx)))
                    .children(cards.into_iter().map(|index| self.card(index, cx)).collect::<Vec<_>>()),
            )
            .into_any_element()
    }

    fn composer(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        div()
            .flex_none()
            .p(px(12.))
            .rounded(px(7.))
            .bg(theme::card_active())
            .border(px(0.5))
            .border_color(theme::focus_line())
            .child(typed(&self.note, "Write a note", true))
            .child(div().flex().justify_end().pt(px(14.)).child(button("save", "Save").on_click(cx.listener(
                |board, _, _, cx| {
                    board.write_note();
                    cx.notify();
                },
            ))))
    }

    fn card(&self, index: usize, cx: &mut Context<Self>) -> AnyElement {
        let card = &self.cards[index];
        let at = !self.is_writing() && self.at == Some(index);
        let busy = self.busy.contains(&card.key);
        let movable = self.tab == Tab::Board && self.book.config.shift.is_some() && !card.is_note();
        let status = Tab::Board
            .lanes()
            .iter()
            .copied()
            .find(|lane| lane.status() == card.status)
            .expect("every status has a column");
        let dragged = Dragged { key: card.key.clone(), title: card.title.clone() };
        div()
            .id(("card", index))
            .group("card")
            .relative()
            .flex_none()
            .pt(px(8.))
            .pb(px(11.5))
            .pl(px(8.))
            .pr(px(12.))
            .rounded(px(7.))
            .bg(if at { theme::card_active() } else { theme::card() })
            .border(px(0.5))
            .border_color(if at { theme::focus_line() } else { theme::line() })
            .hover(|style| style.bg(theme::card_active()))
            .when(movable, |view| {
                view.on_drag(dragged, |dragged, _, _, cx| {
                    let dragged = dragged.clone();
                    cx.new(|_| dragged)
                })
            })
            .child(
                    div()
                        .pl(px(4.))
                        .pb(px(4.))
                        .text_size(px(12.))
                        .line_height(px(16.))
                        .font_features(theme::even_digits())
                        .child(card.key.clone()),
            )
            .child(
                div()
                    .flex()
                    .pl(px(4.))
                    .py(px(1.))
                    .gap(px(6.))
                    .line_height(px(16.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme::loud())
                    .child(div().flex_none().pt(px(1.)).child(lane_icon(status)))
                    .child(div().flex_1().min_w_0().child(card.title.clone())),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(4.))
                    .pt(px(9.))
                    .children(priority(&card.priority))
                    .children(card.blockers.iter().filter(|_| card.is_blocked()).map(|key| {
                        chip(icon("blocked", 12., theme::red()), key.clone())
                    }))
                    .when(card.is_blocked() && card.flagged, |view| {
                        view.child(chip(icon("flag", 12., theme::orange()), "Flagged"))
                    })
                    .when(!card.kind.is_empty(), |view| view.child(chip(dot(&card.kind), card.kind.clone()))),
            )
            .child(div().pl(px(2.)).pt(px(10.)).text_size(px(12.)).line_height(px(16.)).child(card.dated(Local::now())))
            .child(
                div()
                    .absolute()
                    .right(px(8.))
                    .bottom(px(8.))
                    .when(!at && !busy, |view| view.invisible().group_hover("card", |style| style.visible()))
                    .child(button(("act", index), self.action(index)).on_click(cx.listener(move |board, _, _, cx| {
                        cx.stop_propagation();
                        board.act(index, cx);
                        cx.notify();
                    }))),
            )
            .on_click(cx.listener(move |board, event: &ClickEvent, _, cx| {
                board.message = None;
                board.mode = Mode::Browse;
                board.at = Some(index);
                if event.click_count() > 1 {
                    board.act(index, cx);
                }
                cx.notify();
            }))
            .into_any_element()
    }
}
