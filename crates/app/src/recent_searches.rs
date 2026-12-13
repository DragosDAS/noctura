//! Căutările recente de sub câmpul gol: ultimele texte care au găsit ceva, cel mai
//! nou primul și fără dubluri, ca să poți căuta din nou dintr-un click. Regulile
//! stau aici, fără ecran și fără disc (`recent_searches_disk.rs`), ca să se testeze.

use serde::{Deserialize, Serialize};

/// Câte încap sub câmp fără să împingă rezultatele prea jos.
pub const MOST: usize = 8;
/// Mai scurt e mai degrabă o literă scăpată; două litere pot fi un titlu întreg.
const SHORTEST: usize = 2;
/// Căutarea pornește singură la o pauză în scris (`noctura_search.rs`), deci un
/// titlu scris în două reprize ar ieși două căutări. Ca la gusturi (`taste_signals.rs`).
const SAME_SEARCH_S: u64 = 90;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Recent {
    pub text: String,
    /// Secunde de la 1970, ca la gusturi.
    pub at: u64,
}

/// Textul a găsit ceva: urcă primul. Dacă tocmai a continuat (sau a scurtat)
/// căutarea de dinainte, o înlocuiește, ca să nu rămână jumătăți de cuvânt.
pub fn remember(list: &mut Vec<Recent>, typed: &str, now: u64) {
    let text = tidy(typed);
    if text.chars().count() < SHORTEST {
        return;
    }
    if let Some(last) = list.first()
        && now.saturating_sub(last.at) < SAME_SEARCH_S
        && related(&last.text, &text)
    {
        list.remove(0);
    }
    forget(list, &text);
    list.insert(0, Recent { text, at: now });
    list.truncate(MOST);
}

/// Scoate textul din listă, oricum ar fi scris cu litere mari sau mici.
pub fn forget(list: &mut Vec<Recent>, text: &str) {
    let lower = text.to_lowercase();
    list.retain(|one| one.text.to_lowercase() != lower);
}

/// Unul e începutul celuilalt: „noa” și „noaptea”, în orice ordine.
fn related(old: &str, new: &str) -> bool {
    let (old, new) = (old.to_lowercase(), new.to_lowercase());
    new.starts_with(&old) || old.starts_with(&new)
}

/// Fără spații la capete și cu câte un singur spațiu între cuvinte.
fn tidy(typed: &str) -> String {
    let mut words = Vec::new();
    for word in typed.split_whitespace() {
        words.push(word);
    }
    words.join(" ")
}
