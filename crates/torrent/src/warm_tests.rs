//! Bucata de reluare cerută din timp și paza ei contra unei a doua cereri.

use std::sync::Arc;

use crate::warm::resume_window;
use crate::warming::{Warming, claim};

const MIB: u64 = 1024 * 1024;

#[test]
fn the_window_is_centred_on_the_resume_point() {
    let len = 4000 * MIB;
    // 1/200 din film, adică 20 MiB, jumătate înainte și jumătate după loc.
    assert_eq!(resume_window(len, 0.5), (1990 * MIB, 20 * MIB));
}

#[test]
fn a_small_film_gets_at_least_eight_mib() {
    assert_eq!(resume_window(400 * MIB, 0.25), (96 * MIB, 8 * MIB));
}

#[test]
fn the_window_stays_inside_the_file() {
    assert_eq!(resume_window(6 * MIB, 0.5), (0, 6 * MIB));
    assert_eq!(resume_window(400 * MIB, 1.), (396 * MIB, 4 * MIB));
    assert_eq!(resume_window(400 * MIB, 1.5), (396 * MIB, 4 * MIB));
    assert_eq!(resume_window(400 * MIB, -0.5), (0, 8 * MIB));
}

#[test]
fn the_same_window_is_not_requested_twice_at_once() {
    let warming = Warming::default();
    let first = claim(&warming, "ab", 1, 100);
    assert!(first.is_some());
    assert!(claim(&warming, "ab", 1, 100).is_none());
    // Alt loc, alt fișier sau alt torrent: altă bucată.
    assert!(claim(&warming, "ab", 1, 200).is_some());
    assert!(claim(&warming, "ab", 2, 100).is_some());
    assert!(claim(&warming, "cd", 1, 100).is_some());
    // Gata citită, bucata se poate cere din nou (de exemplu la altă pornire).
    drop(first);
    assert!(claim(&warming, "ab", 1, 100).is_some());
    assert_eq!(Arc::strong_count(&warming), 1);
}
