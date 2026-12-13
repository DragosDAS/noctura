//! Meniul aplicației din bara de sus a Mac-ului: Noctura, Mergi, Redare, Fereastră
//! și Ajutor, cu scurtăturile din `app_keys.rs` scrise lângă fiecare
//! rând. Stă separat de `main.rs`, ca pornirea aplicației să se citească fără
//! detaliile meniului.

use gpui::{App, Menu, MenuItem, SystemMenuType};

use crate::app_keys::{
    CloseWindow, GoBack, GoHome, GoMovies, GoMyList, GoPhotos, GoSeries, Hide, HideOthers,
    Minimize, OpenAddons, OpenSearch, OpenSettings, Quit, ShowAll, ShowDownloads, ShowViewers,
    ToggleFullScreen, Zoom, set_up_keys,
};
use crate::app_menu_help::{AboutNoctura, help_menu, set_up_help};
use crate::app_menu_language::{language_menu, set_up_language};
use crate::lang::tr;
use crate::noctura_shortcuts::set_up_screen_keys;
use crate::player_menu_bar::playback_menu;

/// Locul meniurilor Fereastră și Ajutor în bară, pentru macOS (`mac_menu_bar.rs`).
#[cfg(target_os = "macos")]
const WINDOW_MENU: isize = 3;
#[cfg(target_os = "macos")]
const HELP_MENU: isize = 4;

/// Leagă scurtăturile și pune meniul în bara de sus.
pub fn set_up_menus(cx: &mut App) {
    set_up_keys(cx);
    set_up_screen_keys(cx);
    set_up_help(cx);
    set_up_language(cx);
    put_menus(cx);
}

/// Pune meniul în limba de acum; se cheamă din nou când alegi altă limbă.
pub fn put_menus(cx: &mut App) {
    cx.set_menus(vec![
        menu("Noctura", noctura_items()),
        menu(tr("Mergi"), go_items()),
        playback_menu(),
        menu(tr("Fereastră"), window_items()),
        help_menu(),
    ]);
    #[cfg(target_os = "macos")]
    crate::mac_menu_bar::mark_system_menus(WINDOW_MENU, HELP_MENU);
}

fn menu(name: &'static str, items: Vec<MenuItem>) -> Menu {
    Menu {
        name: name.into(),
        items,
    }
}

fn noctura_items() -> Vec<MenuItem> {
    vec![
        MenuItem::action(tr("Despre Noctura"), AboutNoctura),
        MenuItem::separator(),
        MenuItem::action(tr("Setări…"), OpenSettings),
        MenuItem::action(tr("Surse și add-on-uri"), OpenAddons),
        language_menu(),
        MenuItem::separator(),
        MenuItem::action(tr("Cine se uită?"), ShowViewers),
        MenuItem::separator(),
        MenuItem::os_submenu(tr("Servicii"), SystemMenuType::Services),
        MenuItem::separator(),
        MenuItem::action(tr("Ascunde Noctura"), Hide),
        MenuItem::action(tr("Ascunde celelalte"), HideOthers),
        MenuItem::action(tr("Arată tot"), ShowAll),
        MenuItem::separator(),
        MenuItem::action(tr("Ieși din Noctura"), Quit),
    ]
}

fn go_items() -> Vec<MenuItem> {
    vec![
        MenuItem::action(tr("Acasă"), GoHome),
        MenuItem::action(tr("Filme"), GoMovies),
        MenuItem::action(tr("Seriale"), GoSeries),
        MenuItem::action(tr("Poze"), GoPhotos),
        MenuItem::action(tr("Lista mea"), GoMyList),
        MenuItem::separator(),
        MenuItem::action(tr("Caută"), OpenSearch),
        MenuItem::action(tr("Descărcări"), ShowDownloads),
        MenuItem::separator(),
        MenuItem::action(tr("Înapoi"), GoBack),
    ]
}

fn window_items() -> Vec<MenuItem> {
    vec![
        MenuItem::action(tr("Minimizează"), Minimize),
        MenuItem::action(tr("Zoom"), Zoom),
        MenuItem::action(tr("Ecran complet"), ToggleFullScreen),
        MenuItem::separator(),
        MenuItem::action(tr("Închide fereastra"), CloseWindow),
    ]
}
