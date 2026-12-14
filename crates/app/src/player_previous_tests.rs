//! Tastele pentru episodul anterior și cel următor: doar cu Shift și fără alte
//! taste ținute apăsat.

use gpui::Keystroke;

use crate::player_previous::{EpisodeStep, episode_step};

fn step(source: &str) -> Option<EpisodeStep> {
    let keystroke = Keystroke::parse(source).expect("tastă validă");
    episode_step(&keystroke)
}

#[test]
fn shift_p_and_shift_n_change_the_episode() {
    assert_eq!(step("shift-p"), Some(EpisodeStep::Previous));
    assert_eq!(step("shift-n"), Some(EpisodeStep::Next));
}

#[test]
fn p_and_n_alone_do_nothing() {
    assert_eq!(step("p"), None);
    assert_eq!(step("n"), None);
}

#[test]
fn other_modifiers_stay_with_the_app() {
    assert_eq!(step("cmd-shift-n"), None);
    assert_eq!(step("ctrl-shift-p"), None);
    assert_eq!(step("alt-shift-p"), None);
}

#[test]
fn other_shifted_keys_are_not_episode_keys() {
    assert_eq!(step("shift-s"), None);
}
