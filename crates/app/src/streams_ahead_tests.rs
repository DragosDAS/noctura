//! Cererile făcute dinainte (`streams_ahead.rs`): doar după ce mouse-ul stă pe card,
//! una singură pe drum, iar la rând doar cea mai nouă.

use crate::streams_ahead::{Ahead, Wish};

fn wish(id: &str) -> Wish {
    Wish {
        key: id.to_string(),
        kind: "movie".to_string(),
        id: id.to_string(),
        askers: Vec::new(),
    }
}

#[test]
fn a_card_only_passed_over_asks_nothing() {
    let mut ahead = Ahead::default();
    let first = ahead.rest("tt1");
    let second = ahead.rest("tt2");
    ahead.leave("tt1");
    let third = ahead.rest("tt3");
    ahead.leave("tt2");
    ahead.leave("tt3");
    assert!(!ahead.rested("tt1", first));
    assert!(!ahead.rested("tt2", second));
    assert!(!ahead.rested("tt3", third));
}

#[test]
fn a_card_the_mouse_stays_on_asks() {
    let mut ahead = Ahead::default();
    let first = ahead.rest("tt1");
    ahead.leave("tt0");
    assert!(ahead.rested("tt1", first));
}

#[test]
fn coming_back_to_a_card_starts_the_wait_again() {
    let mut ahead = Ahead::default();
    let first = ahead.rest("tt1");
    ahead.leave("tt1");
    let again = ahead.rest("tt1");
    assert!(!ahead.rested("tt1", first));
    assert!(ahead.rested("tt1", again));
}

#[test]
fn only_one_request_is_on_its_way() {
    let mut ahead = Ahead::default();
    assert!(ahead.want(wish("tt1")).is_some());
    assert!(ahead.want(wish("tt2")).is_none());
    assert!(ahead.want(wish("tt3")).is_none());
    // La rând rămâne doar cea mai nouă dorință, iar ea e acum cea de pe drum.
    let next = ahead.done().unwrap();
    assert_eq!(next.id, "tt3");
    assert!(ahead.want(wish("tt3")).is_none());
    assert!(ahead.done().is_none());
    assert!(ahead.want(wish("tt3")).is_some());
}

#[test]
fn the_title_already_asked_is_not_asked_twice() {
    let mut ahead = Ahead::default();
    assert!(ahead.want(wish("tt1")).is_some());
    assert!(ahead.want(wish("tt1")).is_none());
    assert!(ahead.done().is_none());
}
