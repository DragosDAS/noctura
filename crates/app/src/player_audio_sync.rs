//! Rândul „Sincronizare” din coloana „Sunet” a panoului de sunet și subtitrări:
//! −, cât e mutat sunetul și +, plus „Resetează” cât nu e la zero. Cu Shift,
//! butoanele mută câte o jumătate de secundă, ca Ctrl+Shift+G și Ctrl+Shift+H.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled, div,
    px, rgb, rgba,
};

use crate::audio_delay::delay_text;
use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::player::PlayerState;
use crate::player_audio_delay::audio_step;
use crate::player_menu_parts::heading;
use crate::theme::TEXT;

pub fn audio_sync_rows(state: &PlayerState, cx: &mut Context<Noctura>) -> Div {
    let delay = state.audio_delay;
    let value = div()
        .w(px(80.))
        .flex()
        .justify_center()
        .text_size(px(15.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(TEXT))
        .child(delay_text(delay));
    let mut controls = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .px(px(12.))
        .pb(px(8.))
        .child(nudge("player-audio-earlier", "−", -1, cx))
        .child(value)
        .child(nudge("player-audio-later", "+", 1, cx));
    if delay != 0 {
        controls = controls.child(reset(cx));
    }
    div()
        .flex()
        .flex_col()
        .child(heading(tr("Sincronizare (Ctrl+G / Ctrl+H)")))
        .child(controls)
}

/// `way` e −1 (mai devreme) sau 1 (mai târziu).
fn nudge(id: &'static str, text: &str, way: i32, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let click = cx.listener(move |noctura, event: &ClickEvent, _, cx| {
        if let Some(player) = &mut noctura.player {
            player.shift_audio(way * audio_step(event.modifiers().shift));
            player.wake();
        }
        cx.notify();
    });
    small_button(id, text.to_string())
        .w(px(36.))
        .text_size(px(18.))
        .on_press(click)
}

fn reset(cx: &mut Context<Noctura>) -> Stateful<Div> {
    let click = cx.listener(|noctura, _: &ClickEvent, _, cx| {
        if let Some(player) = &mut noctura.player {
            player.reset_audio_delay();
            player.wake();
        }
        cx.notify();
    });
    small_button("player-audio-sync-reset", tr("Resetează").to_string())
        .px(px(10.))
        .text_size(px(14.))
        .on_press(click)
}

fn small_button(id: &'static str, text: String) -> Stateful<Div> {
    div()
        .id(id)
        .h(px(32.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(8.))
        .bg(rgba(0xFFFFFF14))
        .hover(|s| s.bg(rgba(0xFFFFFF29)))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(TEXT))
        .cursor_pointer()
        .child(text)
}
