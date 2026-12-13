//! Rândurile de la marginile meniului de sus: „Despre Noctura”, primul din meniul
//! Noctura (fereastra standard a Mac-ului, cu versiunea), și meniul Ajutor: site-ul,
//! ce e nou în ultimele versiuni, codul de pe GitHub și unde raportezi o problemă.

use gpui::{App, Menu, MenuItem, actions};

use crate::lang::tr;

actions!(
    noctura,
    [
        AboutNoctura,
        OpenWebsite,
        OpenReleases,
        OpenGithub,
        ReportProblem
    ]
);

const WEBSITE: &str = "https://nocturaapp.github.io";
const GITHUB: &str = "https://github.com/NocturaApp/noctura";
/// Notele fiecărei versiuni sunt la release-ul ei de pe GitHub.
const RELEASES: &str = "https://github.com/NocturaApp/noctura/releases";
const ISSUES: &str = "https://github.com/NocturaApp/noctura/issues";

pub fn set_up_help(cx: &mut App) {
    cx.on_action(|_: &AboutNoctura, cx| about(cx));
    cx.on_action(|_: &OpenWebsite, cx| cx.open_url(WEBSITE));
    cx.on_action(|_: &OpenReleases, cx| cx.open_url(RELEASES));
    cx.on_action(|_: &OpenGithub, cx| cx.open_url(GITHUB));
    cx.on_action(|_: &ReportProblem, cx| cx.open_url(ISSUES));
}

pub fn help_menu() -> Menu {
    Menu {
        name: tr("Ajutor").into(),
        items: vec![
            MenuItem::action(tr("Site-ul Noctura"), OpenWebsite),
            MenuItem::action(tr("Ce e nou în Noctura"), OpenReleases),
            MenuItem::action(tr("Noctura pe GitHub"), OpenGithub),
            MenuItem::separator(),
            MenuItem::action(tr("Raportează o problemă"), ReportProblem),
        ],
    }
}

#[cfg(target_os = "macos")]
fn about(_: &mut App) {
    crate::mac_menu_bar::show_about(env!("CARGO_PKG_VERSION"));
}

/// Bara de sus e doar pe Mac; în altă parte, „Despre” ar duce pe site.
#[cfg(not(target_os = "macos"))]
fn about(cx: &mut App) {
    cx.open_url(WEBSITE);
}
