//! Teste pentru sincronizarea sunetului: textul cu semn, valoarea pentru mpv,
//! pași care nu se strâng în erori de virgulă, limita și tastele Ctrl+G / Ctrl+H.

use gpui::Keystroke;

use crate::audio_delay::{BIG_STEP, STEP, mpv_seconds, shifted, signed_seconds};
use crate::player_audio_delay::audio_key;

fn key(text: &str) -> Option<i32> {
    audio_key(&Keystroke::parse(text).expect("tastă validă"))
}

#[test]
fn the_offset_is_written_with_its_sign() {
    assert_eq!(signed_seconds(0), "0.00 s");
    assert_eq!(signed_seconds(50), "+0.05 s");
    assert_eq!(signed_seconds(-1250), "−1.25 s");
    assert_eq!(signed_seconds(10_000), "+10.00 s");
}

#[test]
fn mpv_gets_plain_seconds() {
    assert_eq!(mpv_seconds(0), "0.000");
    assert_eq!(mpv_seconds(50), "0.050");
    assert_eq!(mpv_seconds(-1250), "-1.250");
    assert_eq!(mpv_seconds(-50), "-0.050");
}

#[test]
fn ten_small_steps_make_exactly_half_a_second() {
    let mut delay = 0;
    for _ in 0..10 {
        delay = shifted(delay, STEP);
    }
    assert_eq!(delay, BIG_STEP);
    assert_eq!(signed_seconds(delay), "+0.50 s");
}

#[test]
fn the_offset_stops_at_ten_seconds() {
    let mut delay = 0;
    for _ in 0..100 {
        delay = shifted(delay, -BIG_STEP);
    }
    assert_eq!(delay, -10_000);
}

#[test]
fn ctrl_g_brings_the_sound_earlier_and_ctrl_h_later() {
    assert_eq!(key("ctrl-g"), Some(-STEP));
    assert_eq!(key("ctrl-h"), Some(STEP));
    assert_eq!(key("ctrl-shift-g"), Some(-BIG_STEP));
    assert_eq!(key("ctrl-shift-h"), Some(BIG_STEP));
}

#[test]
fn g_and_h_without_ctrl_are_left_for_subtitles() {
    assert_eq!(key("g"), None);
    assert_eq!(key("shift-h"), None);
    assert_eq!(key("ctrl-cmd-h"), None);
    assert_eq!(key("ctrl-j"), None);
}
