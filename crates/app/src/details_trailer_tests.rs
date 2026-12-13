//! Butonul „Trailer” apare doar cu un id YouTube bun, cu adresa lui.

use crate::details_trailer::trailer_link;
use crate::title_meta::Meta;

fn with_trailer(id: Option<&str>) -> Meta {
    Meta {
        trailer: id.map(str::to_string),
        ..Meta::default()
    }
}

#[test]
fn a_trailer_opens_on_youtube() {
    let meta = with_trailer(Some("aB3_-xYz9Q0"));
    assert_eq!(
        trailer_link(Some(&meta)).as_deref(),
        Some("https://www.youtube.com/watch?v=aB3_-xYz9Q0")
    );
}

#[test]
fn no_trailer_no_button() {
    assert_eq!(trailer_link(None), None);
    assert_eq!(trailer_link(Some(&with_trailer(None))), None);
}

#[test]
fn an_odd_id_never_reaches_the_address() {
    // Ar putea veni de pe disc, scris de o versiune mai veche sau stricat.
    let meta = with_trailer(Some("x&list=evil"));
    assert_eq!(trailer_link(Some(&meta)), None);
}
