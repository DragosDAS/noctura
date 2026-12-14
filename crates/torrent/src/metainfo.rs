//! Metadatele torrentelor deschise din magnet, ținute minte între „Redă”-uri. Un
//! magnet are doar infohash-ul: lista de fișiere vine de la peers, iar librqbit o
//! cere din nou la fiecare deschidere, chiar dacă torrentul e deja în sesiune sau
//! filmul e tot pe disc. Cât durează asta se vede în jurnal, la „lista de fișiere”:
//! de obicei o secundă, la un roi slab mult mai mult. Așa că păstrăm fișierul
//! `.torrent` al fiecărui magnet în `.pieces`, lângă `<infohash>.bitv`, cu aceeași
//! soartă: `pieces::forget` le șterge pe amândouă odată cu filmul.
//!
//! Un link `.torrent` (Internet Archive) nu trece pe aici: infohash-ul lui se află
//! abia după descărcare, iar Arhiva poate schimba fișierul când se schimbă itemul.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use librqbit::{Magnet, Session};

use crate::pieces;

/// Infohash-ul unui magnet, scris ca în restul motorului (hex, litere mici).
pub fn magnet_hash(source: &str) -> Option<String> {
    if !source.starts_with("magnet:") {
        return None;
    }
    let magnet = Magnet::parse(source).ok()?;
    Some(magnet.as_id20()?.as_string())
}

/// Trackerele din magnet (`tr=`). Fișierul păstrat le are pe ale primului magnet;
/// alt add-on poate da același torrent cu alte trackere, și nu vrem să le pierdem.
pub fn magnet_trackers(source: &str) -> Vec<String> {
    if !source.starts_with("magnet:") {
        return Vec::new();
    }
    match Magnet::parse(source) {
        Ok(magnet) => magnet.trackers,
        Err(_) => Vec::new(),
    }
}

pub fn path(cache: &Path, info_hash: &str) -> PathBuf {
    pieces::folder(cache).join(format!("{info_hash}.torrent"))
}

/// Fișierul `.torrent` al unui magnet: întâi de la torrentul din sesiune (alt
/// episod, același film a doua oară), apoi de pe disc.
pub fn known(session: &Arc<Session>, cache: &Path, info_hash: &str) -> Option<Vec<u8>> {
    if let Some(bytes) = in_session(session, info_hash) {
        return Some(bytes);
    }
    std::fs::read(path(cache, info_hash)).ok()
}

fn in_session(session: &Arc<Session>, info_hash: &str) -> Option<Vec<u8>> {
    let hash = info_hash.parse().ok()?;
    let torrent = session.get(librqbit::api::TorrentIdOrHash::Hash(hash))?;
    let bytes = torrent
        .with_metadata(|meta| meta.torrent_bytes.to_vec())
        .ok()?;
    match bytes.is_empty() {
        true => None,
        false => Some(bytes),
    }
}

/// Scrie fișierul printr-unul temporar, ca o oprire la jumătate să nu lase un
/// `.torrent` stricat; unul stricat oricum se șterge și lista se cere din nou.
pub fn save(cache: &Path, info_hash: &str, bytes: &[u8]) {
    let final_path = path(cache, info_hash);
    if final_path.exists() {
        return;
    }
    let temporary = final_path.with_extension("torrent.tmp");
    let written = std::fs::create_dir_all(pieces::folder(cache))
        .and_then(|()| std::fs::write(&temporary, bytes))
        .and_then(|()| std::fs::rename(&temporary, &final_path));
    if let Err(error) = written {
        eprintln!(
            "noctura-torrent: nu pot păstra {}: {error}",
            final_path.display()
        );
    }
}
