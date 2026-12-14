//! Butonul ⏭ „Episodul următor” din rândul de comenzi, ca pe Netflix: oricând în
//! episod, nu doar la final, pornește episodul de după (și din sezonul următor).
//! Apare doar când îl știm (`Noctura::find_next`).

use gpui::{ClickEvent, Context, Div, Stateful, StatefulInteractiveElement};

use crate::lang::tr;
use crate::noctura::Noctura;
use crate::player_buttons::button;
use crate::theme::TEXT;

pub fn next_button(cx: &mut Context<Noctura>) -> Stateful<Div> {
    let click = cx.listener(|noctura, _: &ClickEvent, window, cx| noctura.start_next(window, cx));
    let label = tr("Episodul următor (Shift+N)").to_string();
    button("player-next", "player-next", label, 28., TEXT).on_click(click)
}
