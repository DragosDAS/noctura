//! Teste pentru `picture_adjust.rs`: pașii, limitele și cum se scrie valoarea.

use crate::picture_adjust::{LIMIT, Picture, STEP, step, value_text};

#[test]
fn a_step_moves_by_five() {
    assert_eq!(step(0, true), STEP);
    assert_eq!(step(0, false), -STEP);
    assert_eq!(step(15, false), 10);
}

#[test]
fn steps_stop_at_the_limit() {
    assert_eq!(step(LIMIT, true), LIMIT);
    assert_eq!(step(-LIMIT, false), -LIMIT);
    // O valoare care nu cade pe pas tot rămâne în limite.
    assert_eq!(step(48, true), LIMIT);
}

#[test]
fn values_read_with_a_sign() {
    assert_eq!(value_text(0), "0");
    assert_eq!(value_text(15), "+15");
    assert_eq!(value_text(-10), "−10");
}

#[test]
fn a_new_picture_is_plain() {
    assert!(Picture::default().is_plain());
    let lighter = Picture {
        light: 5,
        contrast: 0,
    };
    assert!(!lighter.is_plain());
}
