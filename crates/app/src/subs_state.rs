//! Ce știe playerul despre subtitrări: ce a sosit, ce piste are mpv, care se vede
//! și ce scrie mesajul din mijlocul ecranului. Fără mpv, ca regulile să se poată
//! testa; comenzile către mpv sunt în `player_subs.rs`.

use std::time::Instant;

use crate::lang::tr;
use crate::subs_fetch::{SubFile, SubOffer};
use crate::subs_lang::lang_key;

/// O pistă de subtitrare din mpv.
pub struct Track {
    /// Numele limbii, în limba aplicației („Română”).
    pub label: String,
    /// Codul limbii („ro”), ca la `lang_key`.
    pub key: String,
    /// Numărul pistei în mpv.
    pub sid: i64,
    /// Cât e mutată pista față de film, în zecimi de secundă (`subs_delay.rs`).
    pub delay: i32,
}

/// Ce subtitrări are filmul și care se vede.
#[derive(Default)]
pub struct Subs {
    /// Descărcate, dar încă neadăugate în mpv (filmul nu era deschis).
    pub waiting: Vec<SubFile>,
    /// Limbile găsite, dar nedescărcate încă; vezi `noctura_subs_more.rs`.
    pub more: Vec<SubOffer>,
    /// Limba aleasă din `more` care se descarcă acum.
    pub loading: Option<String>,
    pub tracks: Vec<Track>,
    /// Limba care pornește singură (`wanted_key` din `subs_pick.rs`).
    pub wanted: String,
    /// Limba aleasă de om în acest film; la ieșire devine `Prefs::subs_lang`,
    /// ca următorul film să pornească tot cu ea.
    pub chosen: Option<String>,
    /// Indexul din `tracks` care se vede; `None` = oprite.
    pub shown: Option<usize>,
    /// Când s-a schimbat alegerea, pentru mesajul din mijlocul ecranului.
    pub hud_at: Option<Instant>,
    /// Mesajul din mijloc arată decalajul, nu limba: tocmai a fost mutată pista.
    pub hud_delay: bool,
    /// Dacă subtitrările sunt urcate deasupra comenzilor; vezi `lift_subtitles`.
    pub lifted: bool,
    /// Pistele din fișierul filmului au fost citite (`player_mpv_inner_subs.rs`).
    pub inner_read: bool,
}

impl Subs {
    pub fn sid(&self) -> Option<i64> {
        let index = self.shown?;
        Some(self.tracks.get(index)?.sid)
    }

    /// Există deja o pistă în limba asta (din film sau descărcată).
    pub fn has(&self, key: &str) -> bool {
        self.tracks.iter().any(|track| track.key == key)
    }

    /// Din limbile de descărcat la cerere le scoate pe cele care sunt deja în meniu.
    pub fn drop_known_offers(&mut self) {
        let tracks = &self.tracks;
        self.more.retain(|offer| {
            !tracks
                .iter()
                .any(|t| t.key == lang_key(&offer.subtitle.lang))
        });
    }

    /// Doar subtitrarea în limba dorită pornește singură; alta ar acoperi filmul
    /// fără să fi cerut-o cineva.
    pub fn first_shown(&self) -> Option<usize> {
        for (index, track) in self.tracks.iter().enumerate() {
            if track.key == self.wanted {
                return Some(index);
            }
        }
        None
    }

    /// Alegerea omului (meniul sau tasta S). Limba se ține minte pentru filmele
    /// următoare; „Oprite” n-o șterge, ca o pauză să nu uite că omul vrea româna.
    pub fn choose(&mut self, shown: Option<usize>) {
        self.shown = shown;
        if let Some(track) = shown.and_then(|index| self.tracks.get(index)) {
            self.chosen = Some(track.key.clone());
        }
    }

    /// Ce scrie în mesajul din mijlocul ecranului.
    pub fn hud_text(&self) -> String {
        if self.tracks.is_empty() {
            return tr("Nu există subtitrări").to_string();
        }
        match self.shown.and_then(|index| self.tracks.get(index)) {
            Some(track) => track.label.clone(),
            None => tr("Subtitrări oprite").to_string(),
        }
    }
}

/// După „oprite” vine prima pistă, după ultima iar „oprite”.
pub fn next_shown(shown: Option<usize>, count: usize) -> Option<usize> {
    let next = match shown {
        None => 0,
        Some(index) => index + 1,
    };
    match next < count {
        true => Some(next),
        false => None,
    }
}
