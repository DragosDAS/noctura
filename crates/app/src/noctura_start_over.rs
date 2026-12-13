//! „De la început” în fereastra de detalii și în cea a serialului: titlul sau
//! episodul pornește de la 0, nu de unde ai rămas. Drumul spre player rămâne cel de la
//! „Redă” (variante, surse, subtitrări); doar poziția de start se schimbă, prin
//! `start_from`, ca după „Altă sursă”. Până se deschide playerul (la un add-on, după
//! ce sosesc sursele), cererea stă aici, cu titlul și episodul ei, ca să nu atingă
//! alt film pornit între timp. Poziția salvată urmează apoi redarea nouă.

use gpui::{Context, SharedString, Window};

use crate::catalog::Item;
use crate::episode_ref::EpisodeRef;
use crate::noctura::Noctura;

/// Titlul și episodul pentru care s-a cerut „De la început”.
#[derive(Clone, Debug, PartialEq)]
pub struct StartOver {
    pub id: SharedString,
    pub episode: Option<EpisodeRef>,
}

/// `true` dacă cererea e chiar pentru titlul care se deschide acum. Din detalii
/// cererea n-are episod, deci merge pentru orice capitol ales acolo.
pub fn applies(asked: Option<StartOver>, item: &Item) -> bool {
    let Some(asked) = asked else {
        return false;
    };
    if asked.id != item.id {
        return false;
    }
    match &asked.episode {
        Some(episode) => item.episode.as_ref() == Some(episode),
        None => true,
    }
}

/// Merită butonul doar dacă reluarea chiar ar sări undeva: un titlu început și
/// nevăzut până la capăt (unul văzut pornește oricum de la 0, `history::start_at`).
pub fn worth_starting_over(position_s: f64, finished: bool) -> bool {
    !finished && position_s >= 1.
}

impl Noctura {
    /// Filmul din fereastra de detalii, de la 0.
    pub fn play_details_from_start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(state) = &self.details else {
            return;
        };
        self.start_over = Some(StartOver {
            id: state.details.item.id.clone(),
            episode: None,
        });
        self.play_details(window, cx);
    }

    /// Episodul `index` al serialului deschis, de la 0.
    pub fn play_episode_from_start(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(show) = &self.series.show else {
            return;
        };
        let Some(episode) = show.episodes().get(index) else {
            return;
        };
        self.start_over = Some(StartOver {
            id: show.item.id.clone(),
            episode: Some(EpisodeRef::of(episode)),
        });
        self.play_episode(index, window, cx);
    }
}
