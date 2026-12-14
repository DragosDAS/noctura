//! Metadatele (archive.org, apoi Cinemeta) ca parte din `Noctura`: le cerem când se deschide
//! fereastra de detalii și pentru candidații imaginii mari de pe Acasă. Cererea merge
//! pe runtime-ul din `web.rs`; răspunsul ajunge doar la titlul pentru care a fost
//! cerut, dacă între timp s-a deschis altul.

use futures::channel::oneshot;
use gpui::Context;

use crate::catalog::{Item, Origin};
use crate::cinemeta::NAME;
use crate::lang::current;
use crate::noctura::Noctura;
use crate::title_meta::Meta;
use crate::tmdb_local::localize;
use crate::web_meta::{Ask, load_meta};

impl Noctura {
    pub fn fetch_meta(&mut self, item: &Item, cx: &mut Context<Self>) {
        if let Origin::Addon { kind } = &item.origin {
            self.fetch_addon_meta(item, &kind.clone(), cx);
            return;
        }
        let Some(web) = &self.web else {
            // Fără rețea nu vine nimic; detaliile spun asta în loc să se încarce mereu.
            self.meta_ready(item.id.to_string(), None, cx);
            return;
        };
        let (answer, receiver) = oneshot::channel();
        let ask = Ask {
            id: item.id.to_string(),
            hint: item.file.as_ref().map(|file| file.to_string()),
            name: item.name.to_string(),
            cinemeta: self.cinemeta_on(),
        };
        let (http, lang) = (web.http.clone(), current());
        web.runtime.spawn(async move {
            let mut meta = load_meta(http.clone(), ask).await;
            if let Ok(meta) = &mut meta {
                localize(&http, meta, lang).await;
            }
            let _ = answer.send(meta);
        });
        let id = item.id.to_string();
        cx.spawn(async move |noctura, cx| {
            let meta = match receiver.await {
                Ok(Ok(meta)) => Some(meta),
                Ok(Err(error)) => {
                    eprintln!("noctura: nu pot aduce metadatele pentru {id}: {error:#}");
                    None
                }
                Err(_) => None,
            };
            let _ = noctura.update(cx, |noctura, cx| noctura.meta_ready(id, meta, cx));
        })
        .detach();
    }

    /// Rândul „Cinemeta” din „Surse și add-on-uri” e pornit.
    pub fn cinemeta_on(&self) -> bool {
        for source in &self.prefs.sources {
            if source.name == NAME {
                return source.enabled;
            }
        }
        false
    }

    pub fn meta_ready(&mut self, id: String, meta: Option<Meta>, cx: &mut Context<Self>) {
        // Fundalul mare de la Cinemeta se descarcă abia acum; până vine, rămâne miniatura.
        if let Some(background) = meta.as_ref().and_then(|meta| meta.background.as_ref()) {
            self.fetch_picture(background, cx);
        }
        let mut opened = false;
        if let Some(state) = &mut self.details
            && state.details.item.id.as_ref() == id
        {
            state.details.meta = meta.clone();
            state.details.loaded = true;
            opened = true;
        }
        // Abia metadatele spun episoadele (și id-ul IMDb al unui titlu de pe
        // archive.org), deci variantele lor vin după ele. Un film din add-on-uri
        // le-a cerut deja la deschidere (`asks_early`), iar „Redă” apăsat între timp
        // aștepta doar detaliile.
        if opened {
            self.details_resume_episode();
            self.fetch_streams_once(cx);
            self.update_best();
            self.play_details_soon(cx);
        }
        if let Some(meta) = &meta {
            self.note_meta(&id, meta);
        }
        self.series_meta_ready(&id, &meta, cx);
        self.hero_meta_ready(&id, &meta, cx);
        cx.notify();
    }
}
