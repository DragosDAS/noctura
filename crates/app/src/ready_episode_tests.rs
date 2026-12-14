//! Când pornește episodul următor direct cu torrentul deschis dinainte.

use crate::ready_episode::warm_enough;

const MIB: u64 = 1024 * 1024;

#[test]
fn a_small_episode_needs_four_mib_and_the_tail() {
    let len = 500 * MIB;
    assert!(!warm_enough(len, 5. / 500.));
    assert!(warm_enough(len, 6. / 500.));
}

#[test]
fn a_big_episode_needs_a_thousandth() {
    // 10 GB: o miime e ~10 MiB, plus 2 MiB de coadă.
    let len = 10 * 1024 * MIB;
    assert!(!warm_enough(len, 0.001));
    assert!(warm_enough(len, 0.0012));
}

#[test]
fn nothing_downloaded_is_not_warm() {
    assert!(!warm_enough(800 * MIB, 0.));
}

#[test]
fn a_finished_file_is_warm() {
    assert!(warm_enough(3 * MIB, 1.));
    assert!(warm_enough(800 * MIB, 1.));
}
