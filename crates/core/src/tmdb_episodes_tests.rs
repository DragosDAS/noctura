use serde_json::json;

use crate::tmdb_episodes::{EpisodeMinutes, read_seasons};

fn minutes(season: u32, number: u32, minutes: u32) -> EpisodeMinutes {
    EpisodeMinutes {
        season,
        number,
        minutes,
    }
}

#[test]
fn reads_each_attached_season() {
    let body = json!({
        "id": 1396,
        "season/1": {"episodes": [
            {"episode_number": 1, "runtime": 59},
            {"episode_number": 2, "runtime": 49}
        ]},
        "season/2": {"episodes": [{"episode_number": 1, "runtime": 48}]}
    });
    let found = read_seasons(&body, &[1, 2]);
    assert_eq!(
        found,
        vec![minutes(1, 1, 59), minutes(1, 2, 49), minutes(2, 1, 48)]
    );
}

#[test]
fn unknown_runtimes_and_missing_seasons_are_skipped() {
    let body = json!({
        "season/1": {"episodes": [
            {"episode_number": 1, "runtime": null},
            {"episode_number": 2, "runtime": 0},
            {"episode_number": 3, "runtime": 61}
        ]}
    });
    assert_eq!(read_seasons(&body, &[1, 4]), vec![minutes(1, 3, 61)]);
}
