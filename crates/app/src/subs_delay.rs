//! Sincronizarea subtitrării: când o subtitrare descărcată vine decalată față de
//! film, o muți câte o zecime de secundă (G mai devreme, H mai târziu; cu Shift,
//! câte o secundă), ca în VLC. Fiecare pistă își ține decalajul ei: alt fișier are
//! alt decalaj, iar dacă oprești subtitrarea și o pornești la loc, rămâne cum ai
//! potrivit-o. Decalajul e în zecimi întregi, ca zece apăsări pe + să dea fix 1 s,
//! nu 0,9999999. Fără mpv, ca regulile să se poată testa (`player_subs_delay.rs`).

use crate::lang::{local_number, tr};
use crate::subs_state::Subs;

/// O apăsare: o zecime de secundă; cu Shift, o secundă.
pub const STEP: i32 = 1;
pub const BIG_STEP: i32 = 10;
/// Un minut în fiecare parte ajunge și pentru o subtitrare făcută după alt montaj.
const LIMIT: i32 = 600;

impl Subs {
    /// Decalajul pistei care se vede, în zecimi de secundă; 0 cu subtitrările oprite.
    pub fn delay(&self) -> i32 {
        match self.shown.and_then(|index| self.tracks.get(index)) {
            Some(track) => track.delay,
            None => 0,
        }
    }

    /// Mută pista care se vede și întoarce noul decalaj; `None` dacă nu se vede niciuna.
    pub fn shift(&mut self, by: i32) -> Option<i32> {
        let index = self.shown?;
        let track = self.tracks.get_mut(index)?;
        track.delay = (track.delay + by).clamp(-LIMIT, LIMIT);
        Some(track.delay)
    }

    /// Ce scrie mesajul din mijloc: decalajul, dacă tocmai a fost schimbat, altfel limba.
    pub fn hud_line(&self) -> String {
        match self.hud_delay && self.shown.is_some() {
            true => tr("Decalaj subtitrare: {}").replace("{}", &delay_text(self.delay())),
            false => self.hud_text(),
        }
    }
}

/// „+0.3 s”, „−1.2 s”, „0.0 s”: cu semn, ca să se vadă încotro e mutată.
pub fn signed_seconds(tenths: i32) -> String {
    let sign = match tenths {
        0 => "",
        1.. => "+",
        _ => "−",
    };
    let size = tenths.unsigned_abs();
    format!("{sign}{}.{} s", size / 10, size % 10)
}

/// Ca mai sus, cu virgula limbii alese.
pub fn delay_text(tenths: i32) -> String {
    local_number(signed_seconds(tenths))
}

/// Cum îl vrea mpv (`sub-delay`): secunde cu punct, pozitiv = subtitrarea mai târziu.
pub fn mpv_seconds(tenths: i32) -> String {
    let sign = match tenths < 0 {
        true => "-",
        false => "",
    };
    let size = tenths.unsigned_abs();
    format!("{sign}{}.{}", size / 10, size % 10)
}
