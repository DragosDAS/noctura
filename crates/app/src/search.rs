//! Ecranul Căutare: câmpul mare de sus, căutările recente și sugestiile de
//! dedesubt, apoi rezultatele. Căutarea pornește singură la o scurtă pauză în
//! scris (vezi `noctura_search.rs`) și întreabă toate sursele de filme din `indexers/`.

use gpui::{App, Context, Div, ParentElement, SharedString, Styled, Window, div, px};

use crate::anim::slide_in;
use crate::catalog::Card;
use crate::noctura::Noctura;
use crate::recent_searches::Recent;
use crate::recent_searches_disk;
use crate::search_bar::search_bar;
use crate::search_hints::search_hints;
use crate::search_recent::search_recent;
use crate::search_results::search_results;
use crate::text_input::TextField;

/// Unde a ajuns ultima căutare.
#[derive(Clone, Copy, PartialEq)]
pub enum SearchStatus {
    /// Câmpul e gol: nu s-a căutat nimic.
    Idle,
    Loading,
    Done,
    /// Nicio sursă n-a răspuns (fără internet, de exemplu).
    Failed,
}

pub struct SearchState {
    pub query: TextField,
    pub status: SearchStatus,
    /// Textul pentru care sunt `results`; poate rămâne în urma câmpului cât se caută.
    pub asked: String,
    pub results: Vec<Card>,
    /// Câte surse a întrebat ultima căutare și câte n-au răspuns.
    pub searched: usize,
    pub failed: usize,
    /// Crește la fiecare literă, ca o căutare veche să nu-și mai scrie rezultatele.
    pub turn: usize,
    /// Căutările sugerate sub câmp, din `indexers/home/rows.json`.
    pub hints: Vec<SharedString>,
    /// Ultimele căutări ale profilului care au găsit ceva (`recent_searches.rs`).
    pub recent: Vec<Recent>,
}

impl SearchState {
    pub fn new(cx: &mut App) -> Self {
        SearchState {
            query: TextField::new(cx, ""),
            status: SearchStatus::Idle,
            asked: String::new(),
            results: Vec::new(),
            searched: 0,
            failed: 0,
            turn: 0,
            hints: Vec::new(),
            recent: recent_searches_disk::load(),
        }
    }
}

pub fn search_screen(noctura: &Noctura, window: &Window, cx: &mut Context<Noctura>) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(28.))
        .child(search_bar(noctura, window, cx))
        // Sugestiile vin din stânga, după câmp, ca privirea să coboare spre ele;
        // căutările recente, cât câmpul e gol, stau deasupra lor și vin odată cu ele.
        .child(slide_in(
            ("search-hints", noctura.visit),
            -24.,
            div()
                .flex()
                .flex_col()
                .gap(px(14.))
                .children(search_recent(noctura, cx))
                .child(search_hints(noctura, cx)),
        ))
        .child(search_results(noctura, cx))
}
