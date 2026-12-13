//! Toate titlurile pe care le știe aplicația acum, ca `Film`: cele populare din
//! add-on-uri, categoriile aduse de la Cinemeta la pornirea asta (`discover`),
//! paginile aduse la derulare, filmele actorilor și studiourilor preferate
//! (`actor_films.rs`, `studio_films.rs`) și filmele de pe archive.org. Ordinea
//! contează: cele de la început sunt cele mai populare (`rank.rs` le dă un mic avans).
//! Un titlu apare o dată; ce știe în plus o altă listă despre el se adaugă.

use crate::film::Film;
use crate::movie_genres::GenreDef;
use crate::movies_disk::AddonMovie;
use crate::movies_list::MoviesState;

pub use noctura_core::pool::Pool;

pub fn film_pool(movies: &MoviesState) -> Pool {
    let mut pool = Pool::default();
    for movie in &movies.found.addons {
        pool.add(addon_film(movie, &movies.genres));
    }
    // Câte unul din fiecare categorie, pe rând, ca nicio categorie să nu fie „mai populară”.
    let longest = movies.discover.iter().map(|row| row.films.len()).max();
    for index in 0..longest.unwrap_or(0) {
        for row in &movies.discover {
            if let Some(film) = row.films.get(index) {
                pool.add(film.clone());
            }
        }
    }
    for movie in &movies.more {
        pool.add(addon_film(movie, &movies.genres));
    }
    for film in &movies.actor_films {
        pool.add(film.clone());
    }
    for film in &movies.studio_films {
        pool.add(film.clone());
    }
    for film in archive_films(movies) {
        pool.add(film);
    }
    pool
}

pub fn addon_film(movie: &AddonMovie, defs: &[GenreDef]) -> Film {
    Film {
        id: movie.id.clone(),
        kind: "movie".to_string(),
        title: movie.title.clone(),
        year: movie.year,
        poster: movie.poster.clone(),
        genres: stremio_names(&movie.genres, defs),
        rating: movie.rating,
        minutes: movie.minutes,
        ..Film::default()
    }
}

/// Un film de pe archive.org are genurile în căutarea cărora a apărut.
fn archive_films(movies: &MoviesState) -> Vec<Film> {
    let mut films: Vec<Film> = Vec::new();
    for def in &movies.genres {
        let genre = stremio_names(std::slice::from_ref(&def.id), &movies.genres);
        for item in movies.found.archive.get(&def.id).into_iter().flatten() {
            match films.iter_mut().find(|film| film.id == item.id) {
                Some(film) => film.genres.extend(genre.clone()),
                None => films.push(Film {
                    id: item.id.clone(),
                    kind: "archive".to_string(),
                    title: item.title.clone(),
                    year: item.year,
                    genres: genre.clone(),
                    ..Film::default()
                }),
            }
        }
    }
    films
}

/// Genurile noastre (`genres.json`) în numele Cinemeta, ca toate să se compare la fel.
pub fn stremio_names(ids: &[String], defs: &[GenreDef]) -> Vec<String> {
    let mut names = Vec::new();
    for id in ids {
        for def in defs {
            if def.id == *id {
                names.push(def.stremio.first().cloned().unwrap_or(def.id.clone()));
            }
        }
    }
    names
}
