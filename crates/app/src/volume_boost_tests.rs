//! Teste pentru volumul peste 100%: glisorul, prinderea la 100%, limitele și
//! volumul ținut minte pentru filmul următor.

use crate::volume_boost::{MAX, limited, normal_mark, remembered, slider_level, slider_volume};

#[test]
fn the_slider_goes_from_silence_to_150_percent() {
    assert_eq!(slider_volume(0.), 0.);
    assert_eq!(slider_volume(1.), MAX);
    assert_eq!(slider_volume(-0.2), 0.);
    assert_eq!(slider_volume(1.3), MAX);
}

/// 100% rămâne la 100 px, cum era glisorul de dinainte.
#[test]
fn normal_volume_stays_two_thirds_along() {
    assert!((normal_mark() - 2. / 3.).abs() < 1e-6);
    assert_eq!(slider_level(MAX), 1.);
    assert_eq!(slider_level(0.), 0.);
}

#[test]
fn near_100_percent_the_slider_stops_exactly_there() {
    assert_eq!(slider_volume(0.65), 1.);
    assert_eq!(slider_volume(0.68), 1.);
    assert!(slider_volume(0.6) < 1.);
    assert!(slider_volume(0.72) > 1.);
}

#[test]
fn keys_stop_at_150_percent() {
    assert_eq!(limited(1.6), MAX);
    assert_eq!(limited(-0.1), 0.);
    assert_eq!(limited(1.2), 1.2);
}

#[test]
fn the_next_film_never_starts_boosted() {
    assert_eq!(remembered(1.4), 1.);
    assert_eq!(remembered(0.6), 0.6);
}
