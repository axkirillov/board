use gpui::{AnyElement, Context, Div, FontWeight, Stateful, div, prelude::*, px, relative};

use crate::{
    card::{Column, Turn},
    parts::{claim, fade, filled, icon, key_chip, quiet_button, typed, with_key},
    state::{Board, Group, Link, Mode, Spot},
    theme,
};

const GUTTER: f32 = 12.;

impl Board {
    pub fn columns(&mut self, cx: &mut Context<Self>) -> AnyElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(self.band(cx))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .gap(px(28.))
                    .px(px(20.))
                    .child(self.column(Column::Todo, "To do", 392., cx))
                    .child(self.column(Column::Blocked, "Blocked", 304., cx))
                    .child(self.column(Column::Started, "Started", 356., cx))
                    .child(self.column(Column::Done, "Done today", 264., cx)),
            )
            .into_any_element()
    }

    fn band(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let finding = self.finding() || !self.words.is_empty();
        div().flex().flex_none().items_center().justify_end().h(px(52.)).px(px(32.)).child(
            div()
                .id("find")
                .flex()
                .items_center()
                .gap(px(8.))
                .text_size(px(14.))
                .text_color(theme::quiet())
                .cursor_pointer()
                .hover(|style| style.text_color(theme::loud()))
                .child(icon("find", 14., theme::quiet()))
                .when(finding, |view| view.child(typed(&self.words, "Find a ticket", self.finding(), 16.)))
                .when(!finding, |view| view.child("Find").child(key_chip("/", theme::raised(), theme::quiet())))
                .on_click(cx.listener(|board, _, _, cx| {
                    board.mode = Mode::Find;
                    cx.notify();
                })),
        )
    }

    fn column(&mut self, column: Column, name: &'static str, width: f32, cx: &mut Context<Self>) -> impl IntoElement {
        let children = match column {
            Column::Todo => self.pick(|card| card.column == column).into_iter().map(|index| self.todo(index, cx)).collect(),
            Column::Blocked => self.blocked(cx),
            Column::Started => self.started_rows(cx),
            Column::Done => self.pick(|card| card.column == column).into_iter().map(|index| self.done(index, cx)).collect(),
        };
        div()
            .flex_basis(px(width))
            .flex_grow(width / 400.)
            .flex_shrink(1.)
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_baseline()
                    .gap(px(9.))
                    .px(px(GUTTER))
                    .pb(px(14.))
                    .text_size(px(22.))
                    .line_height(px(28.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme::loud())
                    .child(name)
                    .child(
                        div()
                            .font_weight(FontWeight::NORMAL)
                            .text_color(theme::faint())
                            .child(self.count(column).to_string()),
                    ),
            )
            .when(column == Column::Todo, |view| view.child(self.composer(cx)))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .id(name)
                            .size_full()
                            .flex()
                            .flex_col()
                            .overflow_y_scroll()
                            .track_scroll(&self.scrolls[&column])
                            .children(children)
                            .child(div().flex_none().h(px(40.))),
                    )
                    .child(fade(theme::ground())),
            )
    }

    fn composer(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let noting = self.mode == Mode::Note;
        div()
            .id("composer")
            .flex()
            .flex_none()
            .items_center()
            .gap(px(8.))
            .h(px(40.))
            .mb(px(6.))
            .px(px(GUTTER))
            .rounded(px(10.))
            .bg(if noting { theme::raised() } else { theme::hover() })
            .text_size(px(15.))
            .cursor_text()
            .hover(|style| style.bg(theme::raised()))
            .when(!noting, |view| view.child(icon("add", 14., theme::quiet())))
            .child(div().flex_1().min_w_0().child(typed(&self.note, "Write a note", noting, 18.)))
            .child(key_chip(if noting { "↵" } else { "n" }, theme::chip(), theme::loud()))
            .on_click(cx.listener(|board, _, _, cx| {
                board.mode = Mode::Note;
                cx.notify();
            }))
    }

    fn item(&self, index: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        div()
            .id(("card", index))
            .flex_none()
            .w_full()
            .px(px(GUTTER))
            .rounded(px(10.))
            .cursor_pointer()
            .hover(|style| style.bg(theme::hover()))
            .on_click(self.on_spot(Spot::Card(index), cx))
    }

    fn is_at(&self, index: usize) -> bool {
        self.mode != Mode::Note && self.at == Some(Spot::Card(index))
    }

    fn todo(&self, index: usize, cx: &mut Context<Self>) -> AnyElement {
        if self.is_at(index) {
            return self.raised(index, cx);
        }
        self.item(index, cx)
            .py(px(9.))
            .text_size(px(15.))
            .line_height(px(21.))
            .text_color(theme::loud())
            .child(with_key(&self.cards[index]))
            .into_any_element()
    }

    fn raised(&self, index: usize, cx: &mut Context<Self>) -> AnyElement {
        let card = &self.cards[index];
        let url = card.url.clone();
        div()
            .id(("card", index))
            .flex_none()
            .w_full()
            .my(px(6.))
            .p(px(GUTTER))
            .rounded(px(12.))
            .bg(theme::raised())
            .border_1()
            .border_color(theme::edge())
            .shadow_lg()
            .on_click(self.on_spot(Spot::Card(index), cx))
            .child(
                div()
                    .text_size(px(16.))
                    .line_height(px(22.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme::loud())
                    .child(card.title.clone()),
            )
            .when(!card.lead.is_empty(), |view| {
                view.child(
                    div()
                        .pt(px(7.))
                        .text_size(px(13.))
                        .line_height(px(19.))
                        .text_color(theme::quiet())
                        .line_clamp(4)
                        .text_ellipsis()
                        .child(card.lead.clone()),
                )
            })
            .children(card.blockers.iter().map(|blocker| {
                div()
                    .pt(px(7.))
                    .text_size(px(13.))
                    .line_height(px(19.))
                    .text_color(theme::yellow())
                    .child(format!("After {} {}", blocker.key, blocker.title))
            }))
            .child(
                div()
                    .pt(px(14.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .text_size(px(13.))
                            .when(!card.key.is_empty(), |view| {
                                view.child(
                                    quiet_button(("jira", index), card.key.clone())
                                        .on_click(move |_, _, cx| cx.open_url(&url)),
                                )
                            })
                            .child(card.kind.clone()),
                    )
                    .child(filled(("act", index), self.action(index)).on_click(self.act_on(index, cx))),
            )
            .into_any_element()
    }

    fn part(title: &'static str, count: usize, first: bool) -> AnyElement {
        div()
            .flex()
            .flex_none()
            .justify_between()
            .px(px(GUTTER))
            .pt(px(if first { 4. } else { 24. }))
            .pb(px(8.))
            .text_size(px(13.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(theme::quiet())
            .child(title)
            .child(count.to_string())
            .into_any_element()
    }

    fn blocked(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let (links, alone) = self.chains();
        let mut children = Vec::new();
        if !links.is_empty() {
            children.push(Self::part("Waiting for a ticket", links.len(), true));
            children.extend(links.iter().map(|link| self.link(link, cx)));
        }
        if !alone.is_empty() {
            children.push(Self::part("Flagged in Jira", alone.len(), links.is_empty()));
            children.extend(alone.into_iter().map(|index| {
                if self.is_at(index) {
                    return self.raised(index, cx);
                }
                self.item(index, cx)
                    .py(px(7.))
                    .text_size(px(14.))
                    .line_height(px(19.))
                    .child(with_key(&self.cards[index]))
                    .into_any_element()
            }));
        }
        children
    }

    fn link(&self, link: &Link, cx: &mut Context<Self>) -> AnyElement {
        if self.is_at(link.card) {
            return self.raised(link.card, cx);
        }
        let card = &self.cards[link.card];
        let rail = |shown: bool| div().w(px(2.)).when(shown, |view| view.bg(theme::edge()));
        let outside = card.blockers.first().filter(|_| !link.above);
        self.item(link.card, cx)
            .flex()
            .gap(px(12.))
            .text_size(px(14.))
            .line_height(px(19.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .items_center()
                    .w(px(8.))
                    .child(rail(link.above).h(px(12.)))
                    .child(
                        div()
                            .size(px(8.))
                            .flex_none()
                            .rounded_full()
                            .map(|dot| {
                                if link.above {
                                    dot.border_2().border_color(theme::edge())
                                } else {
                                    dot.bg(theme::yellow())
                                }
                            }),
                    )
                    .child(rail(link.below).flex_1()),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .py(px(7.))
                    .child(with_key(card))
                    .children(outside.map(|blocker| {
                        let more = card.blockers.len() - 1;
                        let more = if more > 0 { format!(" and {more} more") } else { String::new() };
                        div()
                            .pt(px(2.))
                            .text_size(px(12.))
                            .line_height(px(17.))
                            .text_color(theme::yellow())
                            .child(format!("after {}{more}", blocker.key))
                    })),
            )
            .into_any_element()
    }

    fn started_rows(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let parts = self.started();
        let most = parts.iter().flat_map(|part| &part.groups).map(|group| group.cards.len()).max().unwrap_or(1);
        let mut children = Vec::new();
        for (place, part) in parts.iter().enumerate() {
            children.push(Self::part(part.title, part.count(), place == 0));
            for group in &part.groups {
                children.push(self.bar(part.turn, group, most, cx));
                if self.is_open(&Spot::Group(part.turn, group.name.clone())) {
                    children.extend(group.cards.iter().map(|index| self.started_card(*index, cx)));
                }
            }
        }
        children
    }

    fn bar(&self, turn: Turn, group: &Group, most: usize, cx: &mut Context<Self>) -> AnyElement {
        let spot = Spot::Group(turn, group.name.clone());
        let at = self.at.as_ref() == Some(&spot);
        let share = group.cards.len() as f32 / most as f32;
        div()
            .id(gpui::ElementId::Name(format!("{turn:?} {}", group.name).into()))
            .flex_none()
            .px(px(GUTTER))
            .pt(px(5.))
            .pb(px(7.))
            .rounded(px(8.))
            .cursor_pointer()
            .hover(|style| style.bg(theme::hover()))
            .when(at, |view| view.bg(theme::raised()))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .text_size(px(14.))
                    .line_height(px(19.))
                    .text_color(theme::loud())
                    .child(group.name.clone())
                    .child(group.cards.len().to_string()),
            )
            .child(div().mt(px(3.)).h(px(4.)).w(relative(share)).rounded_full().bg(claim(turn)))
            .on_click(self.on_spot(spot, cx))
            .into_any_element()
    }

    fn started_card(&self, index: usize, cx: &mut Context<Self>) -> AnyElement {
        if self.is_at(index) {
            return self.raised(index, cx);
        }
        let card = &self.cards[index];
        self.item(index, cx)
            .flex()
            .gap(px(10.))
            .py(px(6.))
            .text_size(px(13.))
            .line_height(px(18.))
            .child(div().pt(px(2.)).child(icon(
                if card.review { "review" } else { "progress" },
                14.,
                claim(card.turn),
            )))
            .child(div().flex_1().min_w_0().child(with_key(card)))
            .into_any_element()
    }

    fn done(&self, index: usize, cx: &mut Context<Self>) -> AnyElement {
        if self.is_at(index) {
            return self.raised(index, cx);
        }
        let card = &self.cards[index];
        self.item(index, cx)
            .flex()
            .gap(px(12.))
            .py(px(6.))
            .text_size(px(13.))
            .line_height(px(18.))
            .child(div().flex_none().w(px(40.)).whitespace_nowrap().text_color(theme::faint()).child(card.at.clone()))
            .child(div().flex_1().min_w_0().child(card.title.clone()))
            .into_any_element()
    }
}
