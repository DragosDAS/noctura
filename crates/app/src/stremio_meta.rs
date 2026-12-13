//! Detaliile unui titlu de la un add-on Stremio (`noctura_addons::Meta`) în forma pe
//! care o desenează aplicația (`Meta`): peste metadatele de la archive.org (fișierul
//! video și licența rămân), sau singure, pentru un titlu găsit doar într-un add-on.

use crate::archive_text::strip_html;
use crate::title_meta::{Episode, Meta};

/// Pune peste `meta` ce știe add-on-ul; ce nu știe rămâne cum era.
pub fn enrich(meta: &mut Meta, found: &noctura_addons::Meta, credit: &str) {
    if let Some(about) = &found.description
        && !about.trim().is_empty()
    {
        meta.about = strip_html(about);
    }
    if let Some(year) = found.year() {
        meta.year = Some(year);
    }
    if let Some(minutes) = found.minutes() {
        meta.minutes = Some(minutes);
    }
    // Cinemeta scrie unele nume cu entități HTML („O&apos;Dea”).
    meta.genres = clean(found.genre_list());
    meta.cast = clean(found.cast_list());
    meta.directors = clean(found.directors());
    if let Some(rating) = found.imdb_rating.as_ref().and_then(|r| r.first()) {
        meta.rating = rating.parse().ok();
    }
    meta.poster = found.poster.clone();
    meta.background = found.background.clone();
    // Doar dacă add-on-ul are unul; altfel rămâne cel știut de dinainte.
    if let Some(trailer) = found.trailer() {
        meta.trailer = Some(trailer);
    }
    meta.stremio_id = Some(found.id.clone());
    meta.stremio_kind = Some(found.kind.clone());
    // Capitolele de pe archive.org rămân (au fișierele lor); Cinemeta le dă doar id-ul,
    // imaginea și, unde lipsește, titlul.
    let episodes = episodes_of(&found.videos);
    match meta.episodes.is_empty() {
        true => meta.episodes = episodes,
        false => add_to_chapters(&mut meta.episodes, &episodes),
    }
    meta.credit = Some(credit.to_string());
}

/// Un capitol se potrivește cu episodul cu același număr din primul sezon.
fn add_to_chapters(chapters: &mut [Episode], episodes: &[Episode]) {
    for chapter in chapters {
        let Some(known) = episodes
            .iter()
            .find(|e| e.season == 1 && e.number == chapter.number)
        else {
            continue;
        };
        chapter.id = known.id.clone();
        // Cadrul din video bate imaginea Cinemeta: pentru serialele vechi adresa
        // de la Cinemeta dă adesea 404, iar cadrul de pe archive.org există sigur.
        if chapter.thumbnail.is_none() {
            chapter.thumbnail = known.thumbnail.clone();
        }
        if chapter.title.is_empty() {
            chapter.title = known.title.clone();
        }
    }
}

fn clean(names: Vec<String>) -> Vec<String> {
    let mut cleaned = Vec::new();
    for name in names {
        cleaned.push(strip_html(&name));
    }
    cleaned
}

/// Un titlu care există doar într-un add-on, fără nimic de la archive.org.
pub fn meta_of(found: &noctura_addons::Meta, credit: &str) -> Meta {
    let mut meta = Meta {
        title: found.name.clone(),
        ..Meta::default()
    };
    enrich(&mut meta, found, credit);
    meta
}

/// Episodele în ordine, cu „specialele” (sezonul 0) la sfârșit; un episod fără
/// număr de sezon sau de episod nu se poate cere unui add-on, deci se sare.
fn episodes_of(videos: &[noctura_addons::Video]) -> Vec<Episode> {
    let mut episodes = Vec::new();
    for video in videos {
        let (Some(season), Some(number)) = (video.season_no(), video.episode_no()) else {
            continue;
        };
        episodes.push(Episode {
            id: video.id.clone(),
            season,
            number,
            title: video.label(),
            file: None,
            minutes: None,
            thumbnail: video.thumbnail.clone(),
        });
    }
    episodes.sort_by_key(|episode| (episode.season == 0, episode.season, episode.number));
    episodes
}
