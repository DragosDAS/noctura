//! Pornirea unui episod din fereastra serialului. Un capitol de pe archive.org are
//! fișierul lui în torrentul titlului; un episod dintr-un add-on are nevoie întâi
//! de variante, pe care le cerem add-on-urilor de stream-uri (dacă nu le avem deja
//! de dinainte, `ready_episode.rs`), apoi pornește cea mai bună, ca la filme
//! (`noctura_episode_start.rs`). Cât se caută, rândul episodului spune asta.

use gpui::{Context, Window};

use crate::catalog::Item;
use crate::episode_ref::EpisodeRef;
use crate::noctura::Noctura;
use crate::series_next::is_current;
use crate::versions::Version;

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
        let minutes = episode.minutes;
        show.missing = None;
        // Lăsat de `switch_episode`, doar pentru acest episod.
        let ready = self
            .ready_episode
            .take()
            .filter(|ready| ready.index == index);
        let same = ready.as_ref().and_then(|ready| ready.same.clone());
        if let Some(ready) = ready
            && self.start_ready(item.clone(), ready, minutes, window, cx)
        {
            return;
        }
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
        let asked = Asked {
            visit,
            index,
            minutes,
            same,
        };
        cx.spawn_in(window, async move |noctura, cx| {
            let Ok(list) = receiver.await else {
                return;
            };
            let _ = noctura.update_in(cx, |noctura, window, cx| {
                noctura.episode_versions(asked, item, list, window, cx)
            });
        })
        .detach();
    }

    /// Variantele au sosit: pornește cea mai bună, dacă fereastra e tot deschisă.
    fn episode_versions(
        &mut self,
        asked: Asked,
        item: Item,
        list: Vec<Version>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let index = asked.index;
        let waiting = self.series.show.as_ref().and_then(|show| show.asking);
        if self.visit != asked.visit || waiting != Some(index) {
            return;
        }
        if let Some(show) = &mut self.series.show {
            show.asking = None;
        }
        eprintln!("noctura: {} variante pentru episodul {index}", list.len());
        let same = asked.same.as_deref();
        if !self.start_episode(item, &list, asked.minutes, same, window, cx) {
            self.episode_missing(index, cx);
        }
    }

    fn episode_missing(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(show) = &mut self.series.show {
            show.asking = None;
            show.missing = Some(index);
        }
        cx.notify();
    }
}

/// Ce trebuie ținut minte cât add-on-urile caută variantele episodului.
struct Asked {
    visit: usize,
    index: usize,
    minutes: Option<u32>,
    /// Infohash-ul episodului de dinainte (`episode_pick.rs`).
    same: Option<String>,
}
