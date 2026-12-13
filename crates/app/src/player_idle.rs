//! Când se văd comenzile playerului. În timpul redării dispar după câteva
//! secunde fără mișcarea mouse-ului, ca să rămână doar filmul, și reapar estompat
//! la prima mișcare. Pe pauză și cu lista de episoade deschisă rămân pe ecran.

use std::time::{Duration, Instant};

use crate::player::PlayerState;

/// După atâta timp fără mișcarea mouse-ului, comenzile dispar.
const HIDE_AFTER: Duration = Duration::from_secs(3);
/// Cât durează estomparea comenzilor, la ieșire și la intrare, în secunde.
const FADE: f32 = 0.3;

impl PlayerState {
    /// Mouse-ul s-a mișcat sau s-a apăsat o tastă: comenzile reapar. Estomparea
    /// la intrare pornește doar dacă erau ascunse de tot, altfel ar clipi.
    pub fn wake(&mut self) {
        if self.controls_opacity() == 0. {
            self.shown_at = Instant::now();
        }
        self.active_at = Instant::now();
    }

    /// Cât de vizibile sunt comenzile, între 0 și 1. Pe pauză rămân mereu pe
    /// ecran; în timpul redării dispar treptat după `HIDE_AFTER`.
    pub fn controls_opacity(&self) -> f32 {
        let fade_in = (self.shown_at.elapsed().as_secs_f32() / FADE).min(1.);
        // Cât alegi un episod, o subtitrare, o sursă sau viteza, ori tragi de bara de
        // progres, comenzile nu dispar de sub mouse.
        let menu = self.episodes
            || self.subs_menu
            || self.sources_menu
            || self.speed_menu
            || self.seek_drag.is_some();
        if !self.playing || menu {
            return fade_in;
        }
        let idle = self.active_at.elapsed().saturating_sub(HIDE_AFTER);
        let fade_out = 1. - (idle.as_secs_f32() / FADE).min(1.);
        fade_in * fade_out
    }

    /// Cât timp trebuie redesenat ecranul la fiecare cadru: câteva secunde după o
    /// mișcare sau o tastă, pentru estompări. Filmul cere singur redesenarea, la
    /// fiecare cadru nou (vezi `Noctura::play`).
    pub fn needs_frames(&self) -> bool {
        self.active_at.elapsed() < HIDE_AFTER + Duration::from_secs(1)
    }
}
