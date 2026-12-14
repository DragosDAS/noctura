//! Rândurile de jurnal ale pornirii: cu secunde doar cât numără ceasul.

use crate::start_log::line;

#[test]
fn a_line_during_a_start_has_the_seconds() {
    assert_eq!(line(Some(2.414), "mpv redă"), "noctura: [+2.41 s] mpv redă");
}

#[test]
fn a_line_outside_a_start_stays_as_before() {
    assert_eq!(line(None, "mpv redă"), "noctura: mpv redă");
}
