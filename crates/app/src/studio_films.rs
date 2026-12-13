//! Filmele studiourilor preferate (`favorite_studios.rs`): lista de la TMDB
//! (`tmdb_company.rs`), apoi detaliile Cinemeta ale fiecăruia, ca să aibă afiș,
//! genuri, actori și notă ca orice alt card. Detaliile stau pe disc
//! (`stremio_cache.rs`), deci doar prima pornire le cere. Totul în paralel; un
//! film care nu răspunde lipsește doar el.

use futures::future::join_all;
use noctura_addons::Meta;

use crate::film::Film;
use crate::stremio_cache::load_stremio;
use crate::tmdb_company::{company_films, imdb_of};
use crate::tmdb_studios::Studio;

pub async fn fetch_studio_films(http: reqwest::Client, studios: Vec<Studio>) -> Vec<Film> {
    let mut waiting = Vec::new();
    for studio in &studios {
        waiting.push(films_of(&http, studio));
    }
    let mut films = Vec::new();
    for found in join_all(waiting).await {
        films.extend(found);
    }
    films
}

async fn films_of(http: &reqwest::Client, studio: &Studio) -> Vec<Film> {
    let mut waiting = Vec::new();
    for tmdb in company_films(http, studio.id).await {
        waiting.push(film_from(http, tmdb, &studio.name));
    }
    let mut films = Vec::new();
    for film in join_all(waiting).await.into_iter().flatten() {
        films.push(film);
    }
    films
}

async fn film_from(http: &reqwest::Client, tmdb: u64, studio: &str) -> Option<Film> {
    let imdb = imdb_of(http, tmdb).await?;
    let addon = crate::cinemeta::addon();
    match load_stremio(http, &addon, "movie", &imdb).await {
        Ok(meta) => Some(film_of(&imdb, &meta, studio)),
        Err(error) => {
            eprintln!("noctura: Cinemeta nu știe {imdb} (de la {studio}): {error:#}");
            None
        }
    }
}

/// Studioul e cel după care l-am căutat; TMDB mai poate ști și altele.
pub fn film_of(imdb: &str, meta: &Meta, studio: &str) -> Film {
    let rating = meta.imdb_rating.as_ref().and_then(|rating| rating.first());
    Film {
        id: imdb.to_string(),
        kind: "movie".to_string(),
        title: meta.name.clone(),
        year: meta.year(),
        poster: meta.poster.clone(),
        genres: meta.genre_list(),
        cast: meta.cast_list(),
        directors: meta.directors(),
        rating: rating.and_then(|text| text.parse().ok()),
        studios: vec![studio.to_string()],
        minutes: meta.minutes(),
    }
}
