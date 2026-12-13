//! Căutarea ca parte din `Noctura`. La fiecare literă așteptăm puțin (`PAUSE`);
//! dacă între timp s-a mai scris ceva, căutarea veche nu mai pornește. Căutarea
//! propriu-zisă merge pe runtime-ul din `web.rs`, iar rezultatele se întorc pe un
//! canal și ajung pe ecran doar dacă sunt tot pentru textul din câmp.

use std::time::Duration;

use futures::channel::oneshot;
use gpui::Context;

use crate::addon_search::{search_addons, search_list};
use crate::found_addon_cards::addon_cards;
use crate::found_cards::cards_of;
use crate::noctura::Noctura;
use crate::search::SearchStatus;
use crate::web_search::{Found, search_all};

/// Cât așteptăm după ultima literă, ca să nu căutăm la fiecare tastă.
const PAUSE: Duration = Duration::from_millis(300);

/// `id`-ul câmpului de căutare, ca `text_changed` să-l recunoască.
pub const SEARCH_FIELD: &str = "search-query";

impl Noctura {
    /// Un câmp de text s-a schimbat de la tastatură; dintre toate câmpurile, doar
    /// căutarea face ceva imediat cu textul nou.
    pub fn text_changed(&mut self, field: &str, cx: &mut Context<Self>) {
        if field == SEARCH_FIELD {
            self.search_changed(cx);
        }
        // Codul unei culori din modul Pro al subtitrărilor se aplică pe loc.
        if field == crate::settings_subs_color::HEX_FIELD {
            self.hex_typed();
        }
    }

    /// Textul din câmp s-a schimbat (o literă, o sugestie, butonul X).
    pub fn search_changed(&mut self, cx: &mut Context<Self>) {
        self.search.turn += 1;
        let turn = self.search.turn;
        let query = self.search.query.text.trim().to_string();
        if query.is_empty() {
            self.search.status = SearchStatus::Idle;
            self.search.results.clear();
            self.search.asked.clear();
            cx.notify();
            return;
        }
        // Rezultatele vechi rămân pe ecran cât se caută, ca pagina să nu clipească.
        self.search.status = SearchStatus::Loading;
        cx.spawn(async move |noctura, cx| {
            cx.background_executor().timer(PAUSE).await;
            let _ = noctura.update(cx, |noctura, cx| {
                if noctura.search.turn == turn {
                    noctura.run_search(query, turn, cx);
                }
            });
        })
        .detach();
        cx.notify();
    }

    fn run_search(&mut self, query: String, turn: usize, cx: &mut Context<Self>) {
        let Some(web) = &self.web else {
            self.search.status = SearchStatus::Failed;
            cx.notify();
            return;
        };
        let (answer, receiver) = oneshot::channel();
        let searcher = web.searcher.clone();
        let addons = search_list(&self.active_addons(), self.cinemeta_addon());
        let (http, asked) = (web.http.clone(), query.clone());
        let off = self.prefs.sources_off();
        web.runtime.spawn(async move {
            // Add-on-urile și sursele din `indexers/` se întreabă în același timp.
            let from_addons = tokio::spawn(search_addons(http, addons, asked.clone()));
            let mut found = search_all(searcher, asked, off).await;
            if let Ok(more) = from_addons.await {
                found.add(more);
            }
            let _ = answer.send(found);
        });
        cx.spawn(async move |noctura, cx| {
            let Ok(found) = receiver.await else {
                return;
            };
            let _ = noctura.update(cx, |noctura, cx| {
                noctura.search_done(turn, query, found, cx)
            });
        })
        .detach();
    }

    fn search_done(&mut self, turn: usize, query: String, found: Found, cx: &mut Context<Self>) {
        if self.search.turn != turn {
            return;
        }
        // Întâi ce au găsit add-on-urile instalate de om, apoi archive.org.
        let mut cards = addon_cards(&found.previews);
        cards.extend(cards_of(&found.results));
        // La profilul „Copii”, doar titlurile potrivite (`kids_search.rs`).
        let cards = self.kids_search(cards, cx);
        eprintln!(
            "noctura: căutarea „{query}”: {} rezultate din {} surse, {} cu probleme",
            cards.len(),
            found.searched,
            found.failed
        );
        self.fetch_card_thumbs(&cards, cx);
        // Doar căutările care au găsit ceva: o greșeală de tipar n-are rost păstrată.
        if !cards.is_empty() {
            self.note_search(&query);
            self.remember_search(&query);
        }
        // Fără nicio sursă care să fi răspuns (sau fără nicio sursă), „niciun
        // rezultat” ar fi o minciună.
        self.search.status = match found.failed == found.searched {
            true => SearchStatus::Failed,
            false => SearchStatus::Done,
        };
        self.search.results = cards;
        self.search.asked = query;
        self.search.searched = found.searched;
        self.search.failed = found.failed;
        cx.notify();
    }
}
