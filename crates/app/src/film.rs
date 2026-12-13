//! Cardul unui `Film` pe ecranele Filme și Seriale. Filmul însuși (genuri,
//! actori, regizori, an, notă, studiouri) stă în `noctura_core::film`, comun
//! cu telefonul; aici e doar felul în care îl arată desktopul.

use gpui::SharedString;

use crate::catalog::{Art, Card, Item, Origin};
use crate::duration_text::year_and_length;
use crate::found_cards::card_of;

pub use noctura_core::film::Film;

/// Cardul titlului, ca pe ecranele Filme și Seriale.
pub fn film_card(film: &Film) -> Card {
    if film.kind == "archive" {
        return card_of(&film.id, &film.title, film.year);
    }
    let poster = film.poster.clone().unwrap_or_default();
    let item = Item {
        id: film.id.clone().into(),
        name: film.title.clone().into(),
        art: Art::Poster(poster.into()),
        file: None,
        origin: Origin::Addon {
            kind: film.kind.clone().into(),
        },
        stream: None,
        episode: None,
    };
    // La seriale, durata de la Cinemeta poate fi a tuturor episoadelor; rămâne anul.
    let minutes = match film.kind.as_str() {
        "movie" => film.minutes,
        _ => None,
    };
    let info = SharedString::from(year_and_length(film.year, minutes));
    Card {
        item,
        info,
        watched: None,
        out_of_cache: false,
        rating: film.rating,
    }
}
