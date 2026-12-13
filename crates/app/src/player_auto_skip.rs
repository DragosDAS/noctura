//! „Sari singur peste intro” (Setări → Redare): când episodul intră într-un intro
//! marcat în capitole, filmul sare la finalul lui, ca la butonul „Sari peste intro”,
//! și spune asta scurt în mijlocul ecranului, ca saltul să nu pară o greșeală.
//! O singură dată pe episod: dacă te întorci în intro după aceea, sau dacă ai fost
//! deja dincolo de el și dai înapoi, înseamnă că vrei să-l vezi, așa că rulează.
//! Rezumatul („Sari peste rezumat”) nu se sare singur: alegerea vorbește de intro.

use std::time::Instant;

use gpui::Context;

use crate::chapters::Skippable;
use crate::noctura::Noctura;
use crate::player::PlayerState;

/// Ține de playerul deschis, deci de un singur episod: următorul pornește cu altul.
#[derive(Default)]
pub struct AutoSkip {
    /// Intro-ul a fost deja sărit în acest episod, singur sau de la buton.
    pub done: bool,
    /// Cel mai departe unde a ajuns filmul, în secunde; după el știm că ai trecut
    /// deja de intro, chiar dacă acum dai înapoi în el.
    pub furthest: f64,
    /// Când s-a sărit singur, pentru mesajul din mijlocul ecranului.
    pub hud_at: Option<Instant>,
}

/// Dacă intro-ul de acum trebuie sărit singur. `now` e ce se poate sări acum și
/// unde se termină (`PlayerState::skippable`).
pub fn should_skip(
    on: bool,
    playing: bool,
    seen: &AutoSkip,
    now: Option<(Skippable, f64)>,
) -> bool {
    let Some((Skippable::Intro, end)) = now else {
        return false;
    };
    on && playing && !seen.done && seen.furthest < end
}

impl PlayerState {
    /// Chemată o dată pe secundă (`noctura_next.rs`); `true` dacă a sărit acum.
    fn try_auto_skip(&mut self, on: bool) -> bool {
        let skip = should_skip(on, self.playing, &self.auto_skip, self.skippable());
        // Abia după verificare: altfel poziția de acum, din intro, ar conta deja.
        self.auto_skip.furthest = self.auto_skip.furthest.max(self.position());
        if !skip || !self.skip_intro() {
            return false;
        }
        eprintln!("noctura: am sărit singur peste intro");
        self.auto_skip.hud_at = Some(Instant::now());
        true
    }
}

impl Noctura {
    pub fn auto_skip_intro(&mut self, cx: &mut Context<Self>) {
        let on = self.prefs.auto_skip_intro;
        let Some(player) = &mut self.player else {
            return;
        };
        if player.try_auto_skip(on) {
            cx.notify();
        }
    }
}
