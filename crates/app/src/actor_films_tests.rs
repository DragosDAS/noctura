//! Filmele actorilor preferați: pe cine căutăm, ce păstrăm din căutare și cum
//! ajung în recomandări și în rândul „Cu X”.

use crate::actor_films::played_by;
use crate::favorite_actors::favorite_actors;
use crate::film::Film;
use crate::film_pool::film_pool;
use crate::movies_disk::AddonMovie;
use crate::movies_list::MoviesState;
use crate::people_rows::people_shelves;
use crate::profile::{Profile, profile};
use crate::recommend::recommended;
use crate::recommend_profile_tests::{SEEN, films};
use crate::taste_tests_util::movie;
use crate::rich_catalog::parse_rich;
use crate::taste::Taste;
use crate::taste_tests_util::{NOW, ids, pool_of, watched};

fn statham(id: &str, year: u32, rating: f32, other: &str) -> Film {
    Film {
        cast: vec!["Jason Statham".to_string(), other.to_string()],
        ..movie(id, year, &["Action", "Thriller"], Some(rating))
    }
}

#[test]
fn the_three_most_liked_actors_are_searched() {
    let mut profile = Profile::default();
    for (key, like) in [("c:ana", 5.), ("c:ion", 3.), ("c:dan", 2.), ("c:eva", 1.5)] {
        profile.likes.insert(key.to_string(), like);
    }
    profile.likes.insert("c:abia".to_string(), 0.5);
    profile.likes.insert("d:christopher nolan".to_string(), 9.);
    assert_eq!(favorite_actors(&profile), ["ana", "ion", "dan"]);
}

#[test]
fn only_films_the_actor_plays_in_are_kept() {
    let body = r#"{"metas":[
        {"id":"tt1","name":"Jason Statham Stole My Bike","releaseInfo":"2027"},
        {"id":"tt2","name":"Wrath of Man","cast":["Jason Statham","Holt McCallany"]},
        {"id":"tt3","name":"Jason Bourne","cast":["Matt Damon"],"imdbRating":"6.6"}
    ]}"#;
    let found = played_by("jason statham", parse_rich(body, "movie").unwrap());
    let titles: Vec<&str> = found.iter().map(|film| film.title.as_str()).collect();
    assert_eq!(titles, ["Wrath of Man"]);
}

#[test]
fn actor_films_join_the_pool_without_doubles() {
    let mut movies = MoviesState::default();
    movies.found.addons.push(AddonMovie {
        id: "crank".to_string(),
        title: "Crank".to_string(),
        year: Some(2006),
        poster: None,
        genres: Vec::new(),
        rating: None,
        minutes: None,
    });
    movies
        .actor_films
        .push(statham("crank", 2006, 6.9, "Amy Smart"));
    let pool = film_pool(&movies);
    assert_eq!(pool.films.len(), 1);
    assert_eq!(pool.get("crank").unwrap().rating, Some(6.9));
}

#[test]
fn a_statham_fan_gets_the_films_and_a_row_with_the_actor() {
    let mut taste = Taste::default();
    for id in SEEN.iter().chain(&["beekeeper", "wrath"]) {
        watched(&mut taste, id, 0.95);
    }
    let mut all = films();
    all.push(statham("beekeeper", 2024, 6.3, "Emmy Raver-Lampman"));
    all.push(statham("wrath", 2021, 7.1, "Holt McCallany"));
    let mut pool = pool_of(all);
    let liked = profile(&taste, &pool, NOW);
    assert_eq!(favorite_actors(&liked)[0], "jason statham");
    assert!(people_shelves(&pool, &liked, &taste, 1).is_empty());
    // Ce aduce căutarea după „jason statham”.
    let found = [
        ("crank", 2006, 6.9, "Amy Smart"),
        ("transporter2", 2005, 6.3, "Amber Valletta"),
        ("expendables", 2010, 6.4, "Sylvester Stallone"),
        ("meg", 2018, 6.1, "Li Bingbing"),
        ("working_man", 2025, 6.2, "David Harbour"),
    ];
    for (id, year, rating, other) in found {
        pool.add(statham(id, year, rating, other));
    }
    let shelves = people_shelves(&pool, &liked, &taste, 1);
    assert!(
        shelves[0].name.contains("Jason Statham"),
        "{}",
        shelves[0].name
    );
    let picked = ids(&recommended(&pool, &liked, &taste, 1, NOW));
    assert!(picked.contains(&"crank".to_string()), "{picked:?}");
    assert!(!picked.contains(&"wrath".to_string()), "{picked:?}");
}
