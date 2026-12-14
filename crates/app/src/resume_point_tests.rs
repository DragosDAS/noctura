//! De unde se reia un film câștigat de altă sursă decât data trecută, și partea
//! din film pe care cursa o cere din timp.

use noctura_library::{Library, MediaFile, Progress, Resume};
use noctura_torrent::Opened;

use crate::catalog::Item;
use crate::history::{STREMIO, duration_of, remember, start_at};
use crate::history_shelf::resume_item;
use crate::resume_point::{resume_share, share_of};

fn at(position_s: f64, duration_s: f64, finished: bool) -> Progress {
    Progress {
        position_s,
        duration_s,
        finished,
    }
}

/// Un film (sau un episod) dintr-un add-on, ca în „Continuă vizionarea”.
fn addon_item(episode: Option<i64>) -> Item {
    let resume = Resume {
        name: "Film".to_string(),
        poster: String::new(),
        source: STREMIO.to_string(),
        source_id: "tt0000001".to_string(),
        file: MediaFile {
            infohash: "aa".to_string(),
            file_index: 0,
            file_name: "Film.mkv".to_string(),
            magnet: "magnet:?xt=urn:btih:aa".to_string(),
            season: episode.map(|_| 1),
            episode,
        },
        progress: at(0., 0., false),
    };
    resume_item(&resume).unwrap()
}

/// O sursă a filmului, deschisă: alt torrent, alt fișier în istoric.
fn source(library: &Library, item: &Item, info_hash: &str) -> i64 {
    let opened = Opened {
        url: String::new(),
        info_hash: info_hash.to_string(),
        file_index: 0,
        file_name: "Film.mkv".to_string(),
        len: 1,
        webseed: None,
    };
    remember(library, item, "magnet:?xt=urn:btih:x", &opened).unwrap()
}

#[test]
fn a_film_won_by_another_source_resumes_where_you_left_it() {
    let library = Library::open_in_memory().unwrap();
    let item = addon_item(None);
    let first = source(&library, &item, "aa");
    library.save_position(first, 1800., 7200.).unwrap();
    assert_eq!(resume_share(&library, &item), Some(0.25));
    let other = source(&library, &item, "bb");
    assert_eq!(start_at(&library, other, &item), 1800.);
    assert_eq!(duration_of(&library, other, &item), 7200.);
}

#[test]
fn a_source_keeps_its_own_position_first() {
    let library = Library::open_in_memory().unwrap();
    let item = addon_item(None);
    let first = source(&library, &item, "aa");
    library.save_position(first, 1800., 7200.).unwrap();
    let other = source(&library, &item, "bb");
    library.save_position(other, 3600., 7200.).unwrap();
    assert_eq!(start_at(&library, first, &item), 1800.);
}

#[test]
fn an_episode_does_not_take_another_episodes_position() {
    let library = Library::open_in_memory().unwrap();
    let item = addon_item(Some(1));
    let first = source(&library, &item, "aa");
    library.save_position(first, 1800., 3600.).unwrap();
    let other = source(&library, &item, "bb");
    assert_eq!(start_at(&library, other, &item), 0.);
    assert_eq!(resume_share(&library, &item), None);
}

#[test]
fn a_started_film_resumes_from_its_share() {
    assert_eq!(share_of(&at(1800., 7200., false)), Some(0.25));
}

#[test]
fn nothing_to_warm_for_a_finished_or_unknown_film() {
    assert_eq!(share_of(&at(7000., 7200., true)), None);
    assert_eq!(share_of(&at(0., 7200., false)), None);
    // Durata încă necunoscută (mpv n-o citise la salvare): n-avem cum ghici locul.
    assert_eq!(share_of(&at(300., 0., false)), None);
}

#[test]
fn a_position_past_the_end_stays_inside_the_file() {
    assert_eq!(share_of(&at(7300., 7200., false)), Some(1.));
}
