//! „Redă” cât variantele încă vin: așteaptă detaliile, apoi cel mult `GRACE` după
//! primul răspuns, iar varianta aleasă de om o așteaptă până la capăt.

use crate::versions_wait::must_wait;

#[test]
fn without_the_details_play_waits() {
    assert!(must_wait(false, false, true, false));
}

#[test]
fn with_every_answer_in_play_starts() {
    assert!(!must_wait(true, false, false, false));
    assert!(!must_wait(true, false, false, true));
}

#[test]
fn a_slow_addon_gets_only_the_grace() {
    assert!(must_wait(true, true, false, false));
    assert!(!must_wait(true, true, true, false));
}

#[test]
fn the_chosen_version_is_waited_for_until_the_end() {
    assert!(must_wait(true, true, true, true));
}
