//! Bara de progres: unde cade mouse-ul pe ea și ce face un click sau un dublu-click
//! pe film.

use crate::player_progress::bar_fraction;
use crate::player_tap::{Tap, tap};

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
