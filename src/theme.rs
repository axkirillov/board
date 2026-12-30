use std::{borrow::Cow, sync::Arc};

use gpui::{AssetSource, FontFeatures, Hsla, SharedString, rgb};

pub const FONT: &str = "Inter";

pub fn fonts() -> Vec<Cow<'static, [u8]>> {
    vec![
        Cow::Borrowed(include_bytes!("../assets/Inter-Regular.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/Inter-Medium.ttf").as_slice()),
    ]
}

pub fn even_digits() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

#[cfg(target_os = "macos")]
pub fn draw_text_as_thin_as_browsers_do() {
    use core_foundation::{base::TCFType, number::CFNumber, string::CFString};
    use core_foundation_sys::preferences::{CFPreferencesSetAppValue, kCFPreferencesCurrentApplication};

    let name = CFString::from_static_string("AppleFontSmoothing");
    let off = CFNumber::from(0);
    unsafe {
        CFPreferencesSetAppValue(name.as_concrete_TypeRef(), off.as_CFTypeRef(), kCFPreferencesCurrentApplication);
    }
}

#[cfg(not(target_os = "macos"))]
pub fn draw_text_as_thin_as_browsers_do() {}

pub fn frame() -> Hsla {
    rgb(0x090909).into()
}
pub fn panel() -> Hsla {
    rgb(0x121212).into()
}
pub fn lane() -> Hsla {
    rgb(0x0f0f0f).into()
}
pub fn card() -> Hsla {
    rgb(0x1a1a1a).into()
}
pub fn card_active() -> Hsla {
    rgb(0x202326).into()
}
pub fn line() -> Hsla {
    rgb(0x212121).into()
}
pub fn chip_line() -> Hsla {
    rgb(0x2f2f2f).into()
}
pub fn focus_line() -> Hsla {
    rgb(0x4a4a50).into()
}
pub fn raised() -> Hsla {
    rgb(0x1c1c1c).into()
}
pub fn pill() -> Hsla {
    rgb(0x29292b).into()
}
pub fn loud() -> Hsla {
    rgb(0xffffff).into()
}
pub fn quiet() -> Hsla {
    rgb(0x9d9d9f).into()
}
pub fn accent() -> Hsla {
    rgb(0x5e6ad2).into()
}
pub fn yellow() -> Hsla {
    rgb(0xf0bf00).into()
}
pub fn green() -> Hsla {
    rgb(0x4cb782).into()
}
pub fn red() -> Hsla {
    rgb(0xeb5757).into()
}
pub fn orange() -> Hsla {
    rgb(0xfc7840).into()
}
pub fn blue() -> Hsla {
    rgb(0x4ea7fc).into()
}
pub fn purple() -> Hsla {
    rgb(0xbb87fc).into()
}

pub struct Icons;

const ICONS: &[(&str, &str)] = &[
    (
        "todo",
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 14 14"><circle cx="7" cy="7" r="6" fill="none" stroke="black" stroke-width="1.7"/></svg>"#,
    ),
    (
        "progress",
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 14 14"><circle cx="7" cy="7" r="6" fill="none" stroke="black" stroke-width="1.7"/><path d="M7 3.5a3.5 3.5 0 0 1 0 7z" fill="black"/></svg>"#,
    ),
    (
        "review",
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 14 14"><circle cx="7" cy="7" r="6" fill="none" stroke="black" stroke-width="1.7"/><path d="M7 7V3.5a3.5 3.5 0 1 1-3.5 3.5z" fill="black"/></svg>"#,
    ),
    (
        "done",
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 14 14"><mask id="check"><rect width="14" height="14" fill="white"/><path d="M4.1 7.2 6.1 9.2 10 5.1" fill="none" stroke="black" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/></mask><circle cx="7" cy="7" r="6.8" fill="black" mask="url(#check)"/></svg>"#,
    ),
    (
        "blocked",
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 14 14"><circle cx="7" cy="7" r="6" fill="none" stroke="black" stroke-width="1.7"/><path d="M4.4 7h5.2" stroke="black" stroke-width="1.8" stroke-linecap="round"/></svg>"#,
    ),
    (
        "flag",
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 14 14"><path d="M3.2 1.6v11" stroke="black" stroke-width="1.6" stroke-linecap="round"/><path d="M4 2.2h7.6L9.8 5.2l1.8 3H4z" fill="black"/></svg>"#,
    ),
    (
        "low",
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 14 14"><rect x="1.5" y="8" width="3" height="4.5" rx="1" fill="black"/><g opacity="0.35"><rect x="5.5" y="5" width="3" height="7.5" rx="1" fill="black"/><rect x="9.5" y="2" width="3" height="10.5" rx="1" fill="black"/></g></svg>"#,
    ),
    (
        "medium",
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 14 14"><rect x="1.5" y="8" width="3" height="4.5" rx="1" fill="black"/><rect x="5.5" y="5" width="3" height="7.5" rx="1" fill="black"/><rect x="9.5" y="2" width="3" height="10.5" rx="1" fill="black" opacity="0.35"/></svg>"#,
    ),
    (
        "high",
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 14 14"><rect x="1.5" y="8" width="3" height="4.5" rx="1" fill="black"/><rect x="5.5" y="5" width="3" height="7.5" rx="1" fill="black"/><rect x="9.5" y="2" width="3" height="10.5" rx="1" fill="black"/></svg>"#,
    ),
    (
        "find",
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 14 14"><circle cx="6.2" cy="6.2" r="4.4" fill="none" stroke="black" stroke-width="1.4"/><path d="M9.6 9.6 12.6 12.6" stroke="black" stroke-width="1.4" stroke-linecap="round"/></svg>"#,
    ),
    (
        "refresh",
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 14 14"><path d="M11.6 7a4.6 4.6 0 1 1-1.4-3.3M10.4 1.4v2.5H7.9" fill="none" stroke="black" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"/></svg>"#,
    ),
    (
        "add",
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 14 14"><path d="M7 3.4v7.2M3.4 7h7.2" stroke="black" stroke-width="1.3" stroke-linecap="round"/></svg>"#,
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
