//! De unde se reia un titlu început. Întâi contează poziția fișierului pornit. Un
//! film are însă des mai multe surse (torrente), iar cursa dintre ele
//! (`noctura_race.rs`) poate alege alta decât data trecută: fișierul ei n-are atunci
//! poziție, iar filmul pornea de la început. Atunci luăm ultima poziție din titlu.
//! La un episod nu, fiindcă ultimul fișier atins din serial poate fi alt episod.

use noctura_library::{Library, Progress};

use crate::catalog::Item;
use crate::history::source_of;

/// Unde ai rămas în fișierul `file_id` sau, la un film pornit din altă sursă, în titlu.
pub fn resume_progress(
    library: &Library,
    file_id: i64,
    item: &Item,
) -> anyhow::Result<Option<Progress>> {
    let own = library.file_progress(file_id)?;
    if own.is_some() || item.episode.is_some() {
        return Ok(own);
    }
    library.title_progress(source_of(item), &item.id)
}

/// Partea din film (0–1) de unde va continua un film început, ca motorul să ceară
/// bucata aceea din timp, încă din cursă. Câștigătorul nu se știe încă, deci luăm
/// ultima poziție din titlu. `None` la un film nou, văzut până la capăt sau la un
/// episod.
pub fn resume_share(library: &Library, item: &Item) -> Option<f64> {
    if item.episode.is_some() {
        return None;
    }
    let progress = library.title_progress(source_of(item), &item.id).ok()??;
    share_of(&progress)
}

/// Partea unei poziții salvate, dacă se poate relua de acolo.
pub fn share_of(progress: &Progress) -> Option<f64> {
    if progress.finished || progress.position_s <= 0. || progress.duration_s <= 0. {
        return None;
    }
    Some((progress.position_s / progress.duration_s).min(1.))
}
