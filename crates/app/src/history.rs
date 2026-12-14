//! Legătura dintre aplicație și istoricul de vizionare (`noctura-library`): ce se
//! scrie când pornește un film sau un episod și de unde se reia. Un titlu de pe
//! Internet Archive are sursa „archive-org” și identificatorul ca id; un serial
//! dintr-un add-on are sursa „stremio” și id-ul IMDb. Rândul „Continuă
//! vizionarea” e în `history_shelf.rs`.

use noctura_library::{Library, MediaFile, Title};
use noctura_torrent::Opened;

use crate::archive::{SOURCE, thumb_url};
use crate::archive_picks::{all, item};
use crate::catalog::{Art, Item, Origin, Watched};
use crate::resume_point::resume_progress;
use crate::viewer_path::viewer_path;

/// Sursa serialelor din add-on-uri, în istoric.
pub const STREMIO: &str = "stremio";

/// Fără bibliotecă aplicația merge mai departe, doar fără istoric. Fiecare
/// profil are biblioteca lui; a profilului principal e `Noctura/library.db`.
pub fn open_library() -> Option<Library> {
    let library = match Library::open(&viewer_path("library.db")) {
        Ok(library) => library,
        Err(error) => {
            eprintln!("noctura: biblioteca n-a pornit: {error:#}");
            return None;
        }
    };
    move_demo_titles(&library);
    Some(library)
}

/// Primele versiuni scriau titlurile demo cu sursa „demo” și numele ca id. Acum
/// sunt titluri Internet Archive ca toate celelalte; le mutăm, cu progres cu tot.
/// Fără rânduri vechi, fiecare pas e o singură căutare care nu găsește nimic.
fn move_demo_titles(library: &Library) {
    for known in all() {
        let title = title_of(&item(known.id, known.name));
        if let Err(error) = library.retag("demo", known.name, &title) {
            eprintln!("noctura: nu pot muta {} în istoric: {error:#}", known.name);
        }
    }
}

/// Sursa titlului în istoric, după de unde vine.
pub fn source_of(item: &Item) -> &'static str {
    match item.origin {
        Origin::Archive => SOURCE,
        Origin::Addon { .. } => STREMIO,
    }
}

fn title_of(item: &Item) -> Title {
    let poster = match (&item.origin, &item.art) {
        (Origin::Archive, _) => thumb_url(&item.id),
        (Origin::Addon { .. }, Art::Poster(url)) => url.to_string(),
        (Origin::Addon { .. }, _) => String::new(),
    };
    let kind = match item.episode {
        Some(_) => "series",
        None => "movie",
    };
    Title {
        kind: kind.to_string(),
        name: item.name.to_string(),
        poster,
        source: source_of(item).to_string(),
        source_id: item.id.to_string(),
    }
}

/// Scrie în istoric filmul care pornește; dă id-ul fișierului, pentru poziție.
/// `link` e linkul .torrent, ca filmul să pornească din nou și după ștergerea din cache.
pub fn remember(library: &Library, item: &Item, link: &str, opened: &Opened) -> Option<i64> {
    let mut file = MediaFile {
        infohash: opened.info_hash.clone(),
        file_index: opened.file_index as i64,
        file_name: opened.file_name.clone(),
        magnet: link.to_string(),
        season: None,
        episode: None,
    };
    // Fiecare episod e un fișier separat, cu progresul lui.
    if let Some(episode) = &item.episode {
        file.season = episode.season.map(i64::from);
        file.episode = Some(i64::from(episode.number));
    }
    match library.watch(&title_of(item), &file) {
        Ok(id) => Some(id),
        Err(error) => {
            eprintln!("noctura: nu pot scrie în istoric {}: {error:#}", item.name);
            None
        }
    }
}

/// De unde pornește fișierul: unde ai rămas (`resume_point.rs`) sau, după un film
/// văzut până la capăt (ori niciodată pornit), de la început.
pub fn start_at(library: &Library, file_id: i64, item: &Item) -> f64 {
    match resume_progress(library, file_id, item) {
        Ok(Some(progress)) if !progress.finished => progress.position_s,
        Ok(_) => 0.,
        Err(error) => {
            eprintln!("noctura: nu pot citi poziția din istoric: {error:#}");
            0.
        }
    }
}

/// Cât dura filmul la ultima vizionare; 0 dacă n-a mai fost pornit.
pub fn duration_of(library: &Library, file_id: i64, item: &Item) -> f64 {
    match resume_progress(library, file_id, item) {
        Ok(Some(progress)) => progress.duration_s,
        _ => 0.,
    }
}

/// Unde ai rămas într-un titlu început și nevăzut până la capăt.
pub fn watched(library: &Library, id: &str) -> Option<Watched> {
    match library.title_progress(SOURCE, id) {
        Ok(Some(progress)) if !progress.finished => Some(Watched::from_progress(&progress)),
        _ => None,
    }
}
