//! Teste pentru „Sunete puternice mai încet”: filtrul se pune și se scoate după
//! aceeași etichetă, iar limitatorul nu ridică la loc tot sunetul.

use crate::night_sound::{FILTER, night_command};

#[test]
fn the_filter_is_added_and_removed_by_its_label() {
    assert_eq!(night_command(true), ["af", "add", FILTER]);
    assert_eq!(night_command(false), ["af", "remove", "@night"]);
    assert!(FILTER.starts_with("@night:lavfi=["));
    assert!(FILTER.ends_with(']'));
}

/// Din oficiu `alimiter` aduce sunetul înapoi la 0 dB, adică ar strica tot rostul.
#[test]
fn the_limiter_does_not_raise_everything_back() {
    assert!(FILTER.contains("alimiter="));
    assert!(FILTER.contains(":level=false"));
}
