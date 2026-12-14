//! Ce se întâmplă la click în lista de variante: alt episod (‹ ›) cere din nou
//! variantele, iar o variantă pornește playerul cu ea și rămâne alegerea omului
//! pentru titlu (`noctura_chosen.rs`). „Redă” de sus e în `noctura_play_details.rs`.
//! Playerul primește și celelalte surse bune, pentru „Altă sursă”.

use gpui::{Context, Window};

use crate::episode_ref::EpisodeRef;
use crate::noctura::Noctura;
use crate::title_meta::Episode;
use crate::versions::{Version, with_version};

impl Noctura {
    /// Mută episodul ales cu `step` (-1 sau +1), în limitele listei.
    pub fn step_episode(&mut self, step: isize, cx: &mut Context<Self>) {
        let Some(state) = &mut self.details else {
            return;
        };
        let Some(meta) = &state.details.meta else {
            return;
        };
        let wanted = state.episode as isize + step;
        if wanted < 0 || wanted as usize >= meta.episodes.len() {
            return;
        }
        state.episode = wanted as usize;
        self.fetch_streams(cx);
        cx.notify();
    }

    /// Click pe o variantă: alegerea manuală are prioritate și se ține minte.
    pub fn play_version(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(state) = &self.details else {
            return;
        };
        let Some(version) = state.versions.list.get(index) else {
            return;
        };
        let version = version.clone();
        self.remember_choice(Some(&version));
        self.play_with(version, window, cx);
    }

    /// Pornește titlul deschis în detalii cu varianta dată.
    pub fn play_with(&mut self, version: Version, window: &mut Window, cx: &mut Context<Self>) {
        let Some(state) = &self.details else {
            return;
        };
        let episode = chosen_episode(state.details.meta.as_ref(), state.episode);
        let item = with_version(&state.details.item, &version, episode.map(EpisodeRef::of));
        // Detaliile se închid odată cu intrarea în player, deci sursele se iau acum.
        let sources = self.player_sources();
        // Add-on-urile care n-au răspuns încă își pun variantele în „Altă sursă”.
        let late = self.late_sources(item.episode.clone());
        self.play(item, window, cx);
        if let Some(player) = &mut self.player {
            player.sources = sources;
        }
        self.late = late;
    }
}

pub fn chosen_episode(meta: Option<&crate::title_meta::Meta>, index: usize) -> Option<&Episode> {
    meta?.episodes.get(index)
}
