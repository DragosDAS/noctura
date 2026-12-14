//! Episodul de după cel pornit, în lista serialului: pentru cardul „Urmează” din
//! player. Specialele (sezonul 0) stau la sfârșit și nu urmează după sezoane.
//! După ultimul episod nu mai urmează nimic: atunci playerul arată outro-ul.
//! Tot aici, episodul dinainte, pentru „Episodul anterior”.

use crate::episode_ref::EpisodeRef;
use crate::series_show::Show;
use crate::title_meta::Episode;

impl Show {
    /// Indexul în `episodes()`; `None` la ultimul episod sau dacă nu-l găsim.
    pub fn next_index(&self, current: &EpisodeRef) -> Option<usize> {
        let episodes = self.episodes();
        for (index, episode) in episodes.iter().enumerate() {
            if !is_current(current, episode) {
                continue;
            }
            let next = episodes.get(index + 1)?;
            if next.season == 0 && episode.season != 0 {
                return None;
            }
            return Some(index + 1);
        }
        None
    }

    /// Indexul episodului dinainte; `None` la primul episod sau dacă nu-l găsim. Ca la
    /// cel următor, nu trecem între specialele de la sfârșit și sezoanele obișnuite.
    pub fn previous_index(&self, current: &EpisodeRef) -> Option<usize> {
        let episodes = self.episodes();
        for (index, episode) in episodes.iter().enumerate() {
            if !is_current(current, episode) {
                continue;
            }
            let before = index.checked_sub(1)?;
            let special = episode.season == 0;
            if (episodes[before].season == 0) != special {
                return None;
            }
            return Some(before);
        }
        None
    }

    /// Episodul pornit e ultimul din serial; specialele nu încheie serialul. La un serial
    /// încă neîncărcat, `false`: nu-l anunțăm terminat din greșeală.
    pub fn is_last(&self, current: &EpisodeRef) -> bool {
        let episodes = self.episodes();
        for (index, episode) in episodes.iter().enumerate() {
            if !is_current(current, episode) {
                continue;
            }
            return match episodes.get(index + 1) {
                None => episode.season != 0,
                Some(next) => next.season == 0 && episode.season != 0,
            };
        }
        false
    }
}

/// Un capitol (fără sezon) e doar printre cele cu fișier, ca în `EpisodeRef::of`.
pub fn is_current(current: &EpisodeRef, episode: &Episode) -> bool {
    let same_season = match current.season {
        Some(season) => season == episode.season,
        None => episode.file.is_some(),
    };
    same_season && current.number == episode.number
}
