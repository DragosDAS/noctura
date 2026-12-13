//! Rândurile pe genuri de pe Acasă: alt început la alt `seed`, fără filme repetate.

use std::collections::HashSet;

use crate::home_mix::genre_shelves;
use crate::movie_genres::parse_genres;
use crate::movies_disk::AddonMovie;
use crate::movies_list::MoviesState;

const FILE: &str = include_str!("../../../indexers/movies/genres.json");

fn state() -> MoviesState {
    let mut state = MoviesState {
        genres: parse_genres(FILE).unwrap().genres,
        ..MoviesState::default()
    };
    for index in 0..10 {
        state.found.addons.push(AddonMovie {
            id: format!("c{index}"),
            title: format!("c{index}"),
            year: None,
            poster: None,
            genres: vec!["comedy".into(), "drama".into()],
            rating: None,
            minutes: None,
        });
    }
    state
}

fn first_ids(seed: u64) -> Vec<String> {
    let mut taken = HashSet::new();
    let shelves = genre_shelves(&state(), seed, &mut taken);
    let mut ids = Vec::new();
    for card in &shelves[0].cards {
        ids.push(card.item.id.to_string());
    }
    ids
}

#[test]
fn a_film_shows_up_in_one_genre_row_only() {
    // Toate sunt și comedii, și drame: al doilea rând ar fi gol, deci lipsește.
    let mut taken = HashSet::new();
    let shelves = genre_shelves(&state(), 0, &mut taken);
    assert_eq!(shelves.len(), 1);
    assert_eq!(taken.len(), 10);
}

#[test]
fn another_seed_starts_the_row_elsewhere() {
    assert_eq!(first_ids(0)[0], "c0");
    assert_ne!(first_ids(0), first_ids(3));
    assert_eq!(first_ids(3).len(), 10);
}

#[test]
fn films_already_on_home_are_left_out() {
    let mut taken = HashSet::new();
    taken.insert("c0".to_string());
    let shelves = genre_shelves(&state(), 0, &mut taken);
    assert_eq!(shelves[0].cards.len(), 9);
}
