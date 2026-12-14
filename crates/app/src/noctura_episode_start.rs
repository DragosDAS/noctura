//! Pornirea unui episod dintr-un add-on, după ce i-au sosit variantele. Ca la filme,
//! variantele se ordonează (`pick::rank`: calitatea preferată, seederii, vitezele
//! văzute) și primii torente buni intră în cursă (`noctura_race.rs`). Înainte pornea
//! prima variantă din listă, oricât de lentă sau de moartă. Alegerea omului și
//! pachetul de sezon deja pornit merg singure, fără cursă (`episode_pick.rs`), iar
//! un episod deschis dinainte (`noctura_next_addon.rs`) pornește direct cu torrentul lui.

use gpui::{Context, Window};

use crate::catalog::Item;
use crate::episode_pick::favourite;
use crate::history::source_of;
use crate::noctura::Noctura;
use crate::noctura_source_switch::SHOWN;
use crate::pick_group::Candidate;
use crate::ready_episode::ReadyEpisode;
use crate::versions::{Version, with_version};

impl Noctura {
    /// Pornește cea mai bună variantă a episodului `item`. `same` e infohash-ul
    /// episodului de dinainte. `false` dacă în listă nu e nimic de redat.
    pub fn start_episode(
        &mut self,
        item: Item,
        list: &[Version],
        minutes: Option<u32>,
        same: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let ranked = self.rank_versions(list, minutes);
        let chosen = self.chosen_for_series(&item);
        let (version, racers) = match favourite(list, &ranked, chosen.as_deref(), same) {
            Some(version) => (version, Vec::new()),
            None => match ranked.first() {
                Some(best) => (best.version.clone(), self.racers_of(&ranked)),
                // Ce nu trece de `rank` (de exemplu o limbă străină) tot e mai bun decât nimic.
                None => match list.iter().find(|version| version.playable()) {
                    Some(version) => (version.clone(), Vec::new()),
                    None => return false,
                },
            },
        };
        eprintln!(
            "noctura: episodul pornește cu [{}] {}, {} în cursă",
            version.addon,
            version.label,
            racers.len()
        );
        self.racers = racers;
        let episode = item.episode.clone();
        self.play(with_version(&item, &version, episode), window, cx);
        self.give_sources(&ranked);
        true
    }

    /// Episodul cu variantele cerute dinainte: cu torrentul gata, direct; altfel ca
    /// orice episod, doar fără să mai întrebe add-on-urile. `false` dacă n-are variante.
    pub fn start_ready(
        &mut self,
        item: Item,
        ready: ReadyEpisode,
        minutes: Option<u32>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some((version, opened)) = ready.warm else {
            if ready.versions.is_empty() {
                return false;
            }
            let same = ready.same.as_deref();
            return self.start_episode(item, &ready.versions, minutes, same, window, cx);
        };
        eprintln!(
            "noctura: episodul pornește cu torrentul deschis dinainte, [{}] {}",
            version.addon, version.label
        );
        self.racers.clear();
        self.handoff = Some(opened);
        let episode = item.episode.clone();
        self.play(with_version(&item, &version, episode), window, cx);
        // `load_addon_movie` l-a luat; dacă n-a ajuns acolo, torrentul nu rămâne deschis degeaba.
        if let (Some(opened), Some(engine)) = (self.handoff.take(), &self.torrents) {
            engine.release(&opened.info_hash);
        }
        let ranked = self.rank_versions(&ready.versions, minutes);
        self.give_sources(&ranked);
        true
    }

    /// „Altă sursă” din player, ca la filmele pornite din detalii.
    fn give_sources(&mut self, ranked: &[Candidate]) {
        let Some(player) = &mut self.player else {
            return;
        };
        let mut sources = Vec::new();
        for candidate in ranked.iter().take(SHOWN) {
            sources.push(candidate.version.clone());
        }
        player.sources = sources;
    }

    /// Cheia variantei alese de om pentru serial (`noctura_chosen.rs`), dacă e una.
    pub fn chosen_for_series(&self, item: &Item) -> Option<String> {
        let library = self.library.as_ref()?;
        match library.chosen_version(source_of(item), &item.id) {
            Ok(found) => found,
            Err(error) => {
                eprintln!("noctura: nu pot citi varianta aleasă: {error:#}");
                None
            }
        }
    }
}
