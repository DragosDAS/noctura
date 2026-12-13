//! Scurtăturile de tastatură ale aplicației, cele pe care le știe orice om de Mac:
//! Cmd+Q, Cmd+H, Cmd+M, Cmd+W, Cmd+, pentru Setări, Cmd+F pentru Căutare,
//! Cmd+1…5 pentru ecrane și Cmd+[ pentru înapoi. Cele care țin de fereastră se
//! fac aici; cele care schimbă ecranul le prinde `Noctura` (`noctura_shortcuts.rs`).

use gpui::{App, KeyBinding, Window, actions};

// Fiecare scurtătură e o acțiune, ca să apară și în meniul de sus (`app_menu.rs`).
actions!(
    noctura,
    [
        Quit,
        Hide,
        HideOthers,
        ShowAll,
        Minimize,
        Zoom,
        CloseWindow,
        ToggleFullScreen,
        OpenSettings,
        OpenSearch,
        GoBack,
        GoHome,
        GoMovies,
        GoSeries,
        GoPhotos,
        GoMyList,
        ShowViewers,
        ShowDownloads,
        OpenAddons,
    ]
);

pub fn set_up_keys(cx: &mut App) {
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.on_action(|_: &Hide, cx| cx.hide());
    cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
    cx.on_action(|_: &ShowAll, cx| cx.unhide_other_apps());
    cx.on_action(|_: &Minimize, cx| on_window(cx, |window| window.minimize_window()));
    cx.on_action(|_: &Zoom, cx| on_window(cx, |window| window.zoom_window()));
    cx.on_action(|_: &CloseWindow, cx| on_window(cx, |window| window.remove_window()));
    cx.on_action(|_: &ToggleFullScreen, cx| on_window(cx, |window| window.toggle_fullscreen()));
    cx.bind_keys([
        KeyBinding::new("cmd-q", Quit, None),
        KeyBinding::new("cmd-h", Hide, None),
        KeyBinding::new("alt-cmd-h", HideOthers, None),
        KeyBinding::new("cmd-m", Minimize, None),
        KeyBinding::new("cmd-w", CloseWindow, None),
        KeyBinding::new("ctrl-cmd-f", ToggleFullScreen, None),
        KeyBinding::new("cmd-,", OpenSettings, None),
        KeyBinding::new("cmd-f", OpenSearch, None),
        KeyBinding::new("cmd-k", OpenSearch, None),
        KeyBinding::new("cmd-[", GoBack, None),
        KeyBinding::new("cmd-1", GoHome, None),
        KeyBinding::new("cmd-2", GoMovies, None),
        KeyBinding::new("cmd-3", GoSeries, None),
        KeyBinding::new("cmd-4", GoPhotos, None),
        KeyBinding::new("cmd-5", GoMyList, None),
    ]);
}

/// Fereastra din față; aplicația are una singură, dar Cmd+M poate veni și fără ea.
fn on_window(cx: &mut App, act: fn(&mut Window)) {
    if let Some(window) = cx.active_window() {
        let _ = window.update(cx, |_, window, _| act(window));
    }
}
