//! Subtitrările care vin în fișierul filmului (de obicei în .mkv), citite din
//! `track-list` al lui mpv. Le punem în meniu lângă cele descărcate, ca o limbă
//! pe care filmul o are deja să nu mai fie adusă o dată de la add-on-uri și să
//! apară de două ori.

use crate::lang::tr;
use crate::player_mpv::Video;
use crate::subs_lang::{lang_key, lang_label};
use crate::subs_state::Track;

impl Video {
    /// Pistele de subtitrare din film, câte una pe limbă. Sar cele „forced”: au doar
    /// replicile într-o limbă străină, nu tot filmul, deci n-ar fi o subtitrare întreagă.
    pub fn inner_subtitles(&self) -> Vec<Track> {
        let mut tracks: Vec<Track> = Vec::new();
        for index in 0..self.get_i64("track-list/count") {
            let field = |name: &str| format!("track-list/{index}/{name}");
            let is_sub = self.get_string(&field("type")).as_deref() == Some("sub");
            if !is_sub || self.get_flag(&field("external")) || self.get_flag(&field("forced")) {
                continue;
            }
            let mut lang = self.get_string(&field("lang")).unwrap_or_default();
            // „und” (nedefinită) e tot o pistă fără limbă.
            if lang == "und" {
                lang.clear();
            }
            let title = self.get_string(&field("title")).unwrap_or_default();
            let track = Track {
                label: label_of(&lang, &title),
                key: lang_key(&lang),
                sid: self.get_i64(&field("id")),
                delay: 0,
            };
            // Două piste în aceeași limbă (de exemplu una pentru surzi) ar arăta la fel în meniu.
            if !tracks.iter().any(|known| same(known, &track)) {
                tracks.push(track);
            }
        }
        tracks
    }
}

/// Fără limbă scrisă, pista se numește după titlul ei sau „Din film”.
fn label_of(lang: &str, title: &str) -> String {
    match (lang.is_empty(), title.is_empty()) {
        (false, _) => lang_label(lang),
        (true, false) => title.to_string(),
        (true, true) => tr("Din film").to_string(),
    }
}

/// Aceeași limbă sau, la piste fără limbă, același nume.
pub fn same(a: &Track, b: &Track) -> bool {
    match a.key.is_empty() || b.key.is_empty() {
        true => a.label == b.label,
        false => a.key == b.key,
    }
}
