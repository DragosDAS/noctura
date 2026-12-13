//! Rotița mouse-ului sau două degete pe trackpad, peste film: volumul, câte 10%,
//! cu mesajul de volum. Trackpadul trimite multe mișcări mici, așa că le adunăm și
//! schimbăm volumul o dată la `STEP` pixeli; o rotiță trimite rânduri întregi, iar
//! un rând socotim tot `STEP`, deci o treaptă a rotiței e 10%. Direcția e a sistemului:
//! mișcarea care ar urca o pagină înapoi spre început dă volumul mai tare. Peste
//! panouri (episoade, subtitrări) rotița le derulează pe ele, care au `occlude`.

use crate::player::PlayerState;

/// Câți pixeli de rotiță fac o treaptă de volum.
pub const STEP: f32 = 50.;

impl PlayerState {
    pub fn wheel_volume(&mut self, delta: f32) {
        let (steps, rest) = wheel_steps(self.wheel, delta);
        self.wheel = rest;
        if steps != 0 {
            self.change_volume(0.1 * steps as f32);
        }
    }
}

/// Câte trepte întregi s-au adunat și ce rămâne pentru data viitoare. La schimbarea
/// direcției o luăm de la capăt, ca restul vechi să nu mănânce mișcarea nouă.
pub fn wheel_steps(stored: f32, delta: f32) -> (i32, f32) {
    let mut total = match stored * delta < 0. {
        true => delta,
        false => stored + delta,
    };
    let steps = (total / STEP).trunc() as i32;
    total -= steps as f32 * STEP;
    (steps, total)
}
