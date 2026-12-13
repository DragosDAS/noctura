//! Teste pentru sincronizarea subtitrării: textul cu semn, valoarea pentru mpv,
//! pași care nu se strâng în erori de virgulă și decalajul ținut pe fiecare pistă.

use crate::subs_delay::{BIG_STEP, STEP, mpv_seconds, signed_seconds};
use crate::subs_state::{Subs, Track};

fn track(sid: i64) -> Track {
    Track {
        label: format!("Pista {sid}"),
        key: String::new(),
        sid,
        delay: 0,
    }
}

fn two_tracks(shown: Option<usize>) -> Subs {
    Subs {
        tracks: vec![track(1), track(2)],
        shown,
        ..Subs::default()
    }
}

#[test]
fn the_offset_is_written_with_its_sign() {
    assert_eq!(signed_seconds(0), "0.0 s");
    assert_eq!(signed_seconds(3), "+0.3 s");
    assert_eq!(signed_seconds(-12), "−1.2 s");
    assert_eq!(signed_seconds(100), "+10.0 s");
}

#[test]
fn mpv_gets_plain_seconds() {
    assert_eq!(mpv_seconds(0), "0.0");
    assert_eq!(mpv_seconds(5), "0.5");
    assert_eq!(mpv_seconds(-12), "-1.2");
    assert_eq!(mpv_seconds(-3), "-0.3");
}

#[test]
fn ten_small_steps_make_exactly_one_second() {
    let mut subs = two_tracks(Some(0));
    for _ in 0..10 {
        subs.shift(STEP);
    }
    assert_eq!(subs.delay(), BIG_STEP);
    assert_eq!(signed_seconds(subs.delay()), "+1.0 s");
    assert_eq!(mpv_seconds(subs.delay()), "1.0");
}

#[test]
fn each_track_keeps_its_own_offset() {
    let mut subs = two_tracks(Some(0));
    subs.shift(-4);
    subs.choose(Some(1));
    assert_eq!(subs.delay(), 0);
    subs.choose(None);
    assert_eq!(subs.delay(), 0);
    subs.choose(Some(0));
    assert_eq!(subs.delay(), -4);
}

#[test]
fn nothing_moves_while_subtitles_are_off() {
    let mut subs = two_tracks(None);
    assert_eq!(subs.shift(STEP), None);
    assert_eq!(subs.tracks[0].delay, 0);
    assert_eq!(subs.tracks[1].delay, 0);
}

#[test]
fn the_offset_stops_at_a_minute() {
    let mut subs = two_tracks(Some(1));
    for _ in 0..100 {
        subs.shift(BIG_STEP);
    }
    assert_eq!(subs.delay(), 600);
}
