//! Variantele de redare ca parte din `Noctura`: întrebăm add-on-urile pornite care
//! dau stream-uri pentru tipul și id-ul titlului. Un film din add-on-uri le cere de
//! cum se deschide fereastra, odată cu metadatele, fiindcă id-ul lui e deja știut;
//! un serial abia după metadate, care spun episoadele. Fiecare add-on răspunde pe
//! runtime-ul din `web.rs`, iar răspunsurile intră în listă pe rând
//! (`noctura_streams_arrive.rs`); un add-on care nu răspunde nu le oprește pe celelalte.

use futures::StreamExt;
use futures::channel::{mpsc, oneshot};
use gpui::Context;
use noctura_addons::Addon;

use crate::catalog::{Item, Origin};
use crate::noctura::Noctura;
use crate::versions::Version;
use crate::versions_ask::{Answer, ask_all, ask_each, stream_target};

impl Noctura {
    pub fn fetch_streams(&mut self, cx: &mut Context<Self>) {
        let Some(state) = &self.details else {
            return;
        };
        let Some((kind, id)) = stream_target(&state.details, state.episode) else {
            return;
        };
        let askers = self.stream_askers(&kind, &id);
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
        versions.answers.clear();
        versions.waiting_rest = false;
        versions.grace_over = false;
        let Some(mut answers) = self.ask_each_stream(askers, kind, id.clone()) else {
            return;
        };
        cx.spawn(async move |noctura, cx| {
            while let Some(answer) = answers.next().await {
                let id = id.clone();
                let arrived =
                    noctura.update(cx, |noctura, cx| noctura.stream_answer(id, answer, cx));
                if arrived.is_err() {
                    return;
                }
            }
            let _ = noctura.update(cx, |noctura, cx| noctura.streams_done(id, cx));
        })
        .detach();
    }

    /// Ca `fetch_streams`, dar nu întreabă din nou pentru id-ul deja cerut: filmul
    /// le-a cerut la deschidere, iar metadatele venite după nu schimbă ce se cere.
    pub fn fetch_streams_once(&mut self, cx: &mut Context<Self>) {
        let Some(state) = &self.details else {
            return;
        };
        let target = stream_target(&state.details, state.episode);
        if let Some((_, id)) = &target
            && *id == state.versions.asked_for
        {
            return;
        }
        self.fetch_streams(cx);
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

    /// Întreabă add-on-urile pe runtime-ul web și dă răspunsurile pe rând, de cum vin.
    fn ask_each_stream(
        &self,
        askers: Vec<Addon>,
        kind: String,
        id: String,
    ) -> Option<mpsc::UnboundedReceiver<Answer>> {
        let web = self.web.as_ref()?;
        if askers.is_empty() {
            return None;
        }
        let (answers, receiver) = mpsc::unbounded();
        let http = web.http.clone();
        web.runtime
            .spawn(async move { ask_each(http, askers, kind, id, answers) });
        Some(receiver)
    }
}

/// Un film din add-on-uri: id-ul lui e tot ce trebuie pentru variante, deci nu
/// așteaptă metadatele. Serialele au nevoie de episoade, deci le așteaptă.
pub fn asks_early(item: &Item) -> bool {
    match &item.origin {
        Origin::Addon { kind } => kind.as_ref() == "movie",
        Origin::Archive => false,
    }
}
