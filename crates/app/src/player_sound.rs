//! Sunetul playerului: mut, volumul și mesajul „Volum 60%” care apare scurt în
//! mijlocul ecranului când volumul se schimbă de la tastatură. Mutul păstrează
//! nivelul, ca la revenire sunetul să fie la fel de tare ca înainte. Volumul merge
//! până la 150% (`volume_boost.rs`).

use std::time::{Duration, Instant};

use crate::player::PlayerState;
use crate::volume_boost::{limited, remembered};

/// Cât stă mesajul de volum pe ecran înainte să înceapă să se estompeze, și cât
/// durează estomparea, în secunde.
const HUD_STAY: f32 = 0.8;
const HUD_FADE: f32 = 0.3;

/// Cât rămâne glisorul după o atingere. Pe un ecran tactil nu există „mouse-ul
/// deasupra”, deci fără asta glisorul n-ar apărea niciodată.
const TAP_STAY: Duration = Duration::from_secs(3);

/// Cât de vizibil e un mesaj din mijlocul ecranului arătat la `at`, între 0 și 1.
/// Îl folosesc și subtitrările (`player_hud.rs`), ca mesajele să se poarte la fel.
pub fn hud_opacity(at: Option<Instant>) -> f32 {
    let Some(at) = at else {
        return 0.;
    };
    let late = at.elapsed().as_secs_f32() - HUD_STAY;
    1. - (late / HUD_FADE).clamp(0., 1.)
}

impl PlayerState {
    /// Sunetul filmului de dinainte (`Prefs::volume`), ca să nu pornească iar la 100%.
    /// Niciodată peste 100%, chiar dacă cineva a scris altceva în `prefs.json`.
    pub fn use_sound(&mut self, volume: f32, muted: bool) {
        self.volume = remembered(volume);
        self.muted = muted;
        if let Some(video) = &self.video {
            video.set_volume(self.volume);
            video.set_muted(self.muted);
        }
    }

    pub fn toggle_mute(&mut self) {
        self.muted = !self.muted;
        if let Some(video) = &self.video {
            video.set_muted(self.muted);
        }
    }

    /// Volumul nou, între 0 și 1,5 (150%). Cine schimbă volumul vrea să audă, deci
    /// scoate și mutul.
    pub fn set_volume(&mut self, volume: f32) {
        self.volume = limited(volume);
        if self.muted {
            self.toggle_mute();
        }
        if let Some(video) = &self.video {
            video.set_volume(self.volume);
        }
    }

    /// Săgețile sus și jos: ±10%, până la 150%, cu mesajul din mijlocul ecranului.
    pub fn change_volume(&mut self, step: f32) {
        // Rotunjim la zeci, ca după un glisor tras de mână să ajungem tot la 60%, nu la 63%.
        let level = ((self.volume + step) * 10.).round() / 10.;
        self.set_volume(level);
        self.show_volume_hud();
    }

    pub fn show_volume_hud(&mut self) {
        self.volume_hud_at = Some(Instant::now());
    }

    /// Cât de vizibil e mesajul de volum, între 0 și 1.
    pub fn volume_hud_opacity(&self) -> f32 {
        hud_opacity(self.volume_hud_at)
    }

    /// Iconița butonului de volum, după nivel: mut, încet sau tare.
    pub fn volume_icon(&self) -> &'static str {
        if self.muted || self.volume == 0. {
            return "player-muted";
        }
        match self.volume < 0.5 {
            true => "player-volume-low",
            false => "player-volume",
        }
    }

    /// Butonul de volum: oprește sau pornește sunetul și arată glisorul.
    pub fn mute_and_reveal(&mut self) {
        self.toggle_mute();
        self.reveal_volume();
    }

    /// Un click sau o atingere pe volum ține glisorul pe ecran încă `TAP_STAY`.
    pub fn reveal_volume(&mut self) {
        if !self.volume_shown() {
            self.volume_opened += 1;
        }
        self.volume_tapped_at = Some(Instant::now());
    }

    /// Glisorul se vede cu mouse-ul deasupra sau scurt după o atingere.
    pub fn volume_shown(&self) -> bool {
        let tapped = match self.volume_tapped_at {
            Some(at) => at.elapsed() < TAP_STAY,
            None => false,
        };
        self.volume_open || tapped
    }

    /// Mouse-ul a intrat peste butonul de volum sau a ieșit de acolo.
    pub fn hover_volume(&mut self, hovered: bool) {
        if hovered && !self.volume_shown() {
            self.volume_opened += 1;
        }
        self.volume_open = hovered;
    }
}
