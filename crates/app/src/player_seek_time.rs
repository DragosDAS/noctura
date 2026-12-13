//! Ora de deasupra barei de progres, care urmează mouse-ul pe orizontală: unde
//! ajungi dacă dai click acolo sau, cât tragi de bară, unde sare filmul când dai
//! drumul. Are aspectul etichetelor de pe butoanele playerului (`tooltip.rs`).

use gpui::{Div, ParentElement, Styled, div, px, relative, rgb, rgba};

use crate::player::PlayerState;
use crate::player_progress::clock;
use crate::theme::TEXT;

/// Lățimea în care se centrează eticheta; încape și „1:02:45”.
const WIDTH: f32 = 80.;

pub fn seek_time(state: &PlayerState) -> Option<Div> {
    let at = state.seek_drag.or(state.seek_hover)?;
    let duration = state.duration();
    // Până citește mpv durata, n-avem ce oră să arătăm.
    if duration <= 0. {
        return None;
    }
    let label = div()
        .px(px(8.))
        .py(px(4.))
        .rounded(px(6.))
        .bg(rgba(0x111626F2))
        .text_size(px(13.))
        .text_color(rgb(TEXT))
        .child(clock(duration * at as f64));
    let centered = div()
        .absolute()
        .bottom(px(26.))
        .left(relative(at))
        .ml(px(-WIDTH / 2.))
        .w(px(WIDTH))
        .flex()
        .justify_center()
        .child(label);
    Some(centered)
}
