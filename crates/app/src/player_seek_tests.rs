//! Bara de progres: unde cade mouse-ul pe ea și ce face un click sau un dublu-click
//! pe film, inclusiv pauza care așteaptă un eventual al doilea click.

use crate::player_progress::bar_fraction;
use std::time::Instant;

use crate::player_tap::{PendingTap, Tap, tap};

/// Într-o fereastră de 1000 px bara începe la 112 px (marginea, eticheta și spațiul
/// din stânga) și se termină la 888 px.
#[test]
fn mouse_on_the_bar_is_a_fraction_of_the_film() {
    assert_eq!(bar_fraction(112., 1000.), 0.);
    assert_eq!(bar_fraction(500., 1000.), 0.5);
    assert_eq!(bar_fraction(888., 1000.), 1.);
}

#[test]
fn mouse_past_the_ends_stays_on_the_bar() {
    assert_eq!(bar_fraction(20., 1000.), 0.);
    assert_eq!(bar_fraction(990., 1000.), 1.);
}

#[test]
fn a_window_too_narrow_for_the_bar_gives_the_start() {
    assert_eq!(bar_fraction(100., 150.), 0.);
}

#[test]
fn one_click_pauses_and_a_double_click_goes_full_screen() {
    assert_eq!(tap(1), Tap::Play);
    assert_eq!(tap(2), Tap::FullScreen);
    assert_eq!(tap(3), Tap::Nothing);
}

#[test]
fn a_quick_double_click_never_pauses() {
    let mut pending = PendingTap::default();
    let at = pending.hold();
    // Al doilea click vine înainte de `WAIT`: nimic de desfăcut, iar pauza nu mai vine.
    assert!(!pending.cancel());
    assert!(!pending.due(at));
}

#[test]
fn one_click_pauses_after_the_wait() {
    let mut pending = PendingTap::default();
    let at = pending.hold();
    assert!(pending.due(at));
    // Pauza a venit; un al doilea click mai lent o desface.
    assert!(pending.cancel());
}

#[test]
fn a_wait_from_an_older_click_does_nothing() {
    let mut pending = PendingTap::default();
    assert!(!pending.due(Instant::now()));
}
