//! Comutatorul „Sunete puternice mai încet” din coloana „Sunet” a panoului de
//! sunet și subtitrări. Alegerea rămâne și pentru filmele următoare și după
//! repornire (`Prefs::night_sound`), ca volumul: cine se uită noaptea se uită
//! de obicei mai multe episoade la rând. Filtrul e în `night_sound.rs`.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled, div,
    px, rgb, rgba,
};

use crate::controls::switch;
use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::night_sound::night_command;
use crate::noctura::Noctura;
use crate::player::PlayerState;
use crate::theme::{TEXT, TEXT_MUTED};

impl PlayerState {
    /// La pornirea playerului, cu alegerea de data trecută, și la fiecare schimbare.
    pub fn use_night_sound(&mut self, on: bool) {
        self.night_sound = on;
        if let Some(video) = &self.video {
            video.command(&night_command(on));
        }
    }
}

/// Tot rândul se poate apăsa, nu doar comutatorul, ca în Setări.
pub fn night_row(state: &PlayerState, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let click = cx.listener(|noctura, _: &ClickEvent, _, cx| {
        if let Some(player) = &mut noctura.player {
            let on = !player.night_sound;
            player.use_night_sound(on);
            player.wake();
        }
        cx.notify();
    });
    let text = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(
            div()
                .text_size(px(15.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(TEXT))
                .child(tr("Sunete puternice mai încet").to_string()),
        )
        .child(
            div()
                .text_size(px(13.))
                .text_color(rgb(TEXT_MUTED))
                .child(tr("Exploziile mai încet, vocile mai tare").to_string()),
        );
    div()
        .id("player-night-sound")
        .flex()
        .items_center()
        .gap(px(12.))
        .px(px(12.))
        .py(px(10.))
        .rounded(px(8.))
        .cursor_pointer()
        .hover(|s| s.bg(rgba(0xFFFFFF14)))
        .on_press(click)
        .child(text)
        .child(switch(state.night_sound))
}
