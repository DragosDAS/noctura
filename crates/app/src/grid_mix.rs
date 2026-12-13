//! Ordinea grilelor Filme și Seriale. Înainte, grila arăta mereu prima pagină a
//! catalogului popular, doar pornită din alt loc. Acum ia și categoriile aduse de
//! la Cinemeta la pornirea asta (`noctura_discover.rs`) și le ordonează pentru om:
//! potrivirea cu gusturile, popularitatea și mult noroc (`jitter`), ca grila să
//! arate alte titluri la fiecare pornire și la fiecare clic pe filă.

use std::collections::HashSet;

use crate::catalog::Card;
use crate::film::film_card;
use crate::film_pool::Pool;
use crate::jitter::jitter;
use crate::movie_genres::{GenreDef, genres_of};
use crate::movies_disk::AddonMovie;
use crate::profile::Profile;
use crate::rank::{appeal, done, taste_match};
use crate::taste::Taste;

/// Grila e pentru răsfoit: norocul cântărește cât gustul, ca să apară de toate.
const LUCK: f32 = 1.;
const FIT: f32 = 0.5;

pub fn movie_mix(
    pool: &Pool,
    profile: &Profile,
    taste: &Taste,
    seed: u64,
    defs: &[GenreDef],
) -> Vec<AddonMovie> {
    let mut scored: Vec<(f32, AddonMovie)> = Vec::new();
    let len = pool.films.len();
    for (order, film) in pool.films.iter().enumerate() {
        if film.kind != "movie" {
            continue;
        }
        let mut score = FIT * taste_match(film, profile) + appeal(film, order, len);
        // Cele pornite deja rămân în grilă, dar mai jos.
        if done(taste.note_of(&film.id)) {
            score -= 1.;
        }
        let movie = AddonMovie {
            id: film.id.clone(),
            title: film.title.clone(),
            year: film.year,
            poster: film.poster.clone(),
            genres: genres_of(&film.genres, defs),
            rating: film.rating,
            minutes: film.minutes,
        };
        scored.push((score + LUCK * jitter(seed, &film.id), movie));
    }
    scored.sort_by(|a, b| b.0.total_cmp(&a.0));
    scored.into_iter().map(|(_, movie)| movie).collect()
}

/// Serialele populare și cele din categoriile de seriale, o dată fiecare.
pub fn series_mix(pool: &Pool, popular: &[Card], profile: &Profile, seed: u64) -> Vec<Card> {
    let mut known: HashSet<String> = HashSet::new();
    let mut scored: Vec<(f32, Card)> = Vec::new();
    let len = popular.len().max(1);
    for (order, card) in popular.iter().enumerate() {
        if known.insert(card.item.id.to_string()) {
            let score = 0.4 * (1. - order as f32 / len as f32);
            scored.push((score + LUCK * jitter(seed, &card.item.id), card.clone()));
        }
    }
    let len = pool.films.len();
    for (order, film) in pool.films.iter().enumerate() {
        if film.kind == "series" && known.insert(film.id.clone()) {
            let score = FIT * taste_match(film, profile) + appeal(film, order, len);
            scored.push((score + LUCK * jitter(seed, &film.id), film_card(film)));
        }
    }
    scored.sort_by(|a, b| b.0.total_cmp(&a.0));
    scored.into_iter().map(|(_, card)| card).collect()
}
