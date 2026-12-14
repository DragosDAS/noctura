//! Teste pentru serialul deschis (`series_show.rs`): sezoanele în ordine,
//! progresul găsit pentru capitole și episoade, episodul de la care continui,
//! cel care urmează și cel dinainte.

use noctura_library::{EpisodeSeen, Progress};

use crate::archive_picks::item;
use crate::episode_ref::EpisodeRef;
use crate::series_show::Show;
use crate::title_meta::{Episode, Meta};

fn episode(season: u32, number: u32, file: bool) -> Episode {
    Episode {
        id: format!("tt1:{season}:{number}"),
        season,
        number,
        title: String::new(),
        file: file.then(|| format!("E{number:02}.mp4")),
        minutes: None,
        thumbnail: None,
    }
}

fn seen(season: Option<i64>, number: i64, position_s: f64) -> EpisodeSeen {
    EpisodeSeen {
        season,
        episode: number,
        progress: Progress {
            position_s,
            duration_s: 100.,
            finished: position_s >= 90.,
        },
    }
}

fn show(episodes: Vec<Episode>, list: Vec<EpisodeSeen>) -> Show {
    let meta = Meta {
        episodes,
        ..Meta::default()
    };
    let mut show = Show::new(item("x", "X"), Some(meta));
    show.seen = list;
    show
}

#[test]
fn seasons_keep_the_order_of_episodes() {
    let s = show(
        vec![
            episode(1, 1, false),
            episode(2, 1, false),
            episode(0, 1, false),
        ],
        vec![],
    );
    assert_eq!(s.seasons(), [1, 2, 0]);
    assert!(!s.chapters());
}

#[test]
fn a_new_show_starts_at_the_first_episode() {
    let s = show(vec![episode(1, 1, true), episode(1, 2, true)], vec![]);
    assert_eq!(s.resume_index(), Some(0));
    assert!(s.chapters());
}

#[test]
fn continues_the_last_touched_episode() {
    let list = vec![seen(None, 2, 40.), seen(None, 1, 95.)];
    let s = show(vec![episode(1, 1, true), episode(1, 2, true)], list);
    assert_eq!(s.resume_index(), Some(1));
    assert!(s.progress_of(&s.episodes()[0]).unwrap().finished);
}

#[test]
fn after_a_finished_episode_comes_the_next_one() {
    let list = vec![seen(Some(1), 2, 95.)];
    let episodes = vec![
        episode(1, 1, false),
        episode(1, 2, false),
        episode(2, 1, false),
    ];
    let s = show(episodes, list);
    assert_eq!(s.resume_index(), Some(2));
    // Același număr din alt sezon nu e același episod.
    assert!(s.progress_of(&s.episodes()[2]).is_none());
}

#[test]
fn the_next_episode_crosses_seasons_but_not_into_specials() {
    let episodes = vec![
        episode(1, 1, false),
        episode(1, 2, false),
        episode(2, 1, false),
        episode(0, 1, false),
    ];
    let s = show(episodes, vec![]);
    let at = |season: Option<u32>, number: u32| EpisodeRef {
        season,
        number,
        stremio_id: String::new(),
    };
    assert_eq!(s.next_index(&at(Some(1), 2)), Some(2));
    assert_eq!(s.next_index(&at(Some(2), 1)), None);
    // Un capitol (fără sezon) nu e un episod din Cinemeta cu același număr.
    assert_eq!(s.next_index(&at(None, 1)), None);
    let chapters = show(vec![episode(1, 1, true), episode(1, 2, true)], vec![]);
    assert_eq!(chapters.next_index(&at(None, 1)), Some(1));
    assert_eq!(chapters.next_index(&at(None, 2)), None);
}

#[test]
fn the_previous_episode_crosses_seasons_but_not_out_of_specials() {
    let episodes = vec![
        episode(1, 1, false),
        episode(1, 2, false),
        episode(2, 1, false),
        episode(0, 1, false),
        episode(0, 2, false),
    ];
    let s = show(episodes, vec![]);
    let at = |season: Option<u32>, number: u32| EpisodeRef {
        season,
        number,
        stremio_id: String::new(),
    };
    assert_eq!(s.previous_index(&at(Some(1), 1)), None);
    assert_eq!(s.previous_index(&at(Some(1), 2)), Some(0));
    assert_eq!(s.previous_index(&at(Some(2), 1)), Some(1));
    // Prima specială nu duce înapoi în ultimul sezon, dar a doua duce la prima.
    assert_eq!(s.previous_index(&at(Some(0), 1)), None);
    assert_eq!(s.previous_index(&at(Some(0), 2)), Some(3));
    // Un episod pe care nu-l găsim nu are nici unul dinainte.
    assert_eq!(s.previous_index(&at(Some(3), 1)), None);
    let chapters = show(vec![episode(1, 1, true), episode(1, 2, true)], vec![]);
    assert_eq!(chapters.previous_index(&at(None, 2)), Some(0));
    assert_eq!(chapters.previous_index(&at(None, 1)), None);
}

#[test]
fn the_last_episode_is_before_the_specials() {
    let episodes = vec![
        episode(1, 1, false),
        episode(2, 1, false),
        episode(0, 1, false),
    ];
    let s = show(episodes, vec![]);
    let at = |season: Option<u32>, number: u32| EpisodeRef {
        season,
        number,
        stremio_id: String::new(),
    };
    assert!(!s.is_last(&at(Some(1), 1)));
    assert!(s.is_last(&at(Some(2), 1)));
    assert!(!s.is_last(&at(Some(0), 1)));
    // Un episod pe care nu-l găsim (lista nu s-a încărcat) nu e ultimul.
    assert!(!show(vec![], vec![]).is_last(&at(Some(1), 1)));
}
