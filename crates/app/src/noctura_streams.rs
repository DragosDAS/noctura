//! Variantele de redare ca parte din `Noctura`: după metadate (care spun id-ul IMDb
//! și episoadele), întrebăm add-on-urile pornite care dau stream-uri pentru acel
//! tip și id. Fiecare add-on răspunde pe runtime-ul din `web.rs`; un add-on care
//! nu răspunde nu le oprește pe celelalte. O listă adusă de curând vine din memorie
//! (`noctura_streams_cached.rs`), iar una cerută deja dinainte nu se cere a doua oară.

use futures::channel::oneshot;
use gpui::Context;
use noctura_addons::Addon;

use crate::noctura::Noctura;
use crate::noctura_dev_extra::extra_versions;
use crate::pick_group::key;
use crate::streams_ahead::Wish;
use crate::streams_cache::cache_key;
use crate::versions::Version;
use crate::versions_ask::{ask_all, stream_target};

impl Noctura {
    pub fn fetch_streams(&mut self, cx: &mut Context<Self>) {
        let Some(state) = &self.details else {
            return;
        };
        let Some((kind, id)) = stream_target(&state.details, state.episode) else {
            return;
        };
        let askers = self.stream_askers(&kind, &id);
        let key = cache_key(&id, &askers);
        let preferred = self.preferred_quality();
        let Some(state) = &mut self.details else {
            return;
        };
        let versions = &mut state.versions;
        versions.asked_for = id.clone();
        versions.asked = askers.len();
        versions.loading = !askers.is_empty();
        versions.list.clear();
        versions.preferred = preferred;
        versions.filter = None;
        versions.extra = 0;
        versions.best = None;
        let wish = Wish {
            key,
            kind,
            id,
            askers,
        };
        if self.streams_from_cache(&wish, cx) {
            return;
        }
        // Cererea făcută dinainte (`noctura_streams_ahead.rs`) e deja pe drum: lista
        // vine de la ea, fără o a doua cerere la aceleași add-on-uri.
        if self.ahead.is_asking(&wish.key) {
            eprintln!("noctura: variantele pentru {} sunt cerute deja", wish.id);
            return;
        }
        self.ask_and_keep(wish, cx);
    }

    /// Întreabă add-on-urile, iar răspunsul intră și în memorie.
    pub fn ask_and_keep(&mut self, wish: Wish, cx: &mut Context<Self>) {
        let Wish {
            key,
            kind,
            id,
            askers,
        } = wish;
        let Some(receiver) = self.ask_streams(askers, kind, id.clone()) else {
            return;
        };
        cx.spawn(async move |noctura, cx| {
            let Ok(list) = receiver.await else {
                return;
            };
            let _ = noctura.update(cx, |noctura, cx| noctura.streams_arrived(key, id, list, cx));
        })
        .detach();
    }

    /// Add-on-urile pornite care dau stream-uri pentru tipul și id-ul dat.
    pub fn stream_askers(&self, kind: &str, id: &str) -> Vec<Addon> {
        let mut askers = Vec::new();
        for addon in self.active_addons() {
            if addon.manifest.serves("stream", kind, id) {
                askers.push(addon);
            }
        }
        askers
    }

    /// Întreabă add-on-urile pe runtime-ul web; `None` dacă n-are pe cine sau cum.
    pub fn ask_streams(
        &self,
        askers: Vec<Addon>,
        kind: String,
        id: String,
    ) -> Option<oneshot::Receiver<Vec<Version>>> {
        let web = self.web.as_ref()?;
        if askers.is_empty() {
            return None;
        }
        let (answer, receiver) = oneshot::channel();
        let http = web.http.clone();
        web.runtime.spawn(async move {
            let _ = answer.send(ask_all(http, askers, kind, id).await);
        });
        Some(receiver)
    }

    pub fn streams_ready(&mut self, id: String, mut list: Vec<Version>, cx: &mut Context<Self>) {
        list.extend(extra_versions());
        let chosen = self.chosen_key();
        let Some(state) = &mut self.details else {
            return;
        };
        if state.versions.asked_for != id {
            return;
        }
        eprintln!(
            "noctura: {} variante din add-on-uri pentru {id}",
            list.len()
        );
        state.versions.list = list;
        state.versions.chosen = chosen;
        state.versions.loading = false;
        let best = self
            .ranked_versions()
            .first()
            .map(|best| key(&best.version.play));
        if let Some(state) = &mut self.details {
            state.versions.best = best;
        }
        self.play_details_soon(cx);
        cx.notify();
    }
}
