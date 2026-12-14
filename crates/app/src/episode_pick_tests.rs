//! Ce variantă pornește singură la un episod de la add-on: alegerea omului (și la
//! alt episod din același pachet de sezon), apoi torrentul episodului de dinainte.

use noctura_addons::Play;

use crate::episode_pick::{favourite, hash_of_key, prefetch_order};
use crate::pick_group::Candidate;
use crate::versions::Version;

const PACK: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const SINGLE: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const OTHER: &str = "cccccccccccccccccccccccccccccccccccccccc";

fn torrent(label: &str, hash: &str, file: Option<usize>) -> Version {
    Version {
        addon: "Add-on".to_string(),
        label: label.to_string(),
        play: Play::Torrent {
            magnet: format!("magnet:?xt=urn:btih:{hash}&dn=x"),
            file_idx: file,
            filename: None,
        },
    }
}

fn ranked(versions: &[Version]) -> Vec<Candidate> {
    let mut list = Vec::new();
    for version in versions {
        list.push(Candidate {
            version: version.clone(),
            addons: vec![version.addon.clone()],
            labels: vec![version.label.clone()],
            score: 0,
        });
    }
    list
}

fn label(version: Option<Version>) -> Option<String> {
    version.map(|version| version.label)
}

fn episode_two() -> Vec<Version> {
    vec![
        torrent("single", SINGLE, None),
        torrent("pack", PACK, Some(5)),
        torrent("other", OTHER, None),
    ]
}

#[test]
fn the_chosen_version_plays_alone() {
    let list = episode_two();
    let chosen = format!("{SINGLE}");
    let picked = favourite(&list, &ranked(&list), Some(&chosen), None);
    assert_eq!(label(picked).as_deref(), Some("single"));
}

#[test]
fn a_chosen_season_pack_carries_to_the_next_episode() {
    // Ales la episodul 1 (fișierul 4); la episodul 2 pachetul are fișierul 5.
    let list = episode_two();
    let chosen = format!("{PACK}:4");
    let picked = favourite(&list, &ranked(&list), Some(&chosen), None);
    assert_eq!(label(picked).as_deref(), Some("pack"));
}

#[test]
fn the_running_season_pack_is_kept() {
    let list = episode_two();
    let picked = favourite(&list, &ranked(&list), None, Some(PACK));
    assert_eq!(label(picked).as_deref(), Some("pack"));
}

#[test]
fn the_running_torrent_only_counts_among_good_candidates() {
    // `rank` a lăsat pachetul pe dinafară (de exemplu nu încape pe disc).
    let list = episode_two();
    let good = ranked(&list[..1]);
    assert_eq!(label(favourite(&list, &good, None, Some(PACK))), None);
}

#[test]
fn without_choice_or_running_torrent_the_race_decides() {
    let list = episode_two();
    assert_eq!(label(favourite(&list, &ranked(&list), None, None)), None);
    let gone = format!("{}:1", "d".repeat(40));
    assert_eq!(
        label(favourite(&list, &ranked(&list), Some(&gone), None)),
        None
    );
}

#[test]
fn keys_that_are_links_have_no_hash() {
    assert_eq!(hash_of_key(&format!("{PACK}:3")), Some(PACK));
    assert_eq!(hash_of_key(PACK), Some(PACK));
    assert_eq!(hash_of_key("https://example.org/film.mp4"), None);
    assert_eq!(hash_of_key("magnet:?xt=urn:btih:abc"), None);
}

#[test]
fn the_prefetch_tries_the_favourite_first_then_the_ranking() {
    let list = episode_two();
    let pack = list[1].clone();
    let order = prefetch_order(Some(pack), &ranked(&list), 3);
    let labels: Vec<String> = order.into_iter().map(|version| version.label).collect();
    assert_eq!(labels, ["pack", "single", "other"]);
}

#[test]
fn the_prefetch_skips_links_and_stops_at_the_limit() {
    let mut list = vec![Version {
        addon: "Add-on".to_string(),
        label: "link".to_string(),
        play: Play::Url("https://example.org/episode.mp4".to_string()),
    }];
    list.extend(episode_two());
    let order = prefetch_order(None, &ranked(&list), 2);
    let labels: Vec<String> = order.into_iter().map(|version| version.label).collect();
    assert_eq!(labels, ["single", "pack"]);
}
