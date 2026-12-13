//! Ce mai învață `Noctura` despre titlurile atinse: trăsăturile lor (din cataloage
//! sau, mai bogate, din detaliile aduse de la Cinemeta), ce a stat sus pe Acasă
//! fără să fie deschis și profilul de acum, pentru cine are nevoie de el.

use crate::catalog::{Item, Origin, Shelf};
use crate::film::Film;
use crate::film_pool::film_pool;
use crate::noctura::Noctura;
use crate::profile::{Profile, profile};
use crate::taste::now_secs;
use crate::title_meta::Meta;

/// Cât vede omul fără să deruleze: primele rânduri, primele carduri din ele.
const SHOWN_ROWS: usize = 3;
const SHOWN_CARDS: usize = 6;

impl Noctura {
    pub fn taste_profile(&self) -> Profile {
        profile(&self.taste, &film_pool(&self.movies), now_secs())
    }

    /// Trăsăturile din cataloage; detaliile (`note_meta`) le completează apoi.
    pub fn learn_film(&mut self, item: &Item) {
        let pool = film_pool(&self.movies);
        let film = match pool.get(&item.id) {
            Some(film) => film.clone(),
            None => Film {
                id: item.id.to_string(),
                kind: kind_of(item),
                title: item.name.to_string(),
                ..Film::default()
            },
        };
        self.taste.learn(film);
    }

    /// Din `meta_ready`: actorii și regizorii, doar pentru titlurile atinse.
    pub fn note_meta(&mut self, id: &str, meta: &Meta) {
        let Some(known) = self.taste.facts.get(id) else {
            return;
        };
        let film = Film {
            id: id.to_string(),
            kind: known.kind.clone(),
            title: meta.title.clone(),
            year: meta.year,
            poster: meta.poster.clone(),
            genres: meta.genres.clone(),
            cast: meta.cast.clone(),
            directors: meta.directors.clone(),
            rating: meta.rating,
            // Rămân cele știute (`Taste::learn` completează din ele).
            studios: Vec::new(),
            minutes: meta.minutes,
        };
        self.taste.learn(film);
        self.save_taste_soon();
    }

    /// Din `refresh_shelves`: ce a ajuns sus pe Acasă la pornirea asta.
    pub fn note_shown(&mut self, shelves: &[Shelf]) {
        let mut changed = false;
        for shelf in shelves.iter().take(SHOWN_ROWS) {
            for card in shelf.cards.iter().take(SHOWN_CARDS) {
                changed |= self.taste.shown(&card.item.id, &card.item.name, now_secs());
            }
        }
        if changed {
            self.save_taste_soon();
        }
    }
}

fn kind_of(item: &Item) -> String {
    match &item.origin {
        Origin::Archive => "archive".to_string(),
        Origin::Addon { kind } => kind.to_string(),
    }
}
