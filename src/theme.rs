use std::borrow::Cow;

use gpui::{AssetSource, Hsla, SharedString, rgb};

pub fn ground() -> Hsla {
    rgb(0x181926).into()
}
pub fn raised() -> Hsla {
    rgb(0x24273a).into()
}
pub fn hover() -> Hsla {
    rgb(0x1e2030).into()
}
pub fn edge() -> Hsla {
    rgb(0x494d64).into()
}
pub fn chip() -> Hsla {
    rgb(0x363a4f).into()
}
pub fn loud() -> Hsla {
    rgb(0xcad3f5).into()
}
pub fn quiet() -> Hsla {
    rgb(0xa5adcb).into()
}
pub fn faint() -> Hsla {
    rgb(0x8087a2).into()
}
pub fn reference() -> Hsla {
    rgb(0x8aadf4).into()
}
pub fn accent() -> Hsla {
    rgb(0x91d7e3).into()
}
pub fn green() -> Hsla {
    rgb(0xa6da95).into()
}
pub fn yellow() -> Hsla {
    rgb(0xeed49f).into()
}
pub fn peach() -> Hsla {
    rgb(0xf5a97f).into()
}
pub fn lavender() -> Hsla {
    rgb(0xb7bdf8).into()
}

pub struct Icons;

const ICONS: &[(&str, &str)] = &[
    (
        "progress",
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 14 14"><circle cx="7" cy="7" r="5.2" fill="none" stroke="black" stroke-width="1.6"/><path d="M7 4a3 3 0 0 1 0 6z" fill="black"/></svg>"#,
    ),
    (
        "review",
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 14 14"><circle cx="7" cy="7" r="5.2" fill="none" stroke="black" stroke-width="1.6"/><path d="M7 7V4a3 3 0 1 1-3 3z" fill="black"/></svg>"#,
    ),
    (
        "find",
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><circle cx="7" cy="7" r="4.6" fill="none" stroke="black" stroke-width="1.6"/><path d="M10.6 10.6 14 14" stroke="black" stroke-width="1.6" stroke-linecap="round"/></svg>"#,
    ),
    (
        "add",
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path d="M8 3v10M3 8h10" stroke="black" stroke-width="1.6" stroke-linecap="round"/></svg>"#,
    ),
    (
        "folded",
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path d="M6 3.5 10.5 8 6 12.5" fill="none" stroke="black" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/></svg>"#,
    ),
    (
        "unfolded",
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path d="M3.5 6 8 10.5 12.5 6" fill="none" stroke="black" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/></svg>"#,
    ),
];

pub fn icon_path(name: &str) -> SharedString {
    format!("{name}.svg").into()
}

impl AssetSource for Icons {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        Ok(ICONS
            .iter()
            .find(|(name, _)| path.strip_suffix(".svg") == Some(name))
            .map(|(_, svg)| Cow::Borrowed(svg.as_bytes())))
    }

    fn list(&self, _: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(ICONS.iter().map(|(name, _)| icon_path(name)).collect())
    }
}
