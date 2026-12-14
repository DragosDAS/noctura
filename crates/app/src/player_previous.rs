//! Butonul ⏮ „Episodul anterior” din rândul de comenzi, lângă ⏭, și tastele
//! Shift+P și Shift+N pentru episodul anterior și cel următor, ca pe YouTube.
//! Butonul apare doar când există un episod dinainte (`noctura_previous.rs`).

use gpui::{ClickEvent, Context, Div, Keystroke, Stateful, StatefulInteractiveElement};

use crate::lang::tr;
use crate::noctura::Noctura;
use crate::player_buttons::button;
use crate::theme::TEXT;

#[derive(Debug, PartialEq)]
pub enum EpisodeStep {
    Previous,
    Next,
}

pub fn previous_button(cx: &mut Context<Noctura>) -> Stateful<Div> {
    let click =
        cx.listener(|noctura, _: &ClickEvent, window, cx| noctura.start_previous(window, cx));
    let label = tr("Episodul anterior (Shift+P)").to_string();
    button("player-previous", "player-previous", label, 28., TEXT).on_click(click)
}

/// Shift+P sau Shift+N, fără ⌘, Ctrl sau Option: acelea rămân scurtăturilor
/// aplicației. P și N fără Shift nu fac nimic, ca o tastă scăpată să nu schimbe episodul.
pub fn episode_step(keystroke: &Keystroke) -> Option<EpisodeStep> {
    let held = &keystroke.modifiers;
    if !held.shift || held.platform || held.control || held.alt {
        return None;
    }
    match keystroke.key.as_str() {
        "p" => Some(EpisodeStep::Previous),
        "n" => Some(EpisodeStep::Next),
        _ => None,
    }
}
