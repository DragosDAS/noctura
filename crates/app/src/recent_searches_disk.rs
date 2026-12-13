//! Căutările recente pe disc, în `recent-searches.json` din folderul profilului
//! (`viewer_path.rs`): fiecare profil le are pe ale lui, deci și „Copii”. Nu se
//! sincronizează între dispozitive: sunt doar o scurtătură pentru ecranul ăsta.

use crate::disk_json::{read_json, write_json};
use crate::recent_searches::Recent;
use crate::viewer_path::viewer_path;

const FILE: &str = "recent-searches.json";

/// Lista profilului de acum; goală la prima pornire sau dacă fișierul e stricat.
pub fn load() -> Vec<Recent> {
    read_json::<Vec<Recent>>(&viewer_path(FILE)).unwrap_or_default()
}

/// O eroare nu e gravă: lista rămâne valabilă cât e aplicația deschisă.
pub fn save(list: &[Recent]) {
    if let Err(error) = write_json(&viewer_path(FILE), &list) {
        eprintln!("noctura: nu pot salva căutările recente: {error:#}");
    }
}
