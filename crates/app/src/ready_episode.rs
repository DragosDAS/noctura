//! Ce trece de la episodul care se termină la cel care pornește: variantele lui,
//! cerute dinainte (`noctura_next_addon.rs`), torrentul deschis dinainte și cel al
//! episodului de dinainte. Le lasă `switch_episode`, le ia `play_episode`, în
//! același apel, deci câmpul din `Noctura` e plin doar o clipă.

use noctura_torrent::{BUFFER, Opened};

use crate::versions::Version;

/// Cât din sfârșitul fișierului cere motorul dinainte (`warm.rs`, `TAIL`): indexul
/// unui MKV sau al unui MP4 cu `moov` la final.
const TAIL: u64 = 2 * 1024 * 1024;
/// Partea din fișier care ajunge ca filmul să pornească fără pauze, ca în cursă
/// (`race_runner.rs`): o miime, cam 8–10 secunde la orice mărime.
const START_SHARE: u64 = 1000;

pub struct ReadyEpisode {
    /// Poziția episodului în lista serialului.
    pub index: usize,
    /// Variantele episodului, cerute dinainte; goale dacă n-au venit la timp.
    pub versions: Vec<Version>,
    /// Varianta deschisă dinainte, cu torrentul ei, dacă a adus destul ca să pornească.
    pub warm: Option<(Version, Opened)>,
    /// Infohash-ul episodului de dinainte, ca un pachet de sezon să fie refolosit.
    pub same: Option<String>,
}

/// Torrentul deschis dinainte are destul ca playerul să pornească direct cu el, fără
/// cursă: aceeași măsură ca în cursă, plus coada. `done` e partea descărcată din
/// fișier. Fără un player care să-l citească, librqbit aduce întâi prima bucată,
/// ultima, apoi restul în ordine, deci partea descărcată e mai ales începutul.
pub fn warm_enough(len: u64, done: f64) -> bool {
    if done >= 1. {
        return true;
    }
    let need = BUFFER.max(len / START_SHARE) + TAIL;
    let have = (done.clamp(0., 1.) * len as f64) as u64;
    have >= need.min(len)
}
