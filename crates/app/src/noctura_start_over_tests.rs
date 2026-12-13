//! „De la început”: când apare butonul și pentru ce pornire ține cererea.

use crate::catalog::{Art, Item, Origin};
use crate::episode_ref::EpisodeRef;
use crate::noctura_start_over::{StartOver, applies, worth_starting_over};

fn item(id: &str, episode: Option<EpisodeRef>) -> Item {
    Item {
        id: id.to_string().into(),
        name: "Film".into(),
        art: Art::Poster("".into()),
        file: None,
        origin: Origin::Addon {
            kind: "movie".into(),
        },
        stream: None,
        episode,
    }
}

fn episode(season: u32, number: u32) -> EpisodeRef {
    EpisodeRef {
        season: Some(season),
        number,
        stremio_id: format!("tt1:{season}:{number}"),
    }
}

fn asked(id: &str, episode: Option<EpisodeRef>) -> Option<StartOver> {
    Some(StartOver {
        id: id.to_string().into(),
        episode,
    })
}

#[test]
fn the_button_shows_only_when_resuming_would_skip_ahead() {
    assert!(worth_starting_over(42. * 60., false));
    // Văzut până la capăt: „Redă” pornește oricum de la 0.
    assert!(!worth_starting_over(42. * 60., true));
    // Abia deschis: n-ar avea de unde sări.
    assert!(!worth_starting_over(0., false));
}

#[test]
fn the_request_holds_only_for_its_own_title() {
    assert!(applies(asked("tt1", None), &item("tt1", None)));
    assert!(!applies(asked("tt1", None), &item("tt2", None)));
    assert!(!applies(None, &item("tt1", None)));
}

#[test]
fn from_details_any_chapter_counts() {
    // Din detalii cererea n-are episod; capitolul ales acolo pornește tot de la 0.
    assert!(applies(
        asked("tt1", None),
        &item("tt1", Some(episode(1, 3)))
    ));
}

#[test]
fn an_episode_request_holds_only_for_that_episode() {
    let wanted = asked("tt1", Some(episode(2, 4)));
    assert!(applies(wanted.clone(), &item("tt1", Some(episode(2, 4)))));
    assert!(!applies(wanted.clone(), &item("tt1", Some(episode(2, 5)))));
    assert!(!applies(wanted, &item("tt1", None)));
}
