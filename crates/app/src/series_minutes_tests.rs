//! Teste pentru durata episoadelor din lista serialului (`series_minutes.rs`) și
//! pentru duratele de la TMDB puse peste episoade (`episode_minutes.rs`), plus
//! rândul cu anul și durata (`title_meta.rs`).

use crate::episode_minutes::{apply, covers};
use crate::series_minutes::{episode_length, guessed_minutes};
use crate::title_meta::{Episode, Meta, meta_line};
use crate::tmdb_episodes::EpisodeMinutes;

fn episode(season: u32, number: u32, minutes: Option<u32>) -> Episode {
    Episode {
        id: format!("tt1:{season}:{number}"),
        season,
        number,
        title: String::new(),
        file: None,
        minutes,
        thumbnail: None,
    }
}

fn series(minutes: u32, episodes: Vec<Episode>) -> Meta {
    Meta {
        minutes: Some(minutes),
        episodes,
        ..Meta::default()
    }
}

fn known(season: u32, number: u32, minutes: u32) -> EpisodeMinutes {
    EpisodeMinutes {
        season,
        number,
        minutes,
    }
}

#[test]
fn a_short_series_runtime_is_one_episode() {
    let meta = series(49, vec![episode(1, 1, None), episode(1, 2, None)]);
    assert_eq!(guessed_minutes(&meta), Some(49));
}

#[test]
fn a_long_series_runtime_is_shared_by_the_episodes() {
    // Specialele nu se numără.
    let mut episodes = vec![episode(0, 1, None)];
    for number in 1..=18 {
        episodes.push(episode(1, number, None));
    }
    let meta = series(1014, episodes);
    assert_eq!(guessed_minutes(&meta), Some(56));
}

#[test]
fn an_exact_length_wins_over_the_guess() {
    let meta = series(49, vec![episode(1, 1, Some(58))]);
    assert_eq!(episode_length(Some(&meta), &meta.episodes[0]), "58 min");
    assert_eq!(
        episode_length(Some(&meta), &episode(1, 2, None)),
        "≈ 49 min"
    );
    assert_eq!(episode_length(None, &episode(1, 2, None)), "");
}

#[test]
fn tmdb_lengths_fill_only_episodes_without_one() {
    let mut episodes = vec![
        episode(1, 1, Some(40)),
        episode(1, 2, None),
        episode(2, 1, None),
    ];
    apply(&mut episodes, &[known(1, 1, 59), known(1, 2, 49)]);
    assert_eq!(episodes[0].minutes, Some(40));
    assert_eq!(episodes[1].minutes, Some(49));
    assert_eq!(episodes[2].minutes, None);
}

#[test]
fn a_new_episode_asks_tmdb_again() {
    let saved = [known(1, 1, 59)];
    assert!(covers(&saved, &[episode(0, 1, None), episode(1, 1, None)]));
    assert!(!covers(&saved, &[episode(1, 1, None), episode(1, 2, None)]));
}

#[test]
fn a_series_line_has_no_summed_runtime_and_a_film_shows_hours() {
    let mut long_series = series(1014, vec![episode(1, 1, None)]);
    long_series.year = Some(2017);
    long_series.stremio_kind = Some("series".to_string());
    assert_eq!(meta_line(&long_series), "2017");
    let film = Meta {
        year: Some(1995),
        minutes: Some(170),
        ..Meta::default()
    };
    assert_eq!(meta_line(&film), "1995 · 2 h 50 min");
}
