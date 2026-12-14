//! Variantele din memorie (`streams_cache.rs`) în fereastra de detalii: o listă
//! adusă de curând se arată pe loc, iar „Redă” pornește cu ea cursa fără să mai
//! aștepte add-on-urile. Una mai veche de `REFRESH` se cere din nou pe fundal și
//! se înlocuiește când sosește; până atunci rămâne cea veche.

use std::time::Instant;

use gpui::Context;

use crate::noctura::Noctura;
use crate::streams_ahead::Wish;
use crate::streams_cache::REFRESH;
use crate::versions::Version;

impl Noctura {
    /// Adevărat dacă lista a venit din memorie.
    pub fn streams_from_cache(&mut self, wish: &Wish, cx: &mut Context<Self>) -> bool {
        let Some((list, age)) = self.stream_cache.get(&wish.key, Instant::now()) else {
            return false;
        };
        eprintln!(
            "noctura: variantele pentru {} sunt din memorie, de acum {} s",
            wish.id,
            age.as_secs()
        );
        self.streams_ready(wish.id.clone(), list, cx);
        if age >= REFRESH && !self.ahead.is_asking(&wish.key) {
            eprintln!("noctura: le cer din nou pe fundal");
            self.ask_and_keep(wish.clone(), cx);
        }
        true
    }

    /// Un răspuns de la add-on-uri: din fereastra de detalii, de pe fundal sau
    /// cerut dinainte. Intră în memorie și, dacă e pentru titlul deschis, în listă.
    pub fn streams_arrived(
        &mut self,
        key: String,
        id: String,
        list: Vec<Version>,
        cx: &mut Context<Self>,
    ) {
        // Un răspuns gol (add-on-urile n-au răspuns) nu șterge lista arătată din
        // memorie; doar o fereastră care încă așteaptă află că nu e nimic.
        if list.is_empty() && !self.waits_streams(&id) {
            return;
        }
        self.stream_cache.put(key, list.clone(), Instant::now());
        self.streams_ready(id, list, cx);
    }

    fn waits_streams(&self, id: &str) -> bool {
        match &self.details {
            Some(state) => state.versions.asked_for == id && state.versions.loading,
            None => false,
        }
    }
}
