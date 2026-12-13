//! Ce arată fereastra de detalii și imaginea mare despre un titlu, oricare ar fi
//! sursa: archive.org dă fișierul video și licența, Cinemeta (sau alt add-on Stremio)
//! dă posterul, fundalul, genurile, distribuția și episoadele. Se ține și pe disc
//! (`web_meta.rs`); câmpurile noi au `serde(default)`, ca fișierele vechi să meargă.

// Datele titlului sunt comune cu telefonul (`noctura-core`); aici rămân
// textele de pe ecran, cu genurile traduse.
pub use noctura_core::title_meta::{Episode, License, Meta};

use crate::duration_text::duration;
use crate::genre_names::genre_title;

/// „2010 · 1 h 52 min”; nota IMDb se desenează separat (`rating_badge.rs`), din ce se știe; gol dacă nu se știe nimic.
pub fn meta_line(meta: &Meta) -> String {
    let mut parts = Vec::new();
    if let Some(year) = meta.year {
        parts.push(year.to_string());
    }
    // La seriale, Cinemeta dă adesea toate episoadele adunate („1014 min”), care
    // nu spune nimic; câte sezoane are se vede deja în fereastra serialului.
    if let Some(minutes) = meta.minutes
        && !is_series(meta)
    {
        parts.push(duration(minutes.into()));
    }
    if !meta.genres.is_empty() {
        parts.push(genre_names(&meta.genres));
    }
    parts.join(" · ")
}

/// Serial după add-on (`series`) sau după episoadele știute, și pentru capitolele
/// unui serial de pe archive.org, care nu trece prin Cinemeta.
fn is_series(meta: &Meta) -> bool {
    meta.stremio_kind.as_deref() == Some("series") || !meta.episodes.is_empty()
}

/// Titlul de arătat: cel tradus de TMDB, altfel `name`, cel de pe card.
pub fn shown_title(meta: Option<&Meta>, name: &str) -> String {
    match meta.and_then(|meta| meta.local_title.clone()) {
        Some(title) => title,
        None => name.to_string(),
    }
}

/// Genurile Cinemeta („Sci-Fi”) în limba aplicației; cele necunoscute rămân cum sunt.
fn genre_names(genres: &[String]) -> String {
    let mut names = Vec::new();
    for genre in genres {
        names.push(genre_title(genre).current());
    }
    names.join(", ")
}
