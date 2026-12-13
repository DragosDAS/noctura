use crate::player_keys_more::digit_fraction;
use crate::player_keys_steps::{next_speed, next_track};
use crate::player_wheel::{STEP, wheel_steps};

#[test]
fn digits_jump_to_tenths() {
    assert_eq!(digit_fraction("0"), Some(0.));
    assert_eq!(digit_fraction("5"), Some(0.5));
    assert_eq!(digit_fraction("9"), Some(0.9));
    assert_eq!(digit_fraction("a"), None);
    assert_eq!(digit_fraction("10"), None);
    assert_eq!(digit_fraction(""), None);
}

#[test]
fn speed_moves_one_step_and_stops_at_the_ends() {
    assert_eq!(next_speed(1., true), 1.25);
    assert_eq!(next_speed(1., false), 0.75);
    assert_eq!(next_speed(2., true), 2.);
    assert_eq!(next_speed(0.5, false), 0.5);
    assert_eq!(next_speed(1.5, true), 2.);
}

#[test]
fn audio_goes_round() {
    assert_eq!(next_track(Some(0), 3), Some(1));
    assert_eq!(next_track(Some(2), 3), Some(0));
    assert_eq!(next_track(None, 2), Some(0));
    assert_eq!(next_track(Some(0), 1), Some(0));
    assert_eq!(next_track(None, 0), None);
}

#[test]
fn trackpad_moves_add_up() {
    // Multe mișcări mici fac o singură treaptă, abia când s-au adunat destule.
    let mut stored = 0.;
    let mut steps = 0;
    for _ in 0..10 {
        let (made, rest) = wheel_steps(stored, STEP / 4.);
        steps += made;
        stored = rest;
    }
    assert_eq!(steps, 2);
    assert!((stored - STEP / 2.).abs() < 0.01);
}

#[test]
fn wheel_turning_back_starts_over() {
    let (steps, rest) = wheel_steps(STEP * 0.8, -STEP * 0.5);
    assert_eq!(steps, 0);
    assert_eq!(rest, -STEP * 0.5);
    let (steps, _) = wheel_steps(0., -STEP * 2.);
    assert_eq!(steps, -2);
}
