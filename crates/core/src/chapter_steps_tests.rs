//! Teste pentru `chapter_steps.rs`: capitolul următor, cel dinainte și semnele de pe bară.

use crate::chapter_steps::{chapter_marks, next_chapter, previous_chapter};
use crate::chapters::Chapter;

/// Trei capitole: 0–60 s, 60–600 s și de la 600 s până la final.
fn three() -> Vec<Chapter> {
    let mut chapters = Vec::new();
    for time in [0., 60., 600.] {
        chapters.push(Chapter {
            title: String::new(),
            time,
        });
    }
    chapters
}

#[test]
fn next_goes_to_the_following_start() {
    assert_eq!(next_chapter(&three(), 10.), Some(1));
    assert_eq!(next_chapter(&three(), 300.), Some(2));
}

#[test]
fn next_skips_the_chapter_we_just_jumped_to() {
    // După un salt, mpv poate raporta 59,8 s în loc de 60 s.
    assert_eq!(next_chapter(&three(), 59.8), Some(2));
}

#[test]
fn there_is_no_next_in_the_last_chapter() {
    assert_eq!(next_chapter(&three(), 700.), None);
    assert_eq!(next_chapter(&[], 10.), None);
}

#[test]
fn previous_restarts_the_chapter_once_it_has_played_a_while() {
    assert_eq!(previous_chapter(&three(), 300.), Some(1));
}

#[test]
fn previous_goes_back_one_chapter_right_after_a_start() {
    assert_eq!(previous_chapter(&three(), 61.), Some(0));
    assert_eq!(previous_chapter(&three(), 59.8), Some(0));
}

#[test]
fn previous_stays_at_the_first_chapter() {
    assert_eq!(previous_chapter(&three(), 1.), Some(0));
}

#[test]
fn before_the_first_chapter_there_is_no_previous() {
    let late = vec![Chapter {
        title: String::new(),
        time: 30.,
    }];
    assert_eq!(previous_chapter(&late, 10.), None);
    assert_eq!(previous_chapter(&[], 10.), None);
}

#[test]
fn marks_skip_the_start_of_the_film() {
    assert_eq!(chapter_marks(&three(), 1200.), vec![0.05, 0.5]);
}

#[test]
fn no_marks_for_a_single_chapter_or_an_unknown_length() {
    assert!(chapter_marks(&three()[..1], 1200.).is_empty());
    assert!(chapter_marks(&three(), 0.).is_empty());
}

#[test]
fn chapters_past_the_end_get_no_mark() {
    assert_eq!(chapter_marks(&three(), 300.), vec![0.2]);
}
