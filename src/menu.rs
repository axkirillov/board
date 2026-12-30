use gpui::{App, KeyBinding, Menu, MenuItem, Window, actions};

actions!(
    board,
    [Quit, Hide, HideOthers, ShowAll, Minimize, Zoom, Close, NewNote, Find, Refresh, ShowBoard, ShowBlocked]
);

pub fn install(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("cmd-q", Quit, None),
        KeyBinding::new("cmd-h", Hide, None),
        KeyBinding::new("alt-cmd-h", HideOthers, None),
        KeyBinding::new("cmd-m", Minimize, None),
        KeyBinding::new("cmd-w", Close, None),
        KeyBinding::new("cmd-n", NewNote, None),
        KeyBinding::new("cmd-f", Find, None),
        KeyBinding::new("cmd-r", Refresh, None),
        KeyBinding::new("cmd-1", ShowBoard, None),
        KeyBinding::new("cmd-2", ShowBlocked, None),
    ]);
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.on_action(|_: &Hide, cx| cx.hide());
    cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
    cx.on_action(|_: &ShowAll, cx| cx.unhide_other_apps());
    cx.on_action(|_: &Minimize, cx| in_window(cx, |window| window.minimize_window()));
    cx.on_action(|_: &Zoom, cx| in_window(cx, |window| window.zoom_window()));
    cx.on_action(|_: &Close, cx| in_window(cx, Window::remove_window));
    cx.set_menus([
        Menu::new("Board").items([
            MenuItem::action("Hide Board", Hide),
            MenuItem::action("Hide Others", HideOthers),
            MenuItem::action("Show All", ShowAll),
            MenuItem::separator(),
            MenuItem::action("Quit Board", Quit),
        ]),
        Menu::new("File").items([
            MenuItem::action("New Note", NewNote),
            MenuItem::separator(),
            MenuItem::action("Close Window", Close),
        ]),
        Menu::new("View").items([
            MenuItem::action("Board", ShowBoard),
            MenuItem::action("Blocked", ShowBlocked),
            MenuItem::separator(),
            MenuItem::action("Find", Find),
            MenuItem::action("Refresh", Refresh),
        ]),
        Menu::new("Window").items([MenuItem::action("Minimize", Minimize), MenuItem::action("Zoom", Zoom)]),
    ]);
}

fn in_window(cx: &mut App, change: impl FnOnce(&mut Window) + 'static) {
    cx.defer(|cx| {
        if let Some(window) = cx.active_window() {
            window.update(cx, |_, window, _| change(window)).ok();
        }
    });
}
