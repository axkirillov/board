use gpui::{AnyElement, Context, FontWeight, div, prelude::*, px};

use crate::{
    card::{Card, Column},
    parts::{claim, fade, filled, icon, key_chip, quiet_button, typed},
    state::{Board, Spot},
    theme,
};

const GUTTER: f32 = 28.;

fn section_name(column: Column) -> &'static str {
    match column {
        Column::Todo => "To do",
        Column::Blocked => "Blocked",
        Column::Started => "Started",
        Column::Done => "Done today",
    }
}

impl Board {
    pub fn finder(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let rows = self.rows().into_iter().flatten().collect::<Vec<_>>();
        let nothing = rows.is_empty();
        let rows = rows.into_iter().map(|spot| match spot {
            Spot::Card(index) => self.finder_card(index, cx),
            Spot::Group(..) => self.finder_group(spot, cx),
            Spot::Section(column) => self.finder_section(column, cx),
        });
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex_none()
                    .pt(px(52.))
                    .pb(px(20.))
                    .px(px(GUTTER))
                    .text_size(px(24.))
                    .line_height(px(32.))
                    .child(typed(&self.words, "Find a ticket or write a note", true, 28.)),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .id("rows")
                            .size_full()
                            .flex()
                            .flex_col()
                            .overflow_y_scroll()
                            .track_scroll(&self.scrolls[&Column::Todo])
                            .px(px(GUTTER - 12.))
                            .children(rows)
                            .when(nothing, |view| {
                                view.child(
                                    div()
                                        .px(px(12.))
                                        .py(px(8.))
                                        .text_size(px(15.))
                                        .child("No ticket matches. ⌘↵ saves this as a note."),
                                )
                            })
                            .child(div().flex_none().h(px(32.))),
                    )
                    .child(fade(theme::ground())),
            )
            .children(self.foot(cx))
            .into_any_element()
    }

    fn finder_section(&self, column: Column, cx: &mut Context<Self>) -> AnyElement {
        let spot = Spot::Section(column);
        let at = self.at.as_ref() == Some(&spot);
        div()
            .id(section_name(column))
            .flex()
            .flex_none()
            .items_center()
            .gap(px(10.))
            .h(px(38.))
            .mt(px(6.))
            .px(px(12.))
            .rounded(px(10.))
            .cursor_pointer()
            .when(at, |view| view.bg(theme::raised()))
            .hover(|style| style.bg(theme::hover()))
            .text_size(px(15.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(theme::loud())
            .child(section_name(column))
            .child(
                div().font_weight(FontWeight::NORMAL).text_color(theme::faint()).child(self.count(column).to_string()),
            )
            .child(div().flex_1())
            .child(icon(if self.is_open(&spot) { "unfolded" } else { "folded" }, 14., theme::faint()))
            .on_click(self.on_spot(spot, cx))
            .into_any_element()
    }

    fn finder_group(&self, spot: Spot, cx: &mut Context<Self>) -> AnyElement {
        let Spot::Group(turn, name) = &spot else { return div().into_any_element() };
        let at = self.at.as_ref() == Some(&spot);
        let count = self.pick(|card| card.column == Column::Started && card.turn == *turn && &card.group == name).len();
        div()
            .id(gpui::ElementId::Name(format!("{turn:?} {name}").into()))
            .flex()
            .flex_none()
            .items_center()
            .gap(px(10.))
            .h(px(32.))
            .px(px(12.))
            .rounded(px(10.))
            .cursor_pointer()
            .when(at, |view| view.bg(theme::raised()))
            .hover(|style| style.bg(theme::hover()))
            .text_size(px(14.))
            .child(div().size(px(8.)).rounded_full().bg(claim(*turn)))
            .child(name.clone())
            .child(div().text_color(theme::faint()).child(count.to_string()))
            .on_click(self.on_spot(spot.clone(), cx))
            .into_any_element()
    }

    fn finder_card(&self, index: usize, cx: &mut Context<Self>) -> AnyElement {
        let card = &self.cards[index];
        let at = self.at == Some(Spot::Card(index));
        let quiet = card.column != Column::Todo;
        div()
            .id(("card", index))
            .flex()
            .flex_none()
            .items_center()
            .gap(px(16.))
            .h(px(36.))
            .px(px(12.))
            .rounded(px(10.))
            .cursor_pointer()
            .hover(|style| style.bg(theme::hover()))
            .when(at, |view| view.bg(theme::chip()))
            .text_size(px(15.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_color(if quiet && !at { theme::quiet() } else { theme::loud() })
                    .child(card.title.clone()),
            )
            .when(card.column == Column::Started && !self.words.is_empty(), |view| {
                view.child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap(px(7.))
                        .text_size(px(13.))
                        .child(div().size(px(7.)).rounded_full().bg(claim(card.turn)))
                        .child(card.group.clone()),
                )
            })
            .child(div().flex_none().text_size(px(13.)).text_color(theme::faint()).child(card.key.clone()))
            .on_click(self.on_spot(Spot::Card(index), cx))
            .into_any_element()
    }

    fn foot(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let Some(Spot::Card(index)) = self.at else { return None };
        let card: &Card = &self.cards[index];
        let url = card.url.clone();
        Some(
            div()
                .flex_none()
                .mx(px(12.))
                .mb(px(12.))
                .p(px(16.))
                .rounded(px(14.))
                .bg(theme::raised())
                .border_1()
                .border_color(theme::edge())
                .shadow_lg()
                .child(
                    div()
                        .h(px(40.))
                        .text_size(px(14.))
                        .line_height(px(20.))
                        .line_clamp(2)
                        .text_ellipsis()
                        .child(card.lead.clone()),
                )
                .child(
                    div()
                        .pt(px(12.))
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .text_size(px(13.))
                        .when(!card.key.is_empty(), |view| {
                            view.child(
                                quiet_button("jira", card.key.clone()).on_click(move |_, _, cx| cx.open_url(&url)),
                            )
                        })
                        .child(card.kind.clone())
                        .child(div().flex_1())
                        .when(!self.words.is_empty(), |view| {
                            view.child(key_chip("⌘↵", theme::chip(), theme::loud()))
                                .child("Save as note")
                                .child(div().w(px(4.)))
                        })
                        .child(filled("act", self.action(index)).on_click(self.act_on(index, cx))),
                )
                .into_any_element(),
        )
    }
}
