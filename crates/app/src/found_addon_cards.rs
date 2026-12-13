//! Titlurile găsite în add-on-uri, ca carduri. Imaginea e posterul add-on-ului,
//! detaliile vin de la add-on sau de la Cinemeta, iar „Redă” alege o variantă din
//! add-on-urile de stream-uri (vezi `noctura_streams.rs`).

use gpui::SharedString;
use noctura_addons::Preview;

use crate::catalog::{Art, Card, Item, Origin};
use crate::duration_text::year_and_length;

/// Mai puține decât de la archive.org: sunt potriviri după nume, nu o listă lungă.
const MOST: usize = 24;

pub fn addon_cards(previews: &[Preview]) -> Vec<Card> {
    let mut cards: Vec<Card> = Vec::new();
    for preview in previews {
        // Cinemeta și add-on-ul de stream-uri dau adesea același film.
        let seen = cards.iter().any(|card| card.item.id.as_ref() == preview.id);
        if seen || preview.id.is_empty() || cards.len() >= MOST {
            continue;
        }
        cards.push(Card {
            item: addon_item(preview),
            info: info_of(preview),
            watched: None,
            out_of_cache: false,
            rating: None,
        });
    }
    cards
}

fn addon_item(preview: &Preview) -> Item {
    let poster = preview.poster.clone().unwrap_or_default();
    Item {
        id: preview.id.clone().into(),
        name: preview.name.clone().into(),
        art: Art::Poster(poster.into()),
        file: None,
        origin: Origin::Addon {
            kind: preview.kind.clone().into(),
        },
        stream: None,
        episode: None,
    }
}

/// Anul și, la filme, durata; la seriale durata poate fi a tuturor episoadelor.
fn info_of(preview: &Preview) -> SharedString {
    let minutes = match preview.kind.as_str() {
        "movie" => preview.minutes(),
        _ => None,
    };
    year_and_length(preview.year(), minutes).into()
}
