//! Sincronizarea subtitrării în player: tastele G și H și butoanele din panoul de
//! subtitrări (`player_subs_sync.rs`) mută pista care se vede, iar mpv o arată
//! mai devreme sau mai târziu. Regulile sunt în `subs_delay.rs`. La alt film sau
//! episod nu e nimic de pus la zero: fiecare pornește cu playerul lui
//! (`PlayerState::open`), deci cu un mpv nou și cu piste noi, toate la 0.

use std::time::Instant;

use crate::player::PlayerState;
use crate::subs_delay::{BIG_STEP, STEP};

impl PlayerState {
    /// Mută subtitrarea care se vede cu `by` zecimi de secundă și o spune în
    /// mijlocul ecranului; cu subtitrările oprite, mesajul spune doar asta.
    pub fn shift_subtitles(&mut self, by: i32) {
        if let Some(delay) = self.subs.shift(by)
            && let Some(video) = &self.video
        {
            video.delay_subtitles(delay);
        }
        self.subs.hud_delay = true;
        self.subs.hud_at = Some(Instant::now());
    }

    /// Înapoi la cum a venit fișierul.
    pub fn reset_subtitle_delay(&mut self) {
        let delay = self.subs.delay();
        self.shift_subtitles(-delay);
    }
}

/// O zecime de secundă; cu Shift, o secundă întreagă.
pub fn delay_step(shift: bool) -> i32 {
    match shift {
        true => BIG_STEP,
        false => STEP,
    }
}
