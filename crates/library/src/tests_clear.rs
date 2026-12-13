//! „Șterge istoricul”: după golire nu mai e nimic de continuat, niciun episod văzut
//! și nicio bară de progres, dar pozițiile rămân în tabel, la 0, pentru sincronizare.

use crate::Library;
use crate::MediaFile;
use crate::tests::{file, title};

fn episode(index: i64, number: i64) -> MediaFile {
    MediaFile {
        season: Some(1),
        episode: Some(number),
        ..file("pack", index)
    }
}

#[test]
fn clearing_empties_continue_seen_and_progress() {
    let library = Library::open_in_memory().unwrap();
    let film = library.watch(&title("Film"), &file("one", 0)).unwrap();
    let show = title("Serial");
    let first = library.watch(&show, &episode(0, 1)).unwrap();
    let second = library.watch(&show, &episode(1, 2)).unwrap();
    library.save_position(film, 600., 5400.).unwrap();
    library.save_position(first, 1190., 1200.).unwrap();
    library.save_position(second, 300., 1200.).unwrap();

    let mut cleared = library.clear_history().unwrap();
    cleared.sort();
    assert_eq!(cleared, vec![film, first, second]);
    assert!(library.continue_watching(10).unwrap().is_empty());
    assert!(library.episodes_seen("demo", "Serial").unwrap().is_empty());
    assert!(library.title_progress("demo", "Film").unwrap().is_none());
}

#[test]
fn cleared_files_stay_for_sync_at_zero() {
    let library = Library::open_in_memory().unwrap();
    let film = library.watch(&title("Film"), &file("one", 0)).unwrap();
    library.save_position(film, 600., 5400.).unwrap();
    library.clear_history().unwrap();
    let synced = library.synced_file(film).unwrap().unwrap();
    assert_eq!(synced.position_s, 0.);
    assert!(!synced.finished);
}

#[test]
fn playing_again_after_clearing_counts_as_new() {
    let library = Library::open_in_memory().unwrap();
    let film = library.watch(&title("Film"), &file("one", 0)).unwrap();
    library.save_position(film, 600., 5400.).unwrap();
    library.clear_history().unwrap();
    library.save_position(film, 120., 5400.).unwrap();
    let list = library.continue_watching(10).unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].progress.position_s, 120.);
}

#[test]
fn nothing_to_clear_changes_nothing() {
    let library = Library::open_in_memory().unwrap();
    library.watch(&title("Film"), &file("one", 0)).unwrap();
    assert!(library.clear_history().unwrap().is_empty());
}
