//! Cât ține un episod, scris în lista serialului: exact când se știe (de la TMDB,
//! `episode_minutes.rs`, sau din fișierul unui capitol de pe archive.org), altfel
//! „≈” ghicit din durata pe care Cinemeta o dă serialului întreg.

use crate::duration_text::duration;
use crate::title_meta::{Episode, Meta};

/// Peste atâtea minute, durata de la Cinemeta nu e a unui episod, ci a tuturor
/// episoadelor adunate (la un serial cu 18 episoade: 1014 min).
const SUMMED_OVER: u32 = 150;

pub fn episode_length(meta: Option<&Meta>, episode: &Episode) -> String {
    if let Some(minutes) = episode.minutes {
        return duration(minutes.into());
    }
    match meta.and_then(guessed_minutes) {
        Some(minutes) => format!("≈ {}", duration(minutes.into())),
        None => String::new(),
    }
}

/// Durata unui episod după cea a serialului; `None` dacă nu se știe.
pub fn guessed_minutes(meta: &Meta) -> Option<u32> {
    let minutes = meta.minutes?;
    if minutes <= SUMMED_OVER {
        return Some(minutes);
    }
    // Specialele (sezonul 0) de obicei nu intră în durata serialului.
    let mut count = 0;
    for episode in &meta.episodes {
        if episode.season > 0 {
            count += 1;
        }
    }
    match count {
        0 => None,
        _ => Some((minutes / count).max(1)),
    }
}
