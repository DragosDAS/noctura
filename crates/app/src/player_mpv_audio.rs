//! Pistele audio ale filmului, citite din `track-list` al lui mpv, și alegerea
//! uneia de mână. mpv alege singur la pornire după `alang` (engleza, apoi limba
//! aplicației), dar uneori un fișier are dublajul pus primul sau etichetat greșit.

use std::ffi::{CStr, c_char, c_void};
use std::ptr;

use crate::audio_commentary::better_track;
use crate::audio_delay::mpv_seconds;
use crate::lang::{current, tr};
use crate::lang_audio::audio_codes;
use crate::player_mpv::Video;
use crate::player_mpv_ffi::*;
use crate::player_mpv_props::c_string;
use crate::subs_lang::lang_label;

pub struct AudioTrack {
    /// Numărul pistei la mpv, cel dat lui `aid`.
    pub id: i64,
    pub lang: String,
    pub title: String,
    pub selected: bool,
}

impl Video {
    /// Doar pistele audio; subtitrările și imaginea sunt în aceeași listă.
    /// Citim câmp cu câmp, ca să nu despachetăm JSON-ul întregii liste.
    pub fn audio_tracks(&self) -> Vec<AudioTrack> {
        let mut tracks = Vec::new();
        for index in 0..self.get_i64("track-list/count") {
            let field = |name: &str| format!("track-list/{index}/{name}");
            if self.get_string(&field("type")).as_deref() != Some("audio") {
                continue;
            }
            tracks.push(AudioTrack {
                id: self.get_i64(&field("id")),
                lang: self.get_string(&field("lang")).unwrap_or_default(),
                title: self.get_string(&field("title")).unwrap_or_default(),
                selected: self.get_flag(&field("selected")),
            });
        }
        tracks
    }

    pub fn choose_audio(&self, id: i64) {
        self.set("aid", &id.to_string());
    }

    /// Decalajul sunetului, în milisecunde; mpv îl vrea în secunde, pozitiv când
    /// sunetul trebuie să vină mai târziu (`audio_delay.rs`).
    pub fn delay_audio(&self, ms: i32) {
        self.set("audio-delay", &mpv_seconds(ms));
    }

    /// Dacă mpv a pornit pe o pistă cu comentariu, trece pe sunetul filmului
    /// (`audio_commentary.rs`). Se cheamă o dată, când filmul s-a deschis.
    pub(crate) fn avoid_commentary(&self) {
        let codes = audio_codes(current());
        if let Some(id) = better_track(&self.audio_tracks(), codes) {
            eprintln!("noctura: pista audio aleasă era un comentariu; trec pe pista {id}");
            self.choose_audio(id);
        }
    }

    /// O proprietate text; `None` dacă nu există (de exemplu, o pistă fără limbă).
    pub(crate) fn get_string(&self, name: &str) -> Option<String> {
        let name = c_string(name);
        let mut value: *mut c_char = ptr::null_mut();
        let out: *mut c_void = ptr::from_mut(&mut value).cast();
        // SAFETY: `out` arată spre un `char*`, cum cere `FORMAT_STRING`.
        let code = unsafe { mpv_get_property(self.mpv, name.as_ptr(), FORMAT_STRING, out) };
        if code < 0 || value.is_null() {
            return None;
        }
        // SAFETY: mpv a dat un șir C valid, pe care trebuie să-l eliberăm noi.
        let text = unsafe { CStr::from_ptr(value) }
            .to_string_lossy()
            .into_owned();
        unsafe { mpv_free(value.cast()) };
        Some(text)
    }
}

/// „Engleză · Surround 5.1”: limba, apoi titlul dat de cine a făcut fișierul.
/// Fără niciuna, „Pista 2”, după poziția din listă.
pub fn audio_label(track: &AudioTrack, position: usize) -> String {
    let mut parts = Vec::new();
    if !track.lang.is_empty() {
        parts.push(lang_label(&track.lang));
    }
    if !track.title.is_empty() {
        parts.push(track.title.clone());
    }
    match parts.is_empty() {
        true => tr("Pista {}").replace("{}", &(position + 1).to_string()),
        false => parts.join(" · "),
    }
}
