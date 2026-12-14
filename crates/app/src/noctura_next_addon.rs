//! Episodul următor al unui serial de la add-on, pregătit pe la 90% din cel care
//! rulează (`noctura_next_prefetch.rs`). Înainte, la „Urmează” se întrebau abia
//! atunci add-on-urile, se pornea prima variantă și se aștepta lista de fișiere și
//! primii octeți. Acum variantele se cer dinainte, cea mai bună (`episode_pick.rs`,
//! `pick::rank`) se deschide în motor și se descarcă de la început, iar la final
//! `switch_episode` o dă playerului (`ready_episode.rs`). Un singur torrent: un
//! pachet de sezon e chiar cel deschis acum, căruia i se adaugă fișierul următor.
//! Unul care nu răspunde e înlocuit de următorul (`noctura_next_open.rs`).

use gpui::Context;

use crate::catalog::Item;
use crate::episode_pick::{favourite, prefetch_order};
use crate::episode_ref::EpisodeRef;
use crate::noctura::Noctura;
use crate::versions::Version;

/// Câte torente încercăm, pe rând, până răspunde unul. Ca în cursă (`RACERS`).
const TRIES: usize = 3;

impl Noctura {
    pub fn prefetch_addon_next(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(show) = &self.series.show else {
            return;
        };
        let Some(episode) = show.episodes().get(index) else {
            return;
        };
        // Un capitol cu fișierul lui are drumul din `noctura_next_prefetch.rs`.
        if episode.file.is_some() || episode.id.is_empty() {
            return;
        }
        let mut item = show.item.clone();
        item.episode = Some(EpisodeRef::of(episode));
        let (id, minutes) = (episode.id.clone(), episode.minutes);
        let askers = self.stream_askers("series", &id);
        let Some(receiver) = self.ask_streams(askers, "series".to_string(), id) else {
            return;
        };
        eprintln!("noctura: cer dinainte variantele episodului {index}");
        let visit = self.visit;
        cx.spawn(async move |noctura, cx| {
            let Ok(list) = receiver.await else {
                return;
            };
            let _ = noctura.update(cx, |noctura, cx| {
                noctura.next_versions(visit, index, item, minutes, list, cx)
            });
        })
        .detach();
    }

    /// Variantele episodului următor au sosit: le ținem pentru pornire și
    /// deschidem cel mai bun torrent.
    fn next_versions(
        &mut self,
        visit: usize,
        index: usize,
        item: Item,
        minutes: Option<u32>,
        list: Vec<Version>,
        cx: &mut Context<Self>,
    ) {
        let Some(player) = &self.player else {
            return;
        };
        if self.visit != visit || player.next.index != Some(index) {
            return;
        }
        let same = player
            .torrent
            .as_ref()
            .map(|opened| opened.info_hash.to_lowercase());
        let ranked = self.rank_versions(&list, minutes);
        let chosen = self.chosen_for_series(&item);
        let best = favourite(&list, &ranked, chosen.as_deref(), same.as_deref());
        let order = prefetch_order(best, &ranked, TRIES);
        eprintln!(
            "noctura: {} variante pentru episodul următor, încerc dinainte {} torente",
            list.len(),
            order.len()
        );
        if let Some(player) = &mut self.player {
            player.next.versions = list;
        }
        self.open_next(visit, index, item, order, cx);
    }
}
