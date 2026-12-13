//! Teste pentru limba subtitrării ținută minte: omul alege româna într-un film, iar
//! următorul pornește singur cu româna, chiar dacă aplicația e în engleză și chiar
//! dacă româna nu e prima pistă.

use noctura_addons::parse_subtitles;

use crate::lang::Lang;
use crate::prefs_saved::Saved;
use crate::subs_lang::lang_key;
use crate::subs_pick::{pick, wanted_key};
use crate::subs_state::{Subs, Track};

fn track(label: &str, key: &str, sid: i64) -> Track {
    Track {
        label: label.to_string(),
        key: key.to_string(),
        sid,
        delay: 0,
    }
}

/// Engleza prima, româna a doua: ca la un film pornit cu aplicația în engleză.
fn english_then_romanian() -> Subs {
    Subs {
        tracks: vec![track("Engleză", "en", 1), track("Română", "ro", 2)],
        ..Subs::default()
    }
}

#[test]
fn without_a_choice_the_app_language_is_wanted() {
    assert_eq!(wanted_key("", Lang::Ro), "ro");
    assert_eq!(wanted_key("", Lang::En), "en");
    // Un cod vechi pe trei litere ajunge la aceeași limbă.
    assert_eq!(wanted_key("rum", Lang::En), "ro");
}

#[test]
fn the_remembered_language_comes_first() {
    let answer = r#"{"subtitles":[
        {"id":"1","url":"https://example.org/en.srt","lang":"eng"},
        {"id":"2","url":"https://example.org/ro.srt","lang":"rum"}
    ]}"#;
    let chosen = pick(
        parse_subtitles(answer).unwrap(),
        &wanted_key("ro", Lang::En),
    );
    assert_eq!(lang_key(&chosen[0].lang), "ro");
}

#[test]
fn the_wanted_track_shows_even_when_it_is_not_first() {
    let mut subs = english_then_romanian();
    subs.wanted = "ro".to_string();
    assert_eq!(subs.first_shown(), Some(1));
    assert_eq!(subs.sid(), None);
    subs.shown = subs.first_shown();
    assert_eq!(subs.sid(), Some(2));
}

#[test]
fn no_track_in_the_wanted_language_shows_nothing() {
    let mut subs = english_then_romanian();
    subs.wanted = "fr".to_string();
    assert_eq!(subs.first_shown(), None);
}

#[test]
fn choosing_a_track_remembers_its_language() {
    let mut subs = english_then_romanian();
    subs.choose(Some(1));
    assert_eq!(subs.sid(), Some(2));
    assert_eq!(subs.chosen.as_deref(), Some("ro"));
    // „Oprite” ascunde subtitrarea, dar nu uită limba.
    subs.choose(None);
    assert_eq!(subs.sid(), None);
    assert_eq!(subs.chosen.as_deref(), Some("ro"));
}

#[test]
fn old_prefs_file_has_no_remembered_language() {
    let saved: Saved = serde_json::from_str(r#"{"net":"direct"}"#).unwrap();
    assert_eq!(saved.subs_lang, "");
}
