//! „Se termină la 23:41” în fereastra de detalii, sub butoane (`details_header.rs`).
//! La un titlu început se socotește din ce a mai rămas, iar la unul nou din durata
//! filmului sau a episodului ales. La seriale nu folosim durata dată serialului
//! întreg, care la unele e a tuturor episoadelor adunate, ci doar pe a episodului.

use crate::details::DetailsState;
use crate::end_time::ends_at;
use crate::noctura_versions::chosen_episode;
use crate::title_meta::Meta;

pub fn ends_note(state: &DetailsState) -> Option<String> {
    let d = &state.details;
    if let Some(watched) = d.watched {
        let left = watched.duration_s - watched.position_s;
        return match watched.duration_s > 0. && left >= 1. {
            true => Some(ends_at(left)),
            false => None,
        };
    }
    let meta = d.meta.as_ref()?;
    let minutes = match chosen_episode(Some(meta), state.episode) {
        Some(episode) => episode.minutes?,
        None => film_minutes(meta)?,
    };
    Some(ends_at(f64::from(minutes) * 60.))
}

fn film_minutes(meta: &Meta) -> Option<u32> {
    match meta.stremio_kind.as_deref() {
        Some("series") => None,
        _ => meta.minutes.filter(|minutes| *minutes > 0),
    }
}
