//! Oprirea la ora de somn: cât mai e până la oprire, cât de tare se aude în
//! ultimele secunde și cum se scrie timpul rămas.

use std::time::{Duration, Instant};

use crate::sleep_timer::{Sleep, SleepChoice, fade_level, left_text};

#[test]
fn off_has_no_time_left() {
    let sleep = Sleep::default();
    assert!(!sleep.on());
    assert_eq!(sleep.seconds_left(Instant::now(), 10., 100.), None);
}

#[test]
fn minutes_count_down_from_the_choice() {
    let start = Instant::now();
    let mut sleep = Sleep::default();
    sleep.choose(SleepChoice::Minutes(30), start);
    assert!(sleep.on());
    assert_eq!(sleep.seconds_left(start, 0., 0.), Some(1800.));
    let later = start + Duration::from_secs(600);
    assert_eq!(sleep.seconds_left(later, 0., 0.), Some(1200.));
    // După ora opririi rămâne la zero, nu trece pe minus.
    let past = start + Duration::from_secs(4000);
    assert_eq!(sleep.seconds_left(past, 0., 0.), Some(0.));
}

#[test]
fn choosing_again_starts_over() {
    let start = Instant::now();
    let mut sleep = Sleep::default();
    sleep.choose(SleepChoice::Minutes(15), start);
    let later = start + Duration::from_secs(600);
    sleep.choose(SleepChoice::Minutes(15), later);
    assert_eq!(sleep.seconds_left(later, 0., 0.), Some(900.));
}

#[test]
fn after_the_episode_follows_the_film() {
    let mut sleep = Sleep::default();
    sleep.choose(SleepChoice::AfterEpisode, Instant::now());
    assert_eq!(sleep.seconds_left(Instant::now(), 1500., 1560.), Some(60.));
    // Un salt înapoi îi dă iar timp.
    assert_eq!(sleep.seconds_left(Instant::now(), 600., 1560.), Some(960.));
    // Până se știe durata, nu se știe nici cât mai e.
    assert_eq!(sleep.seconds_left(Instant::now(), 0., 0.), None);
}

#[test]
fn off_cancels_the_minutes() {
    let start = Instant::now();
    let mut sleep = Sleep::default();
    sleep.choose(SleepChoice::Minutes(60), start);
    sleep.choose(SleepChoice::Off, start);
    assert!(!sleep.on());
    assert_eq!(sleep.seconds_left(start, 0., 0.), None);
}

#[test]
fn sound_fades_only_in_the_last_seconds() {
    assert_eq!(fade_level(600.), 1.);
    assert_eq!(fade_level(10.), 1.);
    assert_eq!(fade_level(5.), 0.5);
    assert_eq!(fade_level(0.), 0.);
}

#[test]
fn time_left_is_rounded_up() {
    assert_eq!(left_text(1800.), "30 min");
    assert_eq!(left_text(1770.), "30 min");
    assert_eq!(left_text(61.), "2 min");
    assert_eq!(left_text(60.), "1 min");
    assert_eq!(left_text(42.3), "43 s");
}
