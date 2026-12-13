//! Teste pentru sursele Internet Archive oprite (`archive_off.rs`): niciun rând,
//! nicio grilă și nicio listă de recomandări nu mai are titluri de pe archive.org,
//! nici din cache, iar filmele din add-on-uri rămân. Bug-ul din 29 noiembrie 2026:
//! sursele erau oprite în Setări, dar Acasă, Filme și Poze arătau tot archive.org.

use std::collections::HashSet;

use crate::archive_off::{
    ARCHIVE, ARCHIVE_IMAGES, drop_archive_shelves, forget_archive_movies, is_archive, source_on,
};
use crate::builtin_sources::builtin_sources;
use crate::catalog::{Card, Shelf};
use crate::film_pool::film_pool;
use crate::found_cards::card_of;
use crate::home_mix::genre_shelves;
use crate::home_rows::RowItem;
use crate::lang::ALL;
use crate::lang_find::find_text;
use crate::movie_genres::parse_genres;
use crate::movies_disk::AddonMovie;
use crate::movies_list::{MoviesState, addon_card, movie_cards, shown_genres};

#[test]
fn the_names_are_the_real_sources() {
    let mut sources = builtin_sources();
    let mut names = Vec::new();
    for source in &sources {
        names.push(source.name);
    }
    assert!(names.contains(&ARCHIVE) && names.contains(&ARCHIVE_IMAGES));
    for source in &mut sources {
        source.enabled = source.name != ARCHIVE && source.name != ARCHIVE_IMAGES;
    }
    assert!(!source_on(&sources, ARCHIVE));
    assert!(!source_on(&sources, ARCHIVE_IMAGES));
    assert!(source_on(&sources, "Cinemeta"));
    // O sursă necunoscută (redenumită, de pildă) nu golește aplicația.
    assert!(source_on(&sources, "Altceva"));
}

#[test]
fn home_rows_lose_every_archive_title() {
    let mut shelves = vec![
        shelf(
            "Continuă vizionarea",
            vec![card_of("Sintel", "Sintel", None), film("tt1")],
        ),
        shelf(
            "Film noir",
            vec![card_of("DetourColor", "Detour", Some(1945))],
        ),
        shelf("Filme populare", vec![film("tt2")]),
    ];
    drop_archive_shelves(&mut shelves);
    assert_eq!(shelves.len(), 2, "rândul doar cu archive.org pleacă");
    for shelf in &shelves {
        assert_no_archive(&shelf.cards);
    }
    assert_eq!(shelves[0].cards.len(), 1);
}

#[test]
fn movies_from_the_cache_lose_archive_titles() {
    let mut movies = cached_movies();
    assert!(
        movie_cards(&movies)
            .iter()
            .any(|card| is_archive(&card.item))
    );
    forget_archive_movies(&mut movies);
    let cards = movie_cards(&movies);
    assert_no_archive(&cards);
    assert_eq!(cards.len(), 1, "filmul din add-on rămâne");
    for film in &film_pool(&movies).films {
        assert_ne!(film.kind, "archive", "{} în recomandări", film.id);
    }
    for shelf in genre_shelves(&movies, 7, &mut HashSet::new()) {
        assert_no_archive(&shelf.cards);
    }
    // Filtrul „Comedie” vine doar din archive.org; „Dramă” are filmul din add-on.
    let genres = shown_genres(&movies);
    assert_eq!(genres.len(), 1);
    assert_eq!(genres[0].id, "drama");
}

#[test]
fn the_photos_note_is_in_every_language() {
    let note = "Sursa de imagini e oprită. O poți porni din Setări, la „Surse și add-on-uri”.";
    for lang in ALL.into_iter().skip(1) {
        assert!(find_text(lang, note).is_some(), "lipsește la {lang:?}");
    }
}

/// Ca `movies.json` de pe Mac-ul omului: genuri de pe archive.org și un film din add-on.
fn cached_movies() -> MoviesState {
    let text = include_str!("../../../indexers/movies/genres.json");
    let mut movies = MoviesState {
        genres: parse_genres(text).expect("genres.json").genres,
        ..MoviesState::default()
    };
    let old = RowItem {
        id: "his_girl_friday".to_string(),
        title: "His Girl Friday".to_string(),
        year: Some(1940),
    };
    movies.found.archive.insert("comedy".to_string(), vec![old]);
    movies.found.addons.push(AddonMovie {
        id: "tt3".to_string(),
        title: "Dunkirk".to_string(),
        year: Some(2017),
        poster: Some("https://example.org/p.jpg".to_string()),
        genres: vec!["drama".to_string()],
        rating: Some(7.8),
        minutes: None,
    });
    movies
}

fn film(id: &str) -> Card {
    addon_card(&AddonMovie {
        id: id.to_string(),
        title: id.to_string(),
        year: Some(2024),
        poster: None,
        genres: Vec::new(),
        rating: None,
        minutes: None,
    })
}

fn shelf(name: &str, cards: Vec<Card>) -> Shelf {
    Shelf::new(name.to_string(), cards)
}

fn assert_no_archive(cards: &[Card]) {
    for card in cards {
        assert!(
            !is_archive(&card.item),
            "{} e de pe archive.org",
            card.item.id
        );
    }
}
