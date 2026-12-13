//! Partea de jos a playerului: bara de progres și rândul de comenzi (redă sau
//! pauză, ±10 s, volum, titlul la mijloc, subtitrări, detalii stream, ecran
//! complet), peste un gradient care întunecă josul filmului.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, Window, div, linear_color_stop, linear_gradient, px, rgb,
    rgba,
};

use crate::episode_ref::shown_name;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::player::PlayerState;
use crate::player_buttons::{button, fullscreen_button, player_button};
use crate::player_ends::ends_line;
use crate::player_episodes::episodes_button;
use crate::player_fill::fill_button;
use crate::player_next_button::next_button;
use crate::player_progress::progress_row;
use crate::player_sources_menu::sources_button;
use crate::player_speed::speed_button;
use crate::player_subs_menu::subs_button;
use crate::player_volume::volume_control;
use crate::theme::{ACCENT, TEXT};
use crate::tmdb_titles::card_title;

pub fn bottom_bar(state: &PlayerState, window: &Window, cx: &mut Context<Noctura>) -> Div {
    let shade = linear_gradient(
        0.,
        linear_color_stop(rgba(0x000000E6), 0.),
        linear_color_stop(rgba(0x00000000), 1.),
    );
    div()
        .absolute()
        .bottom_0()
        .left_0()
        .right_0()
        .h(px(240.))
        .bg(shade)
        .child(
            div()
                .absolute()
                .left(px(32.))
                .right(px(32.))
                .bottom(px(28.))
                // Click-ul pe comenzi nu ajunge la film (care ar pune pauză).
                .occlude()
                .flex()
                .flex_col()
                .gap(px(14.))
                .child(progress_row(state, cx))
                .child(button_row(state, window, cx)),
        )
}

fn button_row(state: &PlayerState, window: &Window, cx: &mut Context<Noctura>) -> Div {
    let (play_icon, play_label) = match state.playing {
        true => ("player-pause", tr("Pauză (Spațiu)")),
        false => ("player-play", tr("Redă (Spațiu)")),
    };
    let name = card_title(&state.item.id, &state.item.name);
    let title = div()
        .flex_1()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(2.))
        .text_center()
        .child(
            div()
                .text_size(px(17.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(TEXT))
                // Același titlu ca pe card: tradus de la TMDB, dacă îl știm (`tmdb_titles.rs`).
                .child(shown_name(&name, state.item.episode.as_ref())),
        )
        .children(ends_line(state));

    let row = div()
        .flex()
        .items_center()
        .gap(px(12.))
        .child(player_button(
            "player-play",
            play_icon,
            play_label.to_string(),
            34.,
            PlayerState::toggle_play,
            cx,
        ))
        .child(player_button(
            "player-rewind",
            "player-rewind",
            tr("Înapoi 10 s (←)").to_string(),
            32.,
            back_ten,
            cx,
        ))
        .child(player_button(
            "player-forward",
            "player-forward",
            tr("Înainte 10 s (→)").to_string(),
            32.,
            ahead_ten,
            cx,
        ))
        .child(volume_control(state, cx))
        .child(title);
    // ⏭ cât există un episod următor; lista de episoade, la orice serial.
    let row = match state.next.index {
        Some(_) => row.child(next_button(cx)),
        None => row,
    };
    let row = match state.item.episode {
        Some(_) => row.child(episodes_button(state, cx)),
        None => row,
    };
    // „Altă sursă” doar când chiar există alta.
    let row = match state.sources.len() > 1 {
        true => row.child(sources_button(state, cx)),
        false => row,
    };
    row.child(speed_button(state, cx))
        .child(subs_button(state, cx))
        .child(stats_button(state, cx))
        .child(fill_button(state, cx))
        .child(fullscreen_button(window, cx))
}

/// Butonul de detalii se face coral cât timp panoul e deschis.
fn stats_button(state: &PlayerState, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let color = match state.stats {
        true => ACCENT,
        false => TEXT,
    };
    let label = tr("Detalii stream").to_string();
    let click = cx.listener(|noctura, _: &ClickEvent, _, cx| {
        if let Some(player) = &mut noctura.player {
            let open = !player.stats;
            player.close_panels();
            player.stats = open;
        }
        cx.notify();
    });
    button("player-stats", "player-stats", label, 28., color).on_click(click)
}

fn back_ten(player: &mut PlayerState) {
    player.skip(-10.);
}

fn ahead_ten(player: &mut PlayerState) {
    player.skip(10.);
}
