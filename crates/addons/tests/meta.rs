//! Cataloagele și detaliile: câmpurile scrise în mai multe feluri se citesc la fel.

use noctura_addons::{parse_catalog, parse_meta};

#[test]
fn catalog_skips_broken_titles_and_reads_any_year() {
    let titles = parse_catalog(include_str!("fixtures/catalog.json")).unwrap();
    assert_eq!(titles.len(), 3);
    assert_eq!(titles[0].year(), Some(1922));
    // `releaseInfo` ca număr, nu ca text.
    assert_eq!(titles[1].year(), Some(1968));
    assert_eq!(titles[1].poster, None);
    assert_eq!(titles[2].year(), Some(2011));
}

#[test]
fn catalog_titles_have_genres_as_list_or_text() {
    let titles = parse_catalog(include_str!("fixtures/catalog.json")).unwrap();
    assert_eq!(titles[0].genre_list(), ["Fantasy", "Horror"]);
    assert_eq!(titles[1].genre_list(), ["Horror", "Thriller"]);
    assert!(titles[2].genre_list().is_empty());
}

#[test]
fn movie_details_have_cast_genres_and_runtime() {
    let meta = parse_meta(include_str!("fixtures/meta_movie.json")).unwrap();
    assert_eq!(meta.name, "Nosferatu");
    assert_eq!(meta.year(), Some(1922));
    assert_eq!(meta.minutes(), Some(94));
    assert_eq!(meta.genre_list(), ["Fantasy", "Horror"]);
    assert_eq!(meta.cast_list(), ["Max Schreck", "Alexander Granach"]);
    assert_eq!(meta.directors(), ["F.W. Murnau"]);
    assert!(meta.background.unwrap().contains("background"));
}

#[test]
fn series_details_list_the_episodes() {
    let meta = parse_meta(include_str!("fixtures/meta_series.json")).unwrap();
    assert_eq!(meta.genre_list(), ["Action", "Adventure", "Drama"]);
    assert_eq!(meta.videos.len(), 3);
    let second = &meta.videos[2];
    assert_eq!(second.label(), "The Kingsroad");
    assert_eq!(
        (second.season_no(), second.episode_no()),
        (Some(1), Some(2))
    );
    assert_eq!(meta.videos[1].label(), "Winter Is Coming");
    assert_eq!(meta.videos[1].id, "tt0944947:1:1");
}

#[test]
fn unknown_title_is_an_error() {
    assert!(parse_meta(r#"{"meta":null}"#).is_err());
    assert!(parse_meta("{}").is_err());
}

fn meta_with(fields: &str) -> noctura_addons::Meta {
    let body = format!(r#"{{"meta": {{"id": "tt1", "type": "movie", "name": "Film", {fields}}}}}"#);
    parse_meta(&body).unwrap()
}

#[test]
fn trailer_prefers_the_one_marked_trailer() {
    let meta = meta_with(
        r#""trailers": [{"source": "clipClip001", "type": "Clip"}, {"source": "trailer0001", "type": "Trailer"}],
           "trailerStreams": [{"title": "Film", "ytId": "stream00001"}]"#,
    );
    assert_eq!(meta.trailer().as_deref(), Some("trailer0001"));
}

#[test]
fn trailer_falls_back_to_trailer_streams_then_any() {
    let streams = meta_with(r#""trailerStreams": [{"title": "Film", "ytId": "stream00001"}]"#);
    assert_eq!(streams.trailer().as_deref(), Some("stream00001"));
    let clip = meta_with(r#""trailers": [{"source": "clipClip001", "type": "Clip"}]"#);
    assert_eq!(clip.trailer().as_deref(), Some("clipClip001"));
    assert_eq!(meta_with(r#""year": 1922"#).trailer(), None);
}

#[test]
fn odd_trailers_lose_only_the_trailer() {
    // O formă neașteptată sau un id care nu e de YouTube nu strică titlul.
    let meta = meta_with(r#""trailers": "nope", "trailerStreams": [{"ytId": "../../x?a=b"}]"#);
    assert_eq!(meta.name, "Film");
    assert_eq!(meta.trailer(), None);
}
