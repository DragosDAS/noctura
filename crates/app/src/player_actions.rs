//! Ce fac rândurile meniului Redare (`player_menu_bar.rs`). Acțiunile sunt ale
//! ecranului de player, așa că meniul le aprinde doar cât rulează un film; cele
//! care n-au sens acum (intro, episodul următor, episoadele, altă sursă) nici nu
//! se leagă, ca rândul lor să apară stins. Tastele trec prin `press`, ca în player.

use gpui::{Action, Context, Div, InteractiveElement, Stateful, actions};

use crate::noctura::Noctura;
use crate::player::PlayerState;
use crate::player_screen::press;

actions!(
    player,
    [
        PlayPause,
        SkipBack,
        SkipForward,
        VolumeUp,
        VolumeDown,
        ToggleMute,
        NextSubtitles,
        SkipIntro,
        NextEpisode,
        ShowEpisodes,
        ShowAudioAndSubtitles,
        ToggleFill,
        ShowSources,
        ShowStreamDetails,
    ]
);

/// O viteză din submeniul „Viteza de redare”.
#[derive(Clone, PartialEq, Action)]
#[action(namespace = player, no_json)]
pub struct SetSpeed {
    pub speed: f64,
}

/// Ce se poate face chiar acum în filmul deschis.
pub struct Offers {
    pub skip: bool,
    pub next: bool,
    pub episodes: bool,
    pub sources: bool,
}

pub fn player_actions(
    el: Stateful<Div>,
    offers: Offers,
    cx: &mut Context<Noctura>,
) -> Stateful<Div> {
    let mut el = el
        .on_action(cx.listener(|n, _: &PlayPause, w, cx| press(n, "space", w, cx)))
        .on_action(cx.listener(|n, _: &SkipBack, w, cx| press(n, "left", w, cx)))
        .on_action(cx.listener(|n, _: &SkipForward, w, cx| press(n, "right", w, cx)))
        .on_action(cx.listener(|n, _: &VolumeUp, w, cx| press(n, "up", w, cx)))
        .on_action(cx.listener(|n, _: &VolumeDown, w, cx| press(n, "down", w, cx)))
        .on_action(cx.listener(|n, _: &ToggleMute, w, cx| press(n, "m", w, cx)))
        .on_action(cx.listener(|n, _: &NextSubtitles, w, cx| press(n, "s", w, cx)))
        .on_action(cx.listener(|n, _: &ToggleFill, w, cx| press(n, "z", w, cx)))
        .on_action(cx.listener(|n, a: &SetSpeed, _, cx| speed(n, a.speed, cx)))
        .on_action(cx.listener(|n, _: &ShowAudioAndSubtitles, _, cx| panel(n, subs, cx)))
        .on_action(cx.listener(|n, _: &ShowStreamDetails, _, cx| panel(n, stats, cx)));
    if offers.skip {
        el = el.on_action(cx.listener(|n, _: &SkipIntro, w, cx| press(n, "enter", w, cx)));
    }
    if offers.next {
        el = el.on_action(cx.listener(|n, _: &NextEpisode, w, cx| n.start_next(w, cx)));
    }
    if offers.episodes {
        el = el.on_action(cx.listener(|n, _: &ShowEpisodes, _, cx| panel(n, episodes, cx)));
    }
    if offers.sources {
        el = el.on_action(cx.listener(|n, _: &ShowSources, _, cx| panel(n, sources, cx)));
    }
    el
}

fn speed(noctura: &mut Noctura, speed: f64, cx: &mut Context<Noctura>) {
    if let Some(player) = &mut noctura.player {
        player.set_speed(speed);
        player.wake();
    }
    cx.notify();
}

/// Ca butonul panoului din rândul de comenzi: îl deschide sau îl închide, iar
/// celelalte panouri din dreapta se închid, ca să rămână cel mult unul.
fn panel(
    noctura: &mut Noctura,
    flag: fn(&mut PlayerState) -> &mut bool,
    cx: &mut Context<Noctura>,
) {
    if let Some(player) = &mut noctura.player {
        let open = !*flag(player);
        player.close_panels();
        *flag(player) = open;
        player.wake();
    }
    cx.notify();
}

fn subs(player: &mut PlayerState) -> &mut bool {
    &mut player.subs_menu
}

fn sources(player: &mut PlayerState) -> &mut bool {
    &mut player.sources_menu
}

fn stats(player: &mut PlayerState) -> &mut bool {
    &mut player.stats
}

fn episodes(player: &mut PlayerState) -> &mut bool {
    &mut player.episodes
}
