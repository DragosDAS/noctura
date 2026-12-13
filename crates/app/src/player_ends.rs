//! Sub titlul din player, mic și stins: „Se termină la 23:41” (`end_time.rs`).
//! Ține cont de viteza de redare și dispare cât filmul încă nu-și știe durata
//! sau când a ajuns la final.

use gpui::{Div, ParentElement, Styled, div, px, rgb};

use crate::end_time::{ends_at, real_seconds};
use crate::player::PlayerState;
use crate::theme::TEXT_MUTED;

pub fn ends_line(state: &PlayerState) -> Option<Div> {
    let duration = state.duration();
    let left = real_seconds(duration - state.position(), state.speed);
    if duration <= 0. || left < 1. {
        return None;
    }
    Some(
        div()
            .text_size(px(13.))
            .text_color(rgb(TEXT_MUTED))
            .child(ends_at(left)),
    )
}
