//! Durata fiecărui episod, de la TMDB, pusă peste episoadele de la Cinemeta înainte
//! să se deschidă serialul, ca lista să spună cât ține un episod înainte de Redă.
//! Răspunsul se ține pe disc, câte unul pe serial. Orice nu merge lasă episoadele
//! cum erau; atunci lista ghicește din durata serialului (`Show::guessed_minutes`).

use std::path::Path;
use std::sync::atomic::Ordering;
use std::time::{Duration, SystemTime};

use crate::disk_json::{meta_file, read_json, write_json};
use crate::title_meta::{Episode, Meta};
use crate::tmdb_episodes::{EpisodeAnswer, EpisodeMinutes, episode_minutes};
use crate::tmdb_local::REFUSED;

pub async fn add_episode_minutes(http: &reqwest::Client, meta: &mut Meta) {
    if REFUSED.load(Ordering::Relaxed) || meta.stremio_kind.as_deref() != Some("series") {
        return;
    }
    let Some(imdb) = meta.stremio_id.clone() else {
        return;
    };
    if !imdb.starts_with("tt") || meta.episodes.is_empty() {
        return;
    }
    if let Some(found) = cached(http, &imdb, &meta.episodes).await {
        apply(&mut meta.episodes, &found);
    }
}

/// Cât ținem un răspuns căruia îi lipsesc episoade înainte să întrebăm din nou.
const RECHECK: Duration = Duration::from_secs(24 * 60 * 60);

/// Din fișier, cât timp are toate episoadele știute; la un serial care continuă
/// apar episoade noi, și atunci întrebăm din nou, dar cel mult o dată pe zi:
/// TMDB nu știe nici el durata episoadelor viitoare (sau a unor seriale întregi),
/// iar fără pauza asta fiecare deschidere a serialului ar aștepta după TMDB.
async fn cached(
    http: &reqwest::Client,
    imdb: &str,
    episodes: &[Episode],
) -> Option<Vec<EpisodeMinutes>> {
    let path = meta_file(&["tmdb", imdb, "episodes"]);
    if let Some(saved) = read_json::<Vec<EpisodeMinutes>>(&path)
        && (covers(&saved, episodes) || fresh(&path))
    {
        return Some(saved);
    }
    let mut seasons = Vec::new();
    for episode in episodes {
        seasons.push(episode.season);
    }
    match episode_minutes(http, imdb, &seasons).await {
        Ok(EpisodeAnswer::Found(found)) => {
            if let Err(error) = write_json(&path, &found) {
                eprintln!("noctura: nu pot salva duratele episoadelor: {error:#}");
            }
            Some(found)
        }
        Ok(EpisodeAnswer::KeyRefused) => {
            eprintln!("noctura: TMDB refuză cheia; episoadele rămân fără durată");
            REFUSED.store(true, Ordering::Relaxed);
            None
        }
        Err(error) => {
            eprintln!("noctura: TMDB nu dă duratele episoadelor pentru {imdb}: {error:#}");
            None
        }
    }
}

fn fresh(path: &Path) -> bool {
    let Ok(changed) = path.metadata().and_then(|file| file.modified()) else {
        return false;
    };
    match SystemTime::now().duration_since(changed) {
        Ok(age) => age < RECHECK,
        Err(_) => true,
    }
}

/// Fiecare episod dintr-un sezon (nu speciale) are o durată în fișier.
pub fn covers(saved: &[EpisodeMinutes], episodes: &[Episode]) -> bool {
    for episode in episodes {
        if episode.season > 0 && find(saved, episode).is_none() {
            return false;
        }
    }
    true
}

/// Doar episoadele fără durată: capitolele de pe archive.org o au exactă, din fișier.
pub fn apply(episodes: &mut [Episode], found: &[EpisodeMinutes]) {
    for episode in episodes {
        if episode.minutes.is_none() {
            episode.minutes = find(found, episode);
        }
    }
}

fn find(found: &[EpisodeMinutes], episode: &Episode) -> Option<u32> {
    for known in found {
        if known.season == episode.season && known.number == episode.number {
            return Some(known.minutes);
        }
    }
    None
}
