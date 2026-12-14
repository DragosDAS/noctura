//! Răspunsurile add-on-urilor intră în fereastra de detalii pe rând, de cum vin:
//! lista se vede crescând, iar „Redă” apăsat devreme nu mai așteaptă după cel mai
//! lent add-on (`versions_wait.rs`). Un răspuns pentru alt id (alt episod, alt
//! titlu deschis între timp) se aruncă.

use gpui::Context;

use crate::noctura::Noctura;
use crate::noctura_dev_extra::extra_versions;
use crate::pick_group::key;
use crate::versions_ask::{Answer, merged};
use crate::versions_wait::GRACE;

impl Noctura {
    /// Încă un add-on a răspuns.
    pub fn stream_answer(&mut self, id: String, answer: Answer, cx: &mut Context<Self>) {
        let chosen = self.chosen_key();
        let Some(state) = &mut self.details else {
            return;
        };
        let versions = &mut state.versions;
        if versions.asked_for != id || !versions.loading {
            return;
        }
        let found = answer.versions.len();
        versions.answers.push(answer);
        versions.chosen = chosen;
        let answered = versions.answers.len();
        eprintln!(
            "noctura: {found} variante de la al {answered}-lea add-on din {} pentru {id}",
            versions.asked
        );
        // Abia de la primul răspuns cu variante începe așteptarea celorlalte.
        let start_grace = found > 0 && !versions.waiting_rest;
        if start_grace {
            versions.waiting_rest = true;
        }
        self.refresh_versions(answered, cx);
        if start_grace {
            self.wait_grace(id, cx);
        }
    }

    /// N-a mai rămas niciun add-on de așteptat (și cel căzut fără răspuns s-a terminat).
    pub fn streams_done(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(state) = &self.details else {
            return;
        };
        if state.versions.asked_for != id || !state.versions.loading {
            return;
        }
        let asked = state.versions.asked;
        self.refresh_versions(asked, cx);
    }

    /// Lista, „Se caută…” și alegerea lui Noctura după `answered` răspunsuri.
    pub fn refresh_versions(&mut self, answered: usize, cx: &mut Context<Self>) {
        let Some(state) = &mut self.details else {
            return;
        };
        let versions = &mut state.versions;
        let mut list = merged(&versions.answers);
        list.extend(extra_versions());
        versions.list = list;
        versions.loading = answered < versions.asked;
        if !versions.loading {
            eprintln!(
                "noctura: {} variante din add-on-uri pentru {}",
                versions.list.len(),
                versions.asked_for
            );
        }
        self.update_best();
        self.play_details_soon(cx);
        cx.notify();
    }

    /// Varianta pe care o alege Noctura, arătată în detalii. Se calculează din nou și
    /// când sosesc detaliile, fiindcă alegerea ține cont de durata filmului.
    pub fn update_best(&mut self) {
        let best = self
            .ranked_versions()
            .first()
            .map(|best| key(&best.version.play));
        if let Some(state) = &mut self.details {
            state.versions.best = best;
        }
    }

    /// După `GRACE`, „Redă” nu mai așteaptă add-on-urile care n-au răspuns.
    fn wait_grace(&mut self, id: String, cx: &mut Context<Self>) {
        cx.spawn(async move |noctura, cx| {
            cx.background_executor().timer(GRACE).await;
            let _ = noctura.update(cx, |noctura, cx| {
                let Some(state) = &mut noctura.details else {
                    return;
                };
                if state.versions.asked_for != id {
                    return;
                }
                state.versions.grace_over = true;
                noctura.play_details_soon(cx);
            });
        })
        .detach();
    }
}
