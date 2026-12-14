//! Coloana „Sunet” din panoul de subtitrări (`player_subs_menu.rs`): pistele
//! audio ale filmului, cu cea care se aude în coral, și sincronizarea sunetului
//! (`player_audio_sync.rs`). Pistele apar doar când sunt cel puțin două; cu una
//! singură n-ai ce alege, dar sincronizarea tot trebuie să se găsească.

use gpui::{ClickEvent, Context, Div, ParentElement, Stateful};

use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::player::PlayerState;
use crate::player_audio_sync::audio_sync_rows;
use crate::player_menu_parts::{column, line, title};
use crate::player_mpv_audio::audio_label;
use crate::theme::{ACCENT, TEXT};

/// `None` doar fără film deschis. Lista se citește din mpv la fiecare desenare a
/// panoului, deci e mereu cea de acum, și după ce s-a încărcat filmul. Sunt câteva
/// proprietăți, nu costă nimic.
pub fn audio_column(
    state: &PlayerState,
    height: f32,
    cx: &mut Context<Noctura>,
) -> Option<Stateful<Div>> {
    let tracks = state.video.as_ref()?.audio_tracks();
    let mut list = column("player-audio-list", height).child(title(tr("Sunet")));
    if tracks.len() < 2 {
        return Some(list.child(audio_sync_rows(state, cx)));
    }
    for (position, track) in tracks.iter().enumerate() {
        let color = match track.selected {
            true => ACCENT,
            false => TEXT,
        };
        let id = track.id;
        let pick = cx.listener(move |noctura, _: &ClickEvent, _, cx| {
            if let Some(player) = &mut noctura.player {
                if let Some(video) = &player.video {
                    video.choose_audio(id);
                }
                player.wake();
            }
            cx.notify();
        });
        let label = audio_label(track, position);
        list = list.child(line(("player-audio-choice", position), label, color).on_press(pick));
    }
    Some(list.child(audio_sync_rows(state, cx)))
}
