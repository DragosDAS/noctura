//! Ce bucăți are fiecare film din cache, ținute minte între porniri. Fără ele,
//! librqbit citea tot fișierul la fiecare prima „Redă” după pornirea aplicației, ca
//! să afle ce e pe disc: 13 GB de pe un disc USB au durat aproape două minute, timp
//! în care filmul nu pornea. Cu ele verifică doar câteva bucăți, la întâmplare, și
//! citește tot doar dacă vreuna nu se potrivește (vezi `patches/librqbit`,
//! `bitv_folder.rs`). Stau în folderul ascuns `.pieces` din cache, câte un fișier
//! `<infohash>.bitv` pentru fiecare torrent, lângă `<infohash>.torrent` cu lista
//! lui de fișiere, la cele deschise din magnet (`metainfo.rs`).

use std::path::{Path, PathBuf};

/// Numele folderului din cache; `cache_scan.rs` îl sare, nu e un film.
pub const PIECES: &str = ".pieces";

pub fn folder(cache: &Path) -> PathBuf {
    cache.join(PIECES)
}

/// Fișierele unui torrent scos din cache: un film descărcat din nou pornește de la
/// zero, iar o listă veche de bucăți ar trimite librqbit la verificarea întreagă.
/// `.torrent`-ul pleacă odată cu ele, ca folderul să nu crească la nesfârșit.
pub fn forget(cache: &Path, info_hash: &str) {
    for extension in ["bitv", "torrent"] {
        let path = folder(cache).join(format!("{info_hash}.{extension}"));
        if let Err(error) = std::fs::remove_file(&path)
            && error.kind() != std::io::ErrorKind::NotFound
        {
            eprintln!("noctura-torrent: nu pot șterge {}: {error}", path.display());
        }
    }
}
