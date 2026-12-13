use crate::end_time::{real_seconds, time_of_day};

#[test]
fn twenty_four_hours() {
    assert_eq!(time_of_day(23, 41, false), "23:41");
    assert_eq!(time_of_day(0, 5, false), "0:05");
    assert_eq!(time_of_day(9, 0, false), "9:00");
}

#[test]
fn twelve_hours() {
    assert_eq!(time_of_day(23, 41, true), "11:41 PM");
    assert_eq!(time_of_day(0, 5, true), "12:05 AM");
    assert_eq!(time_of_day(12, 0, true), "12:00 PM");
    assert_eq!(time_of_day(9, 30, true), "9:30 AM");
}

#[test]
fn speed_shortens_the_wait() {
    assert_eq!(real_seconds(3600., 2.), 1800.);
    assert_eq!(real_seconds(3600., 1.), 3600.);
    assert_eq!(real_seconds(-5., 1.), 0.);
    // O viteză greșită nu împarte la zero.
    assert_eq!(real_seconds(60., 0.), 60.);
}
