//! Sincronizarea sunetului în player: Ctrl+G și Ctrl+H și butoanele din coloana
//! „Sunet” (`player_audio_sync.rs`) mută sunetul, iar mpv îl redă mai devreme sau
//! mai târziu. Regulile sunt în `audio_delay.rs`. La alt film sau episod decalajul
//! pornește iar de la 0: fiecare are playerul lui (`PlayerState::open`), cu un mpv
//! nou, iar decalajul unui fișier lipit prost nu e al celui următor.

use std::time::Instant;

use gpui::Keystroke;

use crate::audio_delay::{BIG_STEP, STEP, shifted};
use crate::player::PlayerState;

impl PlayerState {
    /// Mută sunetul cu `by` milisecunde și o spune în mijlocul ecranului.
    pub fn shift_audio(&mut self, by: i32) {
        self.audio_delay = shifted(self.audio_delay, by);
        if let Some(video) = &self.video {
            video.delay_audio(self.audio_delay);
        }
        self.audio_hud_at = Some(Instant::now());
    }

    /// Înapoi la cum a venit fișierul.
    pub fn reset_audio_delay(&mut self) {
        self.shift_audio(-self.audio_delay);
    }
}

/// 50 ms; cu Shift, o jumătate de secundă.
pub fn audio_step(shift: bool) -> i32 {
    match shift {
        true => BIG_STEP,
        false => STEP,
    }
}

/// Ctrl+G: sunetul mai devreme; Ctrl+H: mai târziu. G și H fără Ctrl rămân ale
/// subtitrării, ca în VLC. `None` pentru orice altă tastă.
pub fn audio_key(keystroke: &Keystroke) -> Option<i32> {
    let held = &keystroke.modifiers;
    if !held.control || held.platform || held.alt {
        return None;
    }
    let step = audio_step(held.shift);
    match keystroke.key.as_str() {
        "g" => Some(-step),
        "h" => Some(step),
        _ => None,
    }
}
