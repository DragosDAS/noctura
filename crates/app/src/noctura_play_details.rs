//! „Redă” din fereastra de detalii. Întâi contează varianta aleasă de om pentru
//! titlu (`noctura_chosen.rs`). Altfel, un titlu de pe archive.org pornește
//! torrentul lui de acolo, care are mereu și sursa web, iar unul din add-on-uri
//! ia cel mai bun candidat (`noctura_pick.rs`), cu cursă dacă sunt mai mulți.

use gpui::{Context, Window};

use crate::catalog::Origin;
use crate::details_streams::nothing_to_play;
use crate::episode_ref::EpisodeRef;
use crate::noctura::Noctura;
use crate::noctura_versions::chosen_episode;
use crate::versions_wait::must_wait;

impl Noctura {
    pub fn play_details(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        eprintln!("noctura: click pe „Redă” în detalii");
        // Variantele unui film pot veni înaintea detaliilor; fără ele (durata, anul)
        // alegerea și istoricul ar ieși altfel, deci „Redă” le așteaptă.
        if self.wait_for_details(window) {
            return;
        }
        if let Some(version) = self.chosen_version() {
            eprintln!(
                "noctura: „Redă” ia varianta aleasă de tine: {}",
                version.label
            );
            self.play_with(version, window, cx);
            return;
        }
        let Some(state) = &self.details else {
            return;
        };
        match state.details.item.origin {
            Origin::Addon { .. } => self.play_best(window, cx),
            Origin::Archive => self.play_own_source(window, cx),
        }
    }

    /// `true` (și „Redă” pornește singur mai târziu) dacă un film din add-on-uri
    /// n-are încă detaliile.
    fn wait_for_details(&mut self, window: &mut Window) -> bool {
        let Some(state) = &mut self.details else {
            return false;
        };
        let addon = matches!(state.details.item.origin, Origin::Addon { .. });
        if !addon || state.details.loaded {
            return false;
        }
        state.play_soon = Some(window.window_handle());
        eprintln!("noctura: „Redă” așteaptă detaliile");
        true
    }

    /// `true` (și „Redă” pornește singur mai târziu) dacă mai merită așteptat după
    /// add-on-urile care n-au răspuns.
    fn wait_for_versions(&mut self, window: &mut Window) -> bool {
        // Aici ajungem doar când varianta aleasă de om nu e (încă) în listă.
        let chosen_missing = self.chosen_key().is_some();
        let Some(state) = &mut self.details else {
            return false;
        };
        let versions = &state.versions;
        let wait = must_wait(
            state.details.loaded,
            versions.loading,
            versions.grace_over,
            chosen_missing,
        );
        if wait {
            state.play_soon = Some(window.window_handle());
            eprintln!("noctura: „Redă” mai așteaptă celelalte add-on-uri");
        }
        wait
    }

    /// Click pe caseta archive.org: titlul se întoarce la sursa lui implicită.
    pub fn play_archive(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.remember_choice(None);
        self.play_own_source(window, cx);
    }

    /// Cel mai bun candidat, cu cursă dacă sunt mai mulți torente buni.
    fn play_best(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ranked = self.ranked_versions();
        // Cu variante venite doar de la unele add-on-uri, celelalte mai au puțin
        // timp (`versions_wait.rs`); „Redă” pornește singur după aceea.
        if !ranked.is_empty() && self.wait_for_versions(window) {
            return;
        }
        // Lista se scrie doar aici, la pornire, nu și când o cere fereastra de detalii.
        for candidate in &ranked {
            eprintln!(
                "noctura: candidat {} [{}] {}",
                candidate.score,
                candidate.addons.join(", "),
                candidate.version.label
            );
        }
        // Fără variantă, playerul ar spune doar „alege întâi o variantă”. Dacă
        // variantele încă vin, „Redă” pornește singur când sosesc (`play_details_soon`);
        // dacă nu e niciuna, rămânem în detalii, unde scrie de ce (`details_streams.rs`).
        let Some(best) = ranked.first() else {
            if let Some(state) = &mut self.details
                && !nothing_to_play(state)
            {
                state.play_soon = Some(window.window_handle());
                eprintln!("noctura: „Redă” așteaptă variantele");
            }
            return;
        };
        // Cu mai mulți torente buni, primii pornesc în cursă (`noctura_race.rs`).
        self.racers = self.racers_of(&ranked);
        self.play_with(best.version.clone(), window, cx);
    }

    /// Titlul fără variantă de add-on. Un capitol de pe archive.org are fișierul
    /// lui în torrentul titlului.
    fn play_own_source(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(state) = &self.details else {
            return;
        };
        let mut item = state.details.item.clone();
        let episode = chosen_episode(state.details.meta.as_ref(), state.episode);
        if let Some(episode) = episode
            && let Some(file) = &episode.file
        {
            item.file = Some(file.clone().into());
            item.episode = Some(EpisodeRef::of(episode));
        }
        self.play(item, window, cx);
    }
}
