//! Cât ține minte `streams_cache.rs` o listă de variante și când o cere din nou.

use std::time::{Duration, Instant};

use noctura_addons::{Addon, Manifest, Play};

use crate::streams_cache::{KEEP, REFRESH, StreamCache, cache_key};
use crate::versions::Version;

fn list(label: &str) -> Vec<Version> {
    vec![Version {
        addon: "Test".to_string(),
        label: label.to_string(),
        play: Play::Url(format!("https://example.com/{label}")),
    }]
}

fn labels(found: Option<(Vec<Version>, Duration)>) -> Vec<String> {
    let mut labels = Vec::new();
    for version in found.map(|(list, _)| list).unwrap_or_default() {
        labels.push(version.label);
    }
    labels
}

#[test]
fn a_new_list_is_fresh_and_found() {
    let now = Instant::now();
    let mut cache = StreamCache::default();
    cache.put("tt1".to_string(), list("a"), now);
    assert!(cache.fresh("tt1", now + Duration::from_secs(60)));
    assert_eq!(labels(cache.get("tt1", now)), ["a"]);
    assert!(cache.get("tt2", now).is_none());
}

#[test]
fn past_refresh_it_is_still_shown_but_asked_again() {
    let now = Instant::now();
    let mut cache = StreamCache::default();
    cache.put("tt1".to_string(), list("a"), now);
    let later = now + REFRESH + Duration::from_secs(1);
    assert!(!cache.fresh("tt1", later));
    let (_, age) = cache.get("tt1", later).unwrap();
    assert!(age >= REFRESH);
}

#[test]
fn past_keep_it_is_gone() {
    let now = Instant::now();
    let mut cache = StreamCache::default();
    cache.put("tt1".to_string(), list("a"), now);
    assert!(cache.get("tt1", now + KEEP).is_none());
}

#[test]
fn an_empty_answer_does_not_replace_the_list() {
    let now = Instant::now();
    let mut cache = StreamCache::default();
    cache.put("tt1".to_string(), list("a"), now);
    cache.put("tt1".to_string(), Vec::new(), now);
    assert_eq!(labels(cache.get("tt1", now)), ["a"]);
}

#[test]
fn a_newer_answer_replaces_the_list() {
    let now = Instant::now();
    let mut cache = StreamCache::default();
    cache.put("tt1".to_string(), list("a"), now);
    cache.put("tt1".to_string(), list("b"), now + Duration::from_secs(1));
    assert_eq!(
        labels(cache.get("tt1", now + Duration::from_secs(1))),
        ["b"]
    );
}

#[test]
fn the_oldest_title_leaves_when_full() {
    let now = Instant::now();
    let mut cache = StreamCache::default();
    for n in 0..41 {
        cache.put(format!("tt{n}"), list("a"), now);
    }
    assert!(cache.get("tt0", now).is_none());
    assert!(cache.get("tt1", now).is_some());
    assert!(cache.get("tt40", now).is_some());
}

#[test]
fn the_key_changes_with_the_addons_asked() {
    let addon = Addon {
        link: "https://addon.example/manifest.json".to_string(),
        manifest: Manifest::default(),
    };
    assert_eq!(cache_key("tt1", &[]), "tt1");
    assert_ne!(cache_key("tt1", &[addon]), cache_key("tt1", &[]));
}
