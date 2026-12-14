//! Pornirea unui episod din fereastra serialului. Un capitol de pe archive.org are
//! fișierul lui în torrentul titlului; un episod dintr-un add-on are nevoie întâi
//! de variante, pe care le cerem add-on-urilor de stream-uri, apoi pornim prima
//! care se poate reda aici. Cât se caută, rândul episodului spune asta.

use gpui::{Context, Window};

use crate::catalog::Item;
use crate::episode_ref::EpisodeRef;
use crate::noctura::Noctura;
use crate::series_next::is_current;
use crate::start_log;
use crate::versions::{Version, with_version};

impl Noctura {
    /// Imaginea episodului pornit, pentru player cât se încarcă: fără ea fiecare
    /// episod arăta aceeași poză a serialului.
    pub fn still_of(&self, item: &Item) -> Option<String> {
        let show = self.series.show.as_ref()?;
        let current = item.episode.as_ref()?;
        if show.item.id != item.id {
            return None;
        }
        for episode in show.episodes() {
            if is_current(current, episode) {
                return episode.thumbnail.clone();
            }
        }
        None
    }

    /// `index` e poziția episodului în lista serialului deschis.
    pub fn play_episode(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        start_log::start(&format!("pornesc episodul {index}"));
        let Some(show) = &mut self.series.show else {
            return;
        };
        let Some(episode) = show.episodes().get(index) else {
            return;
        };
        let mut item = show.item.clone();
        item.episode = Some(EpisodeRef::of(episode));
        if let Some(file) = &episode.file {
            item.file = Some(file.clone().into());
            item.stream = None;
            self.play(item, window, cx);
            return;
        }
        let id = episode.id.clone();
        show.missing = None;
        let askers = self.stream_askers("series", &id);
        let Some(receiver) = self.ask_streams(askers, "series".to_string(), id) else {
            self.episode_missing(index, cx);
            return;
        };
        if let Some(show) = &mut self.series.show {
            show.asking = Some(index);
        }
        cx.notify();
        let visit = self.visit;
        cx.spawn_in(window, async move |noctura, cx| {
            let Ok(list) = receiver.await else {
                return;
            };
            let _ = noctura.update_in(cx, |noctura, window, cx| {
                noctura.episode_versions(visit, index, item, list, window, cx)
            });
        })
        .detach();
    }

    /// Variantele au sosit: pornește prima bună, dacă fereastra e tot deschisă.
    fn episode_versions(
        &mut self,
        visit: usize,
        index: usize,
        item: Item,
        list: Vec<Version>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let asked = self.series.show.as_ref().and_then(|show| show.asking);
        if self.visit != visit || asked != Some(index) {
            return;
        }
        if let Some(show) = &mut self.series.show {
            show.asking = None;
        }
        start_log::log(&format!("{} variante pentru episodul {index}", list.len()));
        let Some(version) = list.iter().find(|version| version.playable()) else {
            self.episode_missing(index, cx);
            return;
        };
        let episode = item.episode.clone();
        let chosen = with_version(&item, version, episode);
        self.play(chosen, window, cx);
    }

    fn episode_missing(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(show) = &mut self.series.show {
            show.asking = None;
            show.missing = Some(index);
        }
        cx.notify();
    }
}
