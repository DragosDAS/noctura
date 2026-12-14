//! Răspunsurile add-on-urilor se pun în listă în ordinea add-on-urilor, oricare
//! ar veni primul.

use noctura_addons::Play;
use noctura_core::version::Version;

use crate::versions_ask::{Answer, merged};

fn answer(index: usize, labels: &[&str]) -> Answer {
    let mut versions = Vec::new();
    for label in labels {
        versions.push(Version {
            addon: format!("add-on {index}"),
            label: label.to_string(),
            play: Play::Url(format!("https://example.com/{label}")),
        });
    }
    Answer { index, versions }
}

fn labels(list: &[Version]) -> Vec<String> {
    let mut out = Vec::new();
    for version in list {
        out.push(version.label.clone());
    }
    out
}

#[test]
fn answers_keep_the_addon_order_not_the_arrival_order() {
    let late_first = [answer(1, &["b1", "b2"]), answer(0, &["a1"])];
    assert_eq!(labels(&merged(&late_first)), ["a1", "b1", "b2"]);
}

#[test]
fn an_addon_without_versions_adds_nothing() {
    let answers = [answer(2, &[]), answer(0, &["a1"])];
    assert_eq!(labels(&merged(&answers)), ["a1"]);
}
