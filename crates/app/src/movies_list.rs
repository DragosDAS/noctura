//! Ce arată ecranul Filme: genurile care au titluri și cardurile genului ales.
//! „Toate” ia pe rând câte un titlu din fiecare gen, ca grila să nu înceapă cu
//! patruzeci de comedii; filmele din add-on-uri vin primele, iar paginile lor aduse
//! la derulare vin la capăt. Fiecare o singură dată. La fiecare pornire grila
//! începe în alt loc (`seed`), ca la Netflix.

use std::collections::{HashMap, HashSet};

use gpui::SharedString;

use crate::catalog::{Art, Card, Item, Origin};
use crate::discover_fetch::FoundRow;
use crate::duration_text::year_and_length;
use crate::film::Film;
use crate::found_cards::card_of;
use crate::home_mix::rotated;
use crate::movie_genres::GenreDef;
use crate::movies_disk::{AddonMovie, MoviesSaved};
use crate::paging::Paging;
use crate::tmdb_studios::Studio;

#[derive(Default)]
pub struct MoviesState {
    /// Genurile din `genres.json`, în ordinea filtrelor.
    pub genres: Vec<GenreDef>,
    pub found: MoviesSaved,
    /// `id`-ul genului ales; `None` înseamnă toate.
    pub picked: Option<String>,
    /// Ecranul și-a cerut deja titlurile; la o nouă intrare nu caută din nou.
    pub asked: bool,
    /// Filmele din paginile aduse la derulare (`noctura_movies_more.rs`). Nu se
    /// scriu pe disc: la pornirea următoare ecranul începe iar cu prima pagină.
    pub more: Vec<AddonMovie>,
    pub paging: Paging,
    /// Altul la fiecare pornire (`home_seed.rs`): grila începe în alt loc, ca
    /// ecranul să nu arate mereu aceleași filme în aceeași ordine.
    pub seed: u64,
    /// Categoriile aduse de la Cinemeta (`noctura_discover.rs`), filme și seriale.
    pub discover: Vec<FoundRow>,
    pub discovering: bool,
    /// Filmele actorilor preferați (`noctura_actor_films.rs`), doar pentru motor.
    pub actor_films: Vec<Film>,
    /// Actorii deja căutați la pornirea asta, ca fiecare să fie o singură cerere.
    pub actors_asked: HashSet<String>,
    /// Filmele studiourilor preferate (`noctura_studio_films.rs`), doar pentru motor.
    pub studio_films: Vec<Film>,
    /// Studiourile filmelor văzute, după nume cu litere mici (`noctura_studios.rs`).
    pub studios_known: HashMap<String, Studio>,
    /// Studiourile se cer o singură dată pe pornire.
    pub studios_asked: bool,
    /// Filmele din add-on-uri în ordinea omului (`grid_mix.rs`); goală până la
    /// primele rânduri, când grila folosește ordinea catalogului.
    pub mix: Vec<AddonMovie>,
}

/// Genurile cu cel puțin un titlu; restul nu primesc filtru.
pub fn shown_genres(state: &MoviesState) -> Vec<GenreDef> {
    let mut shown = Vec::new();
    for def in &state.genres {
        let archive = state
            .found
            .archive
            .get(&def.id)
            .is_some_and(|items| !items.is_empty());
        let addons = state
            .found
            .addons
            .iter()
            .any(|movie| movie.genres.contains(&def.id));
        if archive || addons {
            shown.push(def.clone());
        }
    }
    shown
}

pub fn movie_cards(state: &MoviesState) -> Vec<Card> {
    let mut lists = Vec::new();
    for def in &state.genres {
        let wanted = state.picked.as_ref().is_none_or(|picked| *picked == def.id);
        if let (true, Some(items)) = (wanted, state.found.archive.get(&def.id)) {
            let mut items = items.clone();
            let start = turn(state.seed, items.len());
            items.rotate_left(start);
            lists.push(items);
        }
    }
    let start = turn(state.seed, lists.len());
    lists.rotate_left(start);
    // Întâi filmele add-on-urilor: pentru ele și-a pus omul add-on-ul, iar sub
    // sutele de titluri de pe archive.org nu le-ar mai găsi.
    // Grila se face din nou la fiecare cadru, deci dublurile le prindem cu un
    // set: cu o căutare prin toată lista, sute de filme deveneau sute de mii de
    // comparații pe cadru, iar derularea sacada.
    let mut seen = HashSet::new();
    let mut first: Vec<Card> = Vec::new();
    add_movies(&mut first, &mut seen, &state.found.addons, state);
    let mut cards = match state.mix.is_empty() {
        true => rotated(first, state.seed),
        false => {
            let mut mixed = Vec::new();
            seen.clear();
            add_movies(&mut mixed, &mut seen, &state.mix, state);
            mixed
        }
    };
    let longest = lists.iter().map(|items| items.len()).max().unwrap_or(0);
    for index in 0..longest {
        for items in &lists {
            if let Some(item) = items.get(index) {
                add(
                    &mut cards,
                    &mut seen,
                    card_of(&item.id, &item.title, item.year),
                );
            }
        }
    }
    // Paginile aduse la derulare vin la capăt, unde a ajuns omul.
    add_movies(&mut cards, &mut seen, &state.more, state);
    cards
}

/// De unde începe o listă de `len`, după `seed`.
fn turn(seed: u64, len: usize) -> usize {
    match len {
        0 => 0,
        _ => (seed % len as u64) as usize,
    }
}

/// Filmele add-on-urilor din genul ales.
fn add_movies(
    cards: &mut Vec<Card>,
    seen: &mut HashSet<SharedString>,
    movies: &[AddonMovie],
    state: &MoviesState,
) {
    for movie in movies {
        let wanted = state
            .picked
            .as_ref()
            .is_none_or(|picked| movie.genres.contains(picked));
        if wanted {
            add(cards, seen, addon_card(movie));
        }
    }
}

pub fn addon_card(movie: &AddonMovie) -> Card {
    let poster = movie.poster.clone().unwrap_or_default();
    let item = Item {
        id: movie.id.clone().into(),
        name: movie.title.clone().into(),
        art: Art::Poster(poster.into()),
        file: None,
        origin: Origin::Addon {
            kind: "movie".into(),
        },
        stream: None,
        episode: None,
    };
    let info = SharedString::from(year_and_length(movie.year, movie.minutes));
    Card {
        item,
        info,
        watched: None,
        out_of_cache: false,
        rating: movie.rating,
    }
}

fn add(cards: &mut Vec<Card>, seen: &mut HashSet<SharedString>, card: Card) {
    if seen.insert(card.item.id.clone()) {
        cards.push(card);
    }
}
