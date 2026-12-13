//! Meniul de la clic dreapta (sau Control-clic) pe un card: ce rânduri are. Fiecare
//! apare doar când are sens pentru cardul acela, ca meniul să rămână scurt. Cum se
//! deschide e în `noctura_card_menu.rs`, cum arată în `card_menu_view.rs`.

use gpui::{FocusHandle, Pixels, Point};

use crate::catalog::{Item, Origin};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Choice {
    Details,
    LeaveContinue,
    MarkSeen,
    MarkUnseen,
    AddToList,
    RemoveFromList,
}

impl Choice {
    pub fn label(self) -> &'static str {
        match self {
            Choice::Details => "Detalii",
            Choice::LeaveContinue => "Scoate din „Continuă vizionarea”",
            Choice::MarkSeen => "Marchează ca văzut",
            Choice::MarkUnseen => "Marchează ca nevăzut",
            Choice::AddToList => "Adaugă în Lista mea",
            Choice::RemoveFromList => "Scoate din Lista mea",
        }
    }
}

/// Ce se știe despre titlu când se deschide meniul.
pub struct Facts {
    /// Cardul spune unde ai rămas: e din „Continuă vizionarea”.
    pub resumable: bool,
    /// La un film din istoric: văzut până la capăt sau doar început. `None` la
    /// seriale și la filmele nepornite: istoricul ține minte fișiere, iar un film
    /// nepornit încă n-are unul, deci n-ar avea unde să se scrie „văzut”.
    pub film_seen: Option<bool>,
    pub in_list: bool,
}

pub fn choices(facts: &Facts) -> Vec<Choice> {
    let mut list = vec![Choice::Details];
    if facts.resumable {
        list.push(Choice::LeaveContinue);
    }
    match facts.film_seen {
        Some(true) => list.push(Choice::MarkUnseen),
        Some(false) => list.push(Choice::MarkSeen),
        None => {}
    }
    match facts.in_list {
        true => list.push(Choice::RemoveFromList),
        false => list.push(Choice::AddToList),
    }
    list
}

/// Un film, nu un serial: cardul unui episod (din „Continuă”) e al serialului lui.
pub fn is_film(item: &Item) -> bool {
    let series = match &item.origin {
        Origin::Addon { kind } => kind.as_ref() == "series",
        Origin::Archive => false,
    };
    item.episode.is_none() && !series
}

pub struct CardMenu {
    pub item: Item,
    /// Unde s-a dat clic, în fereastră; meniul se deschide de acolo.
    pub at: Point<Pixels>,
    pub choices: Vec<Choice>,
    /// Meniul ia focusul, ca Escape să-l închidă.
    pub focus: FocusHandle,
    /// Cardul e de pe ecranul Seriale: „Detalii” deschide serialul.
    pub show: bool,
}
