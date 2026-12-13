//! Teste pentru „fără duplicate”: o limbă pe care filmul o are deja (în fișier sau
//! de la primul add-on) nu mai apare a doua oară, nici în meniu, nici printre
//! limbile de descărcat la cerere.

use noctura_addons::Subtitle;

use crate::subs_fetch::SubOffer;
use crate::subs_pick::pick;
use crate::subs_state::{Subs, Track};

fn subtitle(lang: &str, url: &str) -> Subtitle {
    Subtitle {
        id: None,
        url: url.to_string(),
        lang: lang.to_string(),
    }
}

#[test]
fn the_first_addon_keeps_its_romanian_and_the_second_only_fills_gaps() {
    // OpenSubtitles întâi, apoi subs.ro (ordinea din `noctura_subs_addons.rs`).
    let all = vec![
        subtitle("rum", "https://opensubtitles/ro"),
        subtitle("eng", "https://opensubtitles/en"),
        subtitle("ron", "https://subs.ro/ro.vtt"),
    ];
    let kept = pick(all, "ro");
    let urls: Vec<&str> = kept.iter().map(|s| s.url.as_str()).collect();
    assert_eq!(urls, ["https://opensubtitles/ro", "https://opensubtitles/en"]);
}

#[test]
fn a_language_already_in_the_film_is_not_offered_again() {
    let mut subs = Subs {
        tracks: vec![Track {
            label: "Română".to_string(),
            key: "ro".to_string(),
            sid: 1,
            delay: 0,
        }],
        more: vec![
            SubOffer {
                label: "Română".to_string(),
                subtitle: subtitle("ron", "https://subs.ro/ro.vtt"),
            },
            SubOffer {
                label: "Franceză".to_string(),
                subtitle: subtitle("fre", "https://opensubtitles/fr"),
            },
        ],
        ..Subs::default()
    };
    assert!(subs.has("ro"));
    subs.drop_known_offers();
    assert_eq!(subs.more.len(), 1);
    assert_eq!(subs.more[0].label, "Franceză");
}
