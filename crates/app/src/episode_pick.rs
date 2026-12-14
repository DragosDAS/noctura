//! Ce variantă pornește singură, fără cursă, la un episod dintr-un add-on. Alegerea
//! omului ține de serial, nu de episod: dacă a ales un pachet de sezon, episodul
//! următor e tot în el, sub alt fișier, deci îl căutăm după infohash. Apoi torrentul
//! episodului de dinainte: un pachet de sezon deja pornit are peers și viteză
//! dovedită, iar unul nou ar trebui găsit și încercat de la zero. Altfel decide
//! ordinea lui `pick::rank` și cursa (`noctura_episode_start.rs`).

use noctura_addons::Play;

use crate::pick_group::{Candidate, info_hash, key};
use crate::versions::Version;

/// Varianta de pornit singură: întâi alegerea omului (`chosen`, cheia din
/// bibliotecă), apoi torrentul episodului de dinainte (`same`, infohash), dacă e
/// printre candidații buni.
pub fn favourite(
    list: &[Version],
    ranked: &[Candidate],
    chosen: Option<&str>,
    same: Option<&str>,
) -> Option<Version> {
    if let Some(chosen) = chosen
        && let Some(version) = chosen_in(list, chosen)
    {
        return Some(version);
    }
    let same = same?;
    for candidate in ranked {
        if info_hash(&candidate.version.play).as_deref() == Some(same) {
            return Some(candidate.version.clone());
        }
    }
    None
}

/// Torrentele de încercat, pe rând, pentru episodul următor (`noctura_next_open.rs`):
/// varianta care ar porni singură, apoi candidații buni, fără linkuri directe și
/// fără același torrent de două ori. Cel mult `tries`.
pub fn prefetch_order(
    favourite: Option<Version>,
    ranked: &[Candidate],
    tries: usize,
) -> Vec<Version> {
    let mut order: Vec<Version> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    let mut all = Vec::new();
    all.extend(favourite);
    for candidate in ranked {
        all.push(candidate.version.clone());
    }
    for version in all {
        let Some(hash) = info_hash(&version.play) else {
            continue;
        };
        if order.len() >= tries || seen.contains(&hash) {
            continue;
        }
        seen.push(hash);
        order.push(version);
    }
    order
}

/// Varianta aleasă de om: aceeași cheie sau, la un pachet de sezon, același torrent.
fn chosen_in(list: &[Version], chosen: &str) -> Option<Version> {
    for version in list {
        if key(&version.play) == chosen {
            return Some(version.clone());
        }
    }
    let hash = hash_of_key(chosen)?;
    for version in list {
        if !version.playable() {
            continue;
        }
        if let Play::Torrent { .. } = version.play
            && info_hash(&version.play).as_deref() == Some(hash)
        {
            return Some(version.clone());
        }
    }
    None
}

/// Infohash-ul dintr-o cheie `hash:fișier` sau `hash` (`pick_group::key`); `None`
/// la cheile care sunt chiar linkuri.
pub fn hash_of_key(key: &str) -> Option<&str> {
    if key.contains("://") || key.starts_with("magnet:") {
        return None;
    }
    let hash = key.split(':').next()?;
    match hash.len() {
        40 => Some(hash),
        _ => None,
    }
}
