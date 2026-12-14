//! Oprirea la ora de somn: după 15, 30 sau 60 de minute ori la finalul episodului,
//! filmul trece singur pe pauză. În ultimele `FADE` secunde sunetul scade treptat,
//! ca oprirea să nu te trezească. Stă în `Noctura`, nu în player: la trecerea
//! singură la episodul următor playerul se face din nou, iar ora opririi trebuie să
//! rămână. Nu se salvează pe disc: o repornire a aplicației o anulează.

use std::time::{Duration, Instant};

use crate::lang::tr;

/// Cât durează scăderea sunetului dinaintea opririi, în secunde.
pub const FADE: f64 = 10.;

/// Variantele cu minute din panou.
pub const MINUTES: [u64; 3] = [15, 30, 60];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SleepChoice {
    Off,
    Minutes(u64),
    /// La finalul episodului care rulează, fără „Urmează”.
    AfterEpisode,
}

pub struct Sleep {
    pub choice: SleepChoice,
    /// Ora opririi, la variantele cu minute.
    until: Option<Instant>,
    /// Cât din volum primește acum mpv: 1, în afară de ultimele `FADE` secunde.
    /// Volumul ales de om (`PlayerState::volume`) rămâne neatins.
    pub level: f32,
}

impl Default for Sleep {
    fn default() -> Self {
        Sleep {
            choice: SleepChoice::Off,
            until: None,
            level: 1.,
        }
    }
}

impl Sleep {
    /// O alegere din panou; aceleași minute alese din nou o iau de la capăt.
    pub fn choose(&mut self, choice: SleepChoice, now: Instant) {
        self.choice = choice;
        self.until = match choice {
            SleepChoice::Minutes(minutes) => Some(now + Duration::from_secs(minutes * 60)),
            SleepChoice::Off | SleepChoice::AfterEpisode => None,
        };
    }

    pub fn on(&self) -> bool {
        self.choice != SleepChoice::Off
    }

    /// Secundele până la oprire; `None` cât e oprită. La „după episod” vin din cât
    /// mai are episodul, deci un salt înapoi în film le mărește la loc.
    pub fn seconds_left(&self, now: Instant, position: f64, duration: f64) -> Option<f64> {
        match self.choice {
            SleepChoice::Off => None,
            SleepChoice::Minutes(_) => {
                let until = self.until?;
                Some(until.saturating_duration_since(now).as_secs_f64())
            }
            SleepChoice::AfterEpisode if duration > 0. => Some((duration - position).max(0.)),
            // Cât nu se știe cât durează episodul, nu se știe nici cât mai e.
            SleepChoice::AfterEpisode => None,
        }
    }
}

/// Cât din volum se aude când mai sunt `left` secunde: tot, până la ultimele
/// `FADE` secunde, apoi tot mai puțin, până la liniște.
pub fn fade_level(left: f64) -> f32 {
    (left / FADE).clamp(0., 1.) as f32
}

/// „23 min” pe buton și în panou, rotunjit în sus, ca la 30 de secunde după
/// alegere să scrie tot 30; în ultimul minut, secundele.
pub fn left_text(left: f64) -> String {
    let seconds = left.ceil() as u64;
    match seconds >= 60 {
        true => tr("{} min").replace("{}", &seconds.div_ceil(60).to_string()),
        false => tr("{} s").replace("{}", &seconds.to_string()),
    }
}
