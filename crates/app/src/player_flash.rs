//! Un mesaj scurt în mijlocul ecranului pentru ce schimbă tastele în plus: viteza
//! („1.5×”) sau pista audio („Engleză · Surround 5.1”). Se poartă ca mesajul de
//! volum (`player_hud.rs`): apare pe loc și dispare singur după o secundă.

use std::time::Instant;

use gpui::Div;

use crate::player::PlayerState;
use crate::player_hud::hud;
use crate::player_sound::hud_opacity;

#[derive(Default)]
pub struct Flash {
    icon: &'static str,
    text: String,
    at: Option<Instant>,
}

impl PlayerState {
    pub fn flash(&mut self, icon: &'static str, text: String) {
        self.flash = Flash {
            icon,
            text,
            at: Some(Instant::now()),
        };
    }
}

pub fn flash_hud(state: &PlayerState) -> Option<Div> {
    let flash = &state.flash;
    flash.at?;
    Some(hud(
        state,
        flash.icon,
        flash.text.clone(),
        hud_opacity(flash.at),
    ))
}
