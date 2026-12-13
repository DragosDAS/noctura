//! Testele pentru schimbările de mână din istoric (`marks.rs`): scos din
//! „Continuă vizionarea”, marcat ca văzut sau nevăzut, cu episoadele văzute
//! păstrate și cu ora schimbării nouă, ca să plece la celelalte dispozitive.

use crate::tests::{file, title};
use crate::{Library, MediaFile};

fn episode(index: i64, number: i64) -> MediaFile {
    MediaFile {
        season: Some(1),
        episode: Some(number),
        ..file("pack", index)
    }
}

#[test]
fn clearing_the_resume_point_drops_the_title_from_continue() {
    let library = Library::open_in_memory().unwrap();
    let id = library.watch(&title("Film"), &file("aa", 0)).unwrap();
    library.save_position(id, 300., 1000.).unwrap();
    let before = library.synced_file(id).unwrap().unwrap().changed_ms;
    assert_eq!(library.clear_resume("demo", "Film").unwrap(), vec![id]);
    assert!(library.continue_watching(10).unwrap().is_empty());
    assert!(library.title_progress("demo", "Film").unwrap().is_none());
    // Ora schimbării e nouă, ca poziția veche de pe alt dispozitiv să nu câștige.
    let after = library.synced_file(id).unwrap().unwrap();
    assert_eq!(after.position_s, 0.);
    assert!(after.changed_ms >= before);
}

#[test]
fn clearing_a_series_keeps_the_episodes_already_watched() {
    let library = Library::open_in_memory().unwrap();
    let show = title("Show");
    let first = library.watch(&show, &episode(0, 1)).unwrap();
    let second = library.watch(&show, &episode(1, 2)).unwrap();
    library.save_position(first, 950., 1000.).unwrap();
    library.save_position(second, 200., 1000.).unwrap();
    assert_eq!(library.clear_resume("demo", "Show").unwrap(), vec![second]);
    assert!(library.continue_watching(10).unwrap().is_empty());
    let seen = library.episodes_seen("demo", "Show").unwrap();
    assert_eq!(seen.len(), 1);
    assert_eq!((seen[0].episode, seen[0].progress.finished), (1, true));
}

#[test]
fn playing_again_after_clearing_brings_the_title_back() {
    let library = Library::open_in_memory().unwrap();
    let id = library.watch(&title("Film"), &file("aa", 0)).unwrap();
    library.save_position(id, 300., 1000.).unwrap();
    library.clear_resume("demo", "Film").unwrap();
    library.save_position(id, 40., 1000.).unwrap();
    assert_eq!(library.continue_watching(10).unwrap().len(), 1);
}

#[test]
fn marking_as_watched_and_back() {
    let library = Library::open_in_memory().unwrap();
    let id = library.watch(&title("Film"), &file("aa", 0)).unwrap();
    library.save_position(id, 300., 1000.).unwrap();
    assert_eq!(library.mark_seen("demo", "Film", true).unwrap(), vec![id]);
    assert!(library.continue_watching(10).unwrap().is_empty());
    let seen = library.title_progress("demo", "Film").unwrap().unwrap();
    assert!(seen.finished);
    library.mark_seen("demo", "Film", false).unwrap();
    // Nevăzut: nici în „Continuă”, nici început.
    assert!(library.continue_watching(10).unwrap().is_empty());
    assert!(library.title_progress("demo", "Film").unwrap().is_none());
}

#[test]
fn an_episode_marked_unwatched_is_no_longer_listed() {
    let library = Library::open_in_memory().unwrap();
    let show = title("Show");
    let first = library.watch(&show, &episode(0, 1)).unwrap();
    library.save_position(first, 950., 1000.).unwrap();
    library.mark_seen("demo", "Show", false).unwrap();
    assert!(library.episodes_seen("demo", "Show").unwrap().is_empty());
}

#[test]
fn a_title_never_played_has_nothing_to_change() {
    let library = Library::open_in_memory().unwrap();
    assert!(library.clear_resume("demo", "Film").unwrap().is_empty());
    assert!(library.mark_seen("demo", "Film", true).unwrap().is_empty());
}
