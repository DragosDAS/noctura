//! Redarea automată: când se sare singur peste intro și când pornește singur
//! episodul următor.

use std::time::Duration;

use crate::chapters::Skippable;
use crate::next_up::{COUNTDOWN, starts_now};
use crate::player_auto_skip::{AutoSkip, should_skip};

/// Intro-ul se termină la secunda 90.
const INTRO: Option<(Skippable, f64)> = Some((Skippable::Intro, 90.));

fn seen(done: bool, furthest: f64) -> AutoSkip {
    AutoSkip {
        done,
        furthest,
        hud_at: None,
    }
}

#[test]
fn skips_an_intro_reached_by_playing() {
    assert!(should_skip(true, true, &seen(false, 40.), INTRO));
}

#[test]
fn never_skips_with_the_choice_off_or_on_pause() {
    assert!(!should_skip(false, true, &seen(false, 40.), INTRO));
    assert!(!should_skip(true, false, &seen(false, 40.), INTRO));
}

#[test]
fn only_once_per_episode() {
    assert!(!should_skip(true, true, &seen(true, 40.), INTRO));
}

#[test]
fn not_when_you_went_back_into_it() {
    // Ai fost deja la minutul 10, apoi ai dat înapoi în intro: vrei să-l vezi.
    assert!(!should_skip(true, true, &seen(false, 600.), INTRO));
}

#[test]
fn never_skips_a_recap_or_nothing() {
    let recap = Some((Skippable::Recap, 90.));
    assert!(!should_skip(true, true, &seen(false, 0.), recap));
    assert!(!should_skip(true, true, &seen(false, 0.), None));
}

#[test]
fn next_episode_starts_after_the_countdown_only_when_automatic() {
    assert!(starts_now(true, COUNTDOWN));
    assert!(!starts_now(true, COUNTDOWN - Duration::from_secs(1)));
    assert!(!starts_now(false, COUNTDOWN * 6));
}
