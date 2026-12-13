//! Rândurile meniului de la clic dreapta pe un card, după ce se știe despre titlu.

use crate::card_menu::{Choice, Facts, choices, is_film};
use crate::catalog::{Art, Item, Origin};
use crate::episode_ref::EpisodeRef;

fn item(kind: &str, episode: Option<EpisodeRef>) -> Item {
    Item {
        id: "tt1".into(),
        name: "Titlu".into(),
        art: Art::Poster("".into()),
        file: None,
        origin: Origin::Addon {
            kind: kind.to_string().into(),
        },
        stream: None,
        episode,
    }
}

fn facts(resumable: bool, film_seen: Option<bool>, in_list: bool) -> Facts {
    Facts {
        resumable,
        film_seen,
        in_list,
    }
}

#[test]
fn a_plain_card_offers_details_and_the_list() {
    let list = choices(&facts(false, None, false));
    assert_eq!(list, vec![Choice::Details, Choice::AddToList]);
    let list = choices(&facts(false, None, true));
    assert_eq!(list, vec![Choice::Details, Choice::RemoveFromList]);
}

#[test]
fn a_started_film_can_leave_continue_or_be_marked_watched() {
    let list = choices(&facts(true, Some(false), false));
    assert_eq!(
        list,
        vec![
            Choice::Details,
            Choice::LeaveContinue,
            Choice::MarkSeen,
            Choice::AddToList
        ]
    );
}

#[test]
fn a_watched_film_can_be_marked_unwatched() {
    let list = choices(&facts(false, Some(true), true));
    assert!(list.contains(&Choice::MarkUnseen));
    assert!(!list.contains(&Choice::MarkSeen));
    assert!(!list.contains(&Choice::LeaveContinue));
}

#[test]
fn episodes_and_series_are_not_films() {
    let episode = EpisodeRef {
        season: Some(1),
        number: 4,
        stremio_id: "tt1:1:4".into(),
    };
    assert!(is_film(&item("movie", None)));
    assert!(!is_film(&item("series", None)));
    assert!(!is_film(&item("series", Some(episode.clone()))));
    // Un capitol de pe archive.org din „Continuă” e tot al unui serial.
    let mut chapter = item("movie", Some(episode));
    chapter.origin = Origin::Archive;
    assert!(!is_film(&chapter));
}
