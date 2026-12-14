//! Variantele cerute înainte de „Redă” (`streams_ahead.rs`): pentru filmul din
//! imaginea mare, de cum apare, și pentru cardul pe care mouse-ul stă `DWELL`.
//! Răspunsul intră în memorie (`streams_cache.rs`), iar detaliile deschise apoi
//! îl iau de acolo. Doar filmele din add-on-uri: id-ul lor e tot ce trebuie, pe
//! când un serial are nevoie întâi de episoade, iar un titlu de pe archive.org
//! pornește oricum din torrentul lui.

use std::time::Instant;

use gpui::Context;

use crate::catalog::{Item, Origin};
use crate::noctura::Noctura;
use crate::streams_ahead::{DWELL, Wish};
use crate::streams_cache::cache_key;

impl Noctura {
    /// Din `card.rs`: mouse-ul a intrat pe card sau a ieșit de pe el.
    pub fn card_hover(&mut self, item: &Item, hovered: bool, cx: &mut Context<Self>) {
        if !hovered {
            self.ahead.leave(&item.id);
            return;
        }
        if ahead_kind(item).is_none() {
            return;
        }
        let turn = self.ahead.rest(&item.id);
        let item = item.clone();
        cx.spawn(async move |noctura, cx| {
            cx.background_executor().timer(DWELL).await;
            let _ = noctura.update(cx, |noctura, cx| {
                if noctura.ahead.rested(&item.id, turn) {
                    noctura.want_streams(&item, cx);
                }
            });
        })
        .detach();
    }

    /// Cere variantele filmului dacă nu sunt deja proaspete în memorie.
    pub fn want_streams(&mut self, item: &Item, cx: &mut Context<Self>) {
        let Some(kind) = ahead_kind(item) else {
            return;
        };
        let id = item.id.to_string();
        let askers = self.stream_askers(&kind, &id);
        if askers.is_empty() || self.web.is_none() {
            return;
        }
        let key = cache_key(&id, &askers);
        if self.stream_cache.fresh(&key, Instant::now()) {
            return;
        }
        let wish = Wish {
            key,
            kind,
            id,
            askers,
        };
        if let Some(wish) = self.ahead.want(wish) {
            self.ask_ahead(wish, cx);
        }
    }

    fn ask_ahead(&mut self, wish: Wish, cx: &mut Context<Self>) {
        // Cât a stat la rând, fereastra de detalii poate să fi adus deja lista.
        if self.stream_cache.fresh(&wish.key, Instant::now()) {
            self.ahead_done(cx);
            return;
        }
        eprintln!("noctura: cer dinainte variantele pentru {}", wish.id);
        let Wish {
            key,
            kind,
            id,
            askers,
        } = wish;
        let Some(receiver) = self.ask_streams(askers, kind, id.clone()) else {
            self.ahead_done(cx);
            return;
        };
        cx.spawn(async move |noctura, cx| {
            let list = receiver.await.unwrap_or_default();
            let _ = noctura.update(cx, |noctura, cx| {
                eprintln!("noctura: dinainte, {} variante pentru {id}", list.len());
                noctura.streams_arrived(key, id, list, cx);
                noctura.ahead_done(cx);
            });
        })
        .detach();
    }

    fn ahead_done(&mut self, cx: &mut Context<Self>) {
        if let Some(next) = self.ahead.done() {
            self.ask_ahead(next, cx);
        }
    }
}

/// Tipul de cerut dinainte: doar un film din add-on-uri fără sursă aleasă deja.
fn ahead_kind(item: &Item) -> Option<String> {
    match &item.origin {
        Origin::Addon { kind } if kind.as_ref() == "movie" && item.stream.is_none() => {
            Some(kind.to_string())
        }
        _ => None,
    }
}
