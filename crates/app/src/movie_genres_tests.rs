//! Genurile ecranului Filme: fișierul din `indexers/movies/`, traducerea genurilor
//! Stremio și cardurile fiecărui filtru.

use crate::home_rows::RowItem;
use crate::movie_genres::{genres_of, parse_genres};
use crate::movies_disk::AddonMovie;
use crate::movies_list::{MoviesState, movie_cards, shown_genres};

const FILE: &str = include_str!("../../../indexers/movies/genres.json");

fn row(id: &str) -> RowItem {
    RowItem {
        id: id.to_string(),
        title: id.to_string(),
        year: None,
    }
}

fn state() -> MoviesState {
    let mut state = MoviesState {
        genres: parse_genres(FILE).unwrap().genres,
        ..MoviesState::default()
    };
    let archive = &mut state.found.archive;
    archive.insert("comedy".into(), vec![row("c1"), row("c2"), row("both")]);
    archive.insert("horror".into(), vec![row("h1"), row("both")]);
    state.found.addons.push(AddonMovie {
        id: "tt1".into(),
        title: "Din add-on".into(),
        year: Some(1950),
        poster: None,
        genres: vec!["horror".into()],
        rating: None,
        minutes: None,
    });
    state
}

#[test]
fn the_genres_file_reads_and_maps_stremio_names() {
    let file = parse_genres(FILE).unwrap();
    assert!(file.genres.len() >= 6);
    let names = ["Sci-Fi".to_string(), "thriller".to_string()];
    assert_eq!(genres_of(&names, &file.genres), ["scifi", "thriller"]);
    assert!(genres_of(&["Biography".to_string()], &file.genres).is_empty());
}

#[test]
fn only_genres_with_titles_get_a_chip() {
    let mut ids = Vec::new();
    for def in shown_genres(&state()) {
        ids.push(def.id);
    }
    assert_eq!(ids, ["comedy", "horror"]);
}

#[test]
fn all_takes_one_title_from_each_genre_in_turn() {
    let mut ids = Vec::new();
    for card in movie_cards(&state()) {
        ids.push(card.item.id.to_string());
    }
    // Filmele din add-on-uri vin primele, apoi câte unul din fiecare gen.
    assert_eq!(ids, ["tt1", "c1", "h1", "c2", "both"]);
}

#[test]
fn a_genre_shows_its_archive_and_addon_titles() {
    let mut state = state();
    state.picked = Some("horror".into());
    let mut ids = Vec::new();
    for card in movie_cards(&state) {
        ids.push(card.item.id.to_string());
    }
    assert_eq!(ids, ["tt1", "h1", "both"]);
}

#[test]
fn another_launch_starts_the_grid_elsewhere() {
    let mut state = state();
    state.seed = 1;
    let mut ids = Vec::new();
    for card in movie_cards(&state) {
        ids.push(card.item.id.to_string());
    }
    // Și genurile, și titlurile fiecărui gen pornesc cu unul mai încolo.
    assert_eq!(ids, ["tt1", "both", "c2", "h1", "c1"]);
}
