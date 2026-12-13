//! Meniul de sunet și subtitrări din player: butonul din rândul de comenzi
//! deschide un panou în dreapta cu limbile sosite și „Oprite” (și, alături,
//! pistele audio, când sunt mai multe). Înainte butonul trecea pe rând prin
//! limbi, iar ca să ajungi la a treia apăsai de trei ori fără să știi ce urmează. Aspectul subtitrărilor se alege în Setări (`settings_subtitles.rs`).
//! Sub limbile sosite, cât se vede una, rândul care o sincronizează (`player_subs_sync.rs`).

use gpui::{
    ClickEvent, Context, Div, InteractiveElement, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px, rgba,
};

use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::player::PlayerState;
use crate::player_audio_menu::audio_column;
use crate::player_buttons::button;
use crate::player_menu_parts::{column, heading, line, title};
use crate::player_subs_sync::sync_rows;
use crate::theme::{ACCENT, TEXT};

/// Coral cât timp se vede o subtitrare.
pub fn subs_button(state: &PlayerState, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let color = match state.subs.shown {
        Some(_) => ACCENT,
        None => TEXT,
    };
    let click = cx.listener(|noctura, _: &ClickEvent, _, cx| {
        if let Some(player) = &mut noctura.player {
            let open = !player.subs_menu;
            player.close_panels();
            player.subs_menu = open;
            player.wake();
        }
        cx.notify();
    });
    let label = tr("Sunet și subtitrări (S)").to_string();
    button("player-subtitles", "player-subtitles", label, 30., color).on_click(click)
}

/// Stă unde stă și lista de episoade (`player_episodes.rs`); doar unul e deschis.
/// Sunetul e în stânga, subtitrările în dreapta, cu o linie între ele, ca să nu
/// se confunde „Engleză” de la sunet cu „Engleză” de la subtitrări.
pub fn subs_panel(
    state: &PlayerState,
    window: &Window,
    cx: &mut Context<Noctura>,
) -> Stateful<Div> {
    let height = (f32::from(window.viewport_size().height) - 300.).clamp(160., 420.);
    let mut panel = div()
        .id("player-subs-menu")
        .occlude()
        .absolute()
        .right(px(32.))
        .bottom(px(150.))
        .p(px(12.))
        .rounded(px(12.))
        .bg(rgba(0x111626F2))
        .flex()
        .gap(px(12.));
    // Fără mai multe piste audio, coloana sunetului lipsește.
    if let Some(audio) = audio_column(state, height, cx) {
        panel = panel
            .child(audio)
            .child(div().w(px(1.)).bg(rgba(0xFFFFFF1A)));
    }
    panel.child(subs_column(state, height, cx))
}

fn subs_column(state: &PlayerState, height: f32, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let mut list = column("player-subs-list", height)
        .child(title(tr("Subtitrări")))
        .child(row(None, tr("Oprite").to_string(), state, cx));
    for (index, track) in state.subs.tracks.iter().enumerate() {
        list = list.child(row(Some(index), track.label.clone(), state, cx));
    }
    // Lângă limbile din film, nu sub zecile de limbi de descărcat, ca să se vadă.
    if let Some(sync) = sync_rows(state, cx) {
        list = list.child(sync);
    }
    if let Some(label) = &state.subs.loading {
        let text = tr("{} · se descarcă…").replace("{}", label);
        list = list.child(heading(&text));
    }
    for (index, offer) in state.subs.more.iter().enumerate() {
        list = list.child(more_row(index, offer.label.clone(), cx));
    }
    if state.subs.tracks.is_empty() && state.subs.more.is_empty() {
        list = list.child(heading(tr("Nu există subtitrări")));
    }
    list
}

/// O limbă încă nedescărcată: click o descarcă și o arată (`noctura_subs_more.rs`).
fn more_row(index: usize, label: String, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let pick = cx.listener(move |noctura, _: &ClickEvent, _, cx| {
        noctura.fetch_more_subtitle(index, cx);
        cx.notify();
    });
    line(("player-subs-more", index), label, TEXT).on_press(pick)
}

/// Limba care se vede e coral; click pe alta o arată pe aceea.
fn row(
    choice: Option<usize>,
    label: String,
    state: &PlayerState,
    cx: &mut Context<Noctura>,
) -> Stateful<Div> {
    let color = match state.subs.shown == choice {
        true => ACCENT,
        false => TEXT,
    };
    let pick = cx.listener(move |noctura, _: &ClickEvent, _, cx| {
        if let Some(player) = &mut noctura.player {
            player.choose_subtitle(choice);
            player.wake();
        }
        cx.notify();
    });
    let id = choice.map(|index| index + 1).unwrap_or(0);
    line(("player-subs-choice", id), label, color).on_press(pick)
}
