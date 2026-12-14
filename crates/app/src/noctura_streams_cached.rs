//! Variantele din memorie (`streams_cache.rs`) și cele deja cerute, în fereastra de
//! detalii. O listă adusă de curând se arată pe loc, iar „Redă” pornește cu ea cursa
//! fără să mai aștepte add-on-urile; una mai veche de `REFRESH` se cere din nou pe
//! fundal și se înlocuiește când au răspuns toate. O cerere încă pe drum (făcută
//! dinainte) dă fereastrei ce a sosit deja, iar restul vine pe rând, ca de obicei.

use std::time::Instant;

use gpui::Context;

use crate::noctura::Noctura;
use crate::streams_ahead::Wish;
use crate::streams_cache::REFRESH;
use crate::versions_ask::{Answer, merged};

impl Noctura {
    /// Adevărat dacă lista a venit din memorie.
    pub fn streams_from_cache(&mut self, wish: &Wish, cx: &mut Context<Self>) -> bool {
        let Some((list, age)) = self.stream_cache.get(&wish.key, Instant::now()) else {
            return false;
        };
        let Some(state) = &mut self.details else {
            return false;
        };
        eprintln!(
            "noctura: variantele pentru {} sunt din memorie, de acum {} s",
            wish.id,
            age.as_secs()
        );
        let versions = &mut state.versions;
        versions.answers = vec![Answer {
            index: 0,
            versions: list,
        }];
        versions.cached = true;
        let asked = versions.asked;
        self.refresh_versions(asked, cx);
        if age >= REFRESH && !self.stream_cache.on_the_way.has(&wish.key) {
            eprintln!("noctura: le cer din nou pe fundal");
            self.ask_and_keep(wish.clone(), false, cx);
        }
        true
    }

    /// Adevărat dacă aceleași add-on-uri sunt deja întrebate de altă cerere.
    pub fn join_streams(&mut self, wish: &Wish, cx: &mut Context<Self>) -> bool {
        let Some(so_far) = self.stream_cache.on_the_way.so_far(&wish.key) else {
            return false;
        };
        eprintln!(
            "noctura: variantele pentru {} sunt cerute deja ({} răspunsuri sosite)",
            wish.id,
            so_far.len()
        );
        for answer in so_far {
            self.stream_answer(wish.id.clone(), answer, cx);
        }
        true
    }

    /// Un add-on a răspuns: intră în lista ferestrei care îl așteaptă sau, dacă
    /// filmul a pornit deja, în „Altă sursă” din player (`noctura_late_sources.rs`).
    pub fn answer_arrived(
        &mut self,
        key: &str,
        id: String,
        answer: Answer,
        cx: &mut Context<Self>,
    ) {
        self.stream_cache.on_the_way.add(key, answer.clone());
        if self.waits_streams(&id) {
            self.stream_answer(id, answer, cx);
        } else {
            self.late_answer(&id, answer, cx);
        }
    }

    /// Au răspuns toate: lista întreagă intră în memorie, iar una arătată din
    /// memorie se înlocuiește cu ea.
    pub fn answers_done(&mut self, key: &str, id: String, cx: &mut Context<Self>) {
        let answers = self.stream_cache.on_the_way.finish(key);
        let list = merged(&answers);
        let found = list.len();
        self.stream_cache.put(key.to_string(), list, Instant::now());
        if let Some(state) = &mut self.details
            && state.versions.asked_for == id
            && state.versions.cached
            && found > 0
        {
            eprintln!("noctura: lista din memorie pentru {id} e acum cea nouă: {found}");
            state.versions.answers = answers;
            state.versions.cached = false;
            let asked = state.versions.asked;
            self.refresh_versions(asked, cx);
        }
        self.streams_done(id, cx);
    }

    fn waits_streams(&self, id: &str) -> bool {
        match &self.details {
            Some(state) => state.versions.asked_for == id && state.versions.loading,
            None => false,
        }
    }
}
