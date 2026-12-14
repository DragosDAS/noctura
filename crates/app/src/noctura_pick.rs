//! Alegerea automată ca parte din `Noctura`: ce știe fereastra de detalii despre
//! titlu (durata filmului sau a episodului ales) devine `Wanted`, iar variantele
//! venite de la add-on-uri se ordonează cu `pick::rank`, după calitatea preferată
//! (`noctura_quality.rs`) și fără cele care nu încap pe disc. „Redă” pornește apoi
//! primul candidat, fără ca omul să citească lista.

use crate::details::DetailsState;
use crate::noctura::Noctura;
use crate::pick::{Wanted, rank};
use crate::pick_group::Candidate;
use crate::versions::Version;

impl Noctura {
    /// Candidații buni ai titlului deschis, cel mai bun primul.
    pub fn ranked_versions(&self) -> Vec<Candidate> {
        let Some(state) = &self.details else {
            return Vec::new();
        };
        self.rank_versions(&state.versions.list, runtime(state))
    }

    /// Candidații buni dintr-o listă de variante, cel mai bun primul. `minutes` e
    /// durata filmului sau a episodului; o folosesc și episoadele pornite din
    /// fereastra serialului (`noctura_episode_start.rs`), care n-au detalii deschise.
    pub fn rank_versions(&self, list: &[Version], minutes: Option<u32>) -> Vec<Candidate> {
        let mut wanted = Wanted {
            quality: self.preferred_quality(),
            minutes,
            room: self.room_for_movie(),
            lang: crate::lang::current(),
            goal: self.prefs.goal,
            ..Wanted::default()
        };
        self.known_speeds(&mut wanted);
        let mut ranked = rank(list, &wanted);
        // Nimic nu încape: le încercăm oricum, ca omul să afle de la mesajul de
        // disc plin cât loc îi trebuie, nu de la un „nu există variante”.
        if ranked.is_empty() {
            wanted.room = None;
            ranked = rank(list, &wanted);
        }
        ranked
    }
}

/// Durata episodului ales, la seriale, altfel a filmului.
fn runtime(state: &DetailsState) -> Option<u32> {
    let meta = state.details.meta.as_ref()?;
    match meta.episodes.get(state.episode) {
        Some(episode) => episode.minutes,
        None => meta.minutes,
    }
}
