//! Teste pentru duratele scrise (`duration_text.rs`) și rândul de sub titlul
//! cardurilor de film, cu durata citită din catalogul Cinemeta.

use crate::duration_text::{duration, year_and_length};
use crate::film::film_card;
use crate::rich_catalog::parse_rich;

// Testele rulează în română, limba de pornire.
#[test]
fn under_an_hour_stays_in_minutes() {
    assert_eq!(duration(1), "1 min");
    assert_eq!(duration(59), "59 min");
}

#[test]
fn an_hour_or_more_is_written_in_hours() {
    assert_eq!(duration(60), "1 h");
    assert_eq!(duration(120), "2 h");
    assert_eq!(duration(135), "2 h 15 min");
}

#[test]
fn a_card_shows_the_year_and_the_length_it_knows() {
    assert_eq!(year_and_length(Some(1974), Some(75)), "1974 · 1 h 15 min");
    assert_eq!(year_and_length(Some(1974), None), "1974");
    assert_eq!(year_and_length(None, Some(0)), "");
}

#[test]
fn film_cards_get_the_catalog_runtime_and_series_cards_do_not() {
    let body = r#"{"metas":[
        {"id":"tt1","name":"The Conversation","releaseInfo":"1974","runtime":"113 min"}
    ]}"#;
    let film = &parse_rich(body, "movie").unwrap()[0];
    assert_eq!(film.minutes, Some(113));
    assert_eq!(film_card(film).info.as_ref(), "1974 · 1 h 53 min");
    let body = r#"{"metas":[
        {"id":"tt2","name":"Serial lung","releaseInfo":"2017","runtime":"1014 min"}
    ]}"#;
    let series = &parse_rich(body, "series").unwrap()[0];
    assert_eq!(film_card(series).info.as_ref(), "2017");
}
