//! Variantele sosite după ce filmul a pornit. „Redă” nu așteaptă add-on-urile lente
//! (`versions_wait.rs`), iar fereastra de detalii se închide odată cu intrarea în
//! player, deci răspunsurile lor n-aveau unde să intre. Le punem în „Altă sursă”
//! din player, ordonate ca în detalii; filmul care rulează nu se schimbă.

use gpui::{Context, SharedString};

use crate::episode_ref::EpisodeRef;
use crate::noctura::Noctura;
use crate::noctura_pick::runtime;
use crate::noctura_source_switch::SHOWN;
use crate::versions_ask::{Answer, merged};

/// Ce ținem din detalii ca să ordonăm răspunsurile întârziate ale titlului pornit.
pub struct LateSources {
    asked_for: String,
    item: SharedString,
    episode: Option<EpisodeRef>,
    minutes: Option<u32>,
    answers: Vec<Answer>,
}

impl Noctura {
    /// Din `play_with`, înainte să se închidă detaliile; doar dacă mai sunt
    /// add-on-uri care n-au răspuns.
    pub fn late_sources(&self, episode: Option<EpisodeRef>) -> Option<LateSources> {
        let state = self.details.as_ref()?;
        if !state.versions.loading {
            return None;
        }
        Some(LateSources {
            asked_for: state.versions.asked_for.clone(),
            item: state.details.item.id.clone(),
            episode,
            minutes: runtime(state),
            answers: state.versions.answers.clone(),
        })
    }

    /// Un add-on a răspuns după pornire: lista din „Altă sursă” se face din nou.
    pub fn late_answer(&mut self, id: &str, answer: Answer, cx: &mut Context<Self>) {
        let (Some(late), Some(player)) = (&mut self.late, &self.player) else {
            return;
        };
        let same = late.asked_for == id
            && player.item.id == late.item
            && player.item.episode == late.episode;
        if !same || answer.versions.is_empty() {
            return;
        }
        let found = answer.versions.len();
        late.answers.push(answer);
        let list = merged(&late.answers);
        let minutes = late.minutes;
        let mut sources = Vec::new();
        for candidate in self.rank_list(&list, minutes).into_iter().take(SHOWN) {
            sources.push(candidate.version);
        }
        if let Some(player) = &mut self.player {
            player.sources = sources;
        }
        eprintln!("noctura: {found} variante sosite după pornire intră în „Altă sursă”");
        cx.notify();
    }
}
