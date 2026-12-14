//! Oprirea la ora de somn ca parte din `Noctura` (`sleep_timer.rs`): alegerea din
//! panou și verificarea de o dată pe secundă, din bucla lui „Urmează”
//! (`noctura_next.rs`). Bucla merge și cât fereastra nu se redesenează (acoperită
//! sau cu ecranul stins), deci filmul se oprește oricum.

use std::time::Instant;

use gpui::Context;

use crate::noctura::Noctura;
use crate::sleep_timer::{SleepChoice, fade_level};

impl Noctura {
    pub fn choose_sleep(&mut self, choice: SleepChoice, cx: &mut Context<Self>) {
        self.sleep.choose(choice, Instant::now());
        // „Oprit” în timp ce sunetul scădea: îl readuce întreg chiar acum.
        self.sleep_tick(cx);
        cx.notify();
    }

    /// Sunetul din ultimele secunde și oprirea, la timp.
    pub fn sleep_tick(&mut self, cx: &mut Context<Self>) {
        let Some(player) = &mut self.player else {
            return;
        };
        let left = self
            .sleep
            .seconds_left(Instant::now(), player.position(), player.duration());
        let mut level = match left {
            Some(left) => fade_level(left),
            None => 1.,
        };
        let done = match (self.sleep.choice, left) {
            (SleepChoice::AfterEpisode, _) => player.at_end(),
            (SleepChoice::Minutes(_), Some(left)) => left <= 0.,
            _ => false,
        };
        if done {
            eprintln!("noctura: oprire la ora de somn");
            if player.playing {
                player.toggle_play();
            }
            // Ca „Anulează” pe cardul „Urmează”: episodul următor nu mai pornește singur.
            player.next.cancelled = true;
            player.next.countdown_from = None;
            self.sleep.choose(SleepChoice::Off, Instant::now());
            level = 1.;
            // Pe pauză nu mai vin cadre care să redeseneze; butonul trebuie să arate „Redă”.
            cx.notify();
        }
        // Cât scade, nivelul se trimite la fiecare pas: o săgeată de volum apăsată
        // între timp l-ar fi readus întreg. După aceea, o dată, volumul întreg.
        if let Some(video) = &player.video
            && (level < 1. || self.sleep.level < 1.)
        {
            video.set_volume(player.volume * level);
        }
        self.sleep.level = level;
    }
}
