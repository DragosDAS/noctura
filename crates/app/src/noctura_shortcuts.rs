//! Scurtăturile care schimbă ecranul (Cmd+, Cmd+F, Cmd+1…5, Cmd+[) și rândurile
//! din meniul de sus care deschid un ecran sau un meniu (profilurile, descărcările,
//! sursele). Sunt acțiuni ale aplicației, nu ale unui `div`: un `div` le prinde doar
//! când ceva din el are focusul, iar pe Acasă, la pornire, de obicei nu are nimic.
//! Așa merg oriunde, și din meniul „Mergi”. Tastele sunt în `app_keys.rs`.

use gpui::{App, Context, Window};

use crate::app_keys::{
    GoBack, GoHome, GoMovies, GoMyList, GoPhotos, GoSeries, OpenAddons, OpenSearch, OpenSettings,
    ShowDownloads, ShowViewers,
};
use crate::nav_menu::NavMenu;
use crate::noctura::{Noctura, Screen};
use crate::settings::SettingsTab;

pub fn set_up_screen_keys(cx: &mut App) {
    cx.on_action(|_: &OpenSettings, cx| jump(cx, Screen::Settings));
    cx.on_action(|_: &OpenSearch, cx| jump(cx, Screen::Search));
    cx.on_action(|_: &GoHome, cx| jump(cx, Screen::Home));
    cx.on_action(|_: &GoMovies, cx| jump(cx, Screen::Movies));
    cx.on_action(|_: &GoSeries, cx| jump(cx, Screen::Series));
    cx.on_action(|_: &GoPhotos, cx| jump(cx, Screen::Photos));
    cx.on_action(|_: &GoMyList, cx| jump(cx, Screen::MyList));
    cx.on_action(|_: &GoBack, cx| on_noctura(cx, back));
    cx.on_action(|_: &ShowViewers, cx| on_noctura(cx, viewers));
    cx.on_action(|_: &ShowDownloads, cx| on_noctura(cx, downloads));
    cx.on_action(|_: &OpenAddons, cx| on_noctura(cx, addons));
}

fn jump(cx: &mut App, screen: Screen) {
    on_noctura(cx, move |noctura, window, cx| {
        // Cât timp rulează configurarea de la prima pornire, ecranele nu sunt gata.
        // Pe ecranul deschis, Cmd+1…3 îl reîmprospătează, ca un clic pe filă.
        let tab = matches!(screen, Screen::Home | Screen::Movies | Screen::Series);
        if noctura.screen != Screen::Setup && (tab || noctura.screen != screen) {
            noctura.open_tab(screen, window, cx);
        }
    });
}

fn back(noctura: &mut Noctura, window: &mut Window, cx: &mut Context<Noctura>) {
    if noctura.screen != Screen::Setup {
        noctura.go_back(window, cx);
    }
}

/// „Cine se uită?”, ca din meniul avatarului; nu și în configurarea de la început.
fn viewers(noctura: &mut Noctura, window: &mut Window, cx: &mut Context<Noctura>) {
    if noctura.screen != Screen::Setup {
        noctura.show_viewers(false, window, cx);
    }
}

/// Meniul descărcărilor stă sub butonul lui din bara aplicației, deci se poate
/// deschide doar pe ecranele care au bara (nu în player sau la alegerea profilului).
fn downloads(noctura: &mut Noctura, _: &mut Window, cx: &mut Context<Noctura>) {
    if !matches!(
        noctura.screen,
        Screen::Setup | Screen::Viewers | Screen::Player
    ) {
        noctura.open_menu(NavMenu::Downloads, cx);
    }
}

/// Setări → Surse și add-on-uri; la profilul „Copii”, `open_settings` nu deschide nimic.
fn addons(noctura: &mut Noctura, window: &mut Window, cx: &mut Context<Noctura>) {
    if noctura.screen != Screen::Setup {
        noctura.open_settings(SettingsTab::Sources, window, cx);
    }
}

/// Fereastra aplicației e una singură, cu `Noctura` la rădăcină. Acțiunea vine
/// chiar din fereastră (tasta sau meniul), care e ocupată cât o împarte; de aceea
/// schimbarea se face imediat după, cu `defer`, altfel `update` n-ar găsi fereastra.
pub fn on_noctura(
    cx: &mut App,
    act: impl FnOnce(&mut Noctura, &mut Window, &mut Context<Noctura>) + 'static,
) {
    let window = cx.active_window().or_else(|| cx.windows().first().copied());
    let Some(window) = window.and_then(|window| window.downcast::<Noctura>()) else {
        return;
    };
    cx.defer(move |cx| {
        let _ = window.update(cx, act);
    });
}
