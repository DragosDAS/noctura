//! Filmele din cataloagele add-on-urilor instalate, pentru ecranul Filme: câte o
//! pagină odată (`catalog_pages.rs`), prima la intrarea pe ecran, celelalte la
//! derulare. Genurile Stremio ale fiecărui film se traduc în genurile noastre
//! (`movie_genres.rs`). Cinemeta intră doar când e pornit și un add-on de
//! stream-uri (`browse_list`).

use noctura_addons::{Addon, Preview};

use crate::catalog_pages::browse_page;
use crate::movie_genres::{GenreDef, genres_of};
use crate::movies_disk::AddonMovie;

/// `None` când niciun catalog n-a răspuns: atunci rămân filmele de data trecută.
/// Altfel filmele paginii și cât sare pagina următoare.
pub async fn browse_addons(
    http: reqwest::Client,
    addons: Vec<Addon>,
    defs: Vec<GenreDef>,
    skip: usize,
) -> Option<(Vec<AddonMovie>, usize)> {
    let page = browse_page(&http, &addons, "movie", skip).await;
    match page.answered {
        true => Some((to_movies(&page.previews, &defs), page.step)),
        false => None,
    }
}

fn to_movies(previews: &[Preview], defs: &[GenreDef]) -> Vec<AddonMovie> {
    let mut movies: Vec<AddonMovie> = Vec::new();
    for preview in previews {
        let seen = movies.iter().any(|movie| movie.id == preview.id);
        if seen || preview.id.is_empty() || preview.kind != "movie" {
            continue;
        }
        movies.push(AddonMovie {
            id: preview.id.clone(),
            title: preview.name.clone(),
            year: preview.year(),
            poster: preview.poster.clone(),
            genres: genres_of(&preview.genre_list(), defs),
            rating: preview.rating(),
            minutes: preview.minutes(),
        });
    }
    movies
}
