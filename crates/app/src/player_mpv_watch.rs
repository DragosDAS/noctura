//! Ce citim des din mpv (poziția, durata, dacă așteaptă, mărimea imaginii) vine
//! prin evenimente, nu prin `mpv_get_property`. Citirea directă așteaptă după
//! lacătul mpv, pe care el îl ține cât deschide fișierul: cu un torrent lent,
//! fereastra stătea blocată câteva secunde chiar înainte să pornească filmul.
//! Valorile din evenimente le pregătește firul mpv; noi doar le luăm din coadă.

use std::ffi::{CStr, c_char, c_int};

use crate::player_mpv::Video;
use crate::player_mpv_chapters::CHAPTER_LIST;
use crate::player_mpv_ffi::*;
use crate::start_log;

/// Locul fiecărei proprietăți în `Values`, în ordinea din `WATCHED`.
pub const TIME_POS: usize = 0;
pub const DURATION: usize = 1;
pub const CACHE_TIME: usize = 2;
pub const IDLE: usize = 3;
pub const SEEKING: usize = 4;
pub const BUFFERING: usize = 5;
pub const DWIDTH: usize = 6;
pub const DHEIGHT: usize = 7;
pub const WIDTH: usize = 8;
pub const HEIGHT: usize = 9;
pub const CACHE_STATE: usize = 10;
pub const HDR_VIDEO: usize = 11;

const WATCHED: [(&CStr, c_int); 12] = [
    (c"time-pos", FORMAT_DOUBLE),
    (c"duration", FORMAT_DOUBLE),
    (c"demuxer-cache-time", FORMAT_DOUBLE),
    (c"idle-active", FORMAT_FLAG),
    (c"seeking", FORMAT_FLAG),
    (c"paused-for-cache", FORMAT_FLAG),
    (c"dwidth", FORMAT_INT64),
    (c"dheight", FORMAT_INT64),
    (c"width", FORMAT_INT64),
    (c"height", FORMAT_INT64),
    // Cât din cache-ul cerut s-a umplut, 0–100, cât redarea stă după o bucată.
    (c"cache-buffering-state", FORMAT_INT64),
    // Curba filmului: „pq” (HDR10, Dolby Vision cu HDR10) sau „hlg” înseamnă HDR
    // (`player_hdr.rs`). Singurul text urmărit; devine 1 pentru HDR, altfel 0.
    (c"video-params/gamma", FORMAT_STRING),
];

/// Toate valorile ca numere: da/nu devine 1 sau 0. Lipsa unei proprietăți
/// (de exemplu durata, înainte să se deschidă filmul) e tot 0.
pub type Values = [f64; WATCHED.len()];

/// Evenimentele mpv pe care le scriem în jurnal (`mpv_event_id` din client.h).
const FILE_LOADED: c_int = 8;
const PLAYBACK_RESTART: c_int = 21;

/// SAFETY: `mpv` e un player inițializat.
pub unsafe fn watch_all(mpv: *mut MpvHandle) {
    for (index, (name, format)) in WATCHED.iter().enumerate() {
        unsafe { mpv_observe_property(mpv, index as u64, name.as_ptr(), *format) };
    }
}

impl Video {
    /// Ultima valoare a proprietății `index`, după ce luăm ce e nou în coadă.
    pub(crate) fn watched(&self, index: usize) -> f64 {
        self.take_events();
        self.watched.get()[index]
    }

    pub(crate) fn take_events(&self) {
        loop {
            // SAFETY: cu timeout 0 funcția nu așteaptă; evenimentul e valid până la următorul apel.
            let event = unsafe { &*mpv_wait_event(self.mpv, 0.) };
            // În jurnal, ca o pornire lentă să arate cât a stat mpv după ce a primit adresa.
            match event.event_id {
                0 => return,
                FILE_LOADED => {
                    start_log::log("mpv a deschis filmul");
                    self.avoid_commentary();
                }
                PLAYBACK_RESTART => start_log::log("mpv redă"),
                EVENT_PROPERTY_CHANGE => self.note_change(event),
                _ => {}
            }
        }
    }

    fn note_change(&self, event: &MpvEvent) {
        if event.data.is_null() {
            return;
        }
        // SAFETY: la PROPERTY_CHANGE, `data` arată spre un `mpv_event_property`.
        let property = unsafe { &*(event.data as *const MpvEventProperty) };
        if event.reply_userdata == CHAPTER_LIST {
            return self.note_chapters(property);
        }
        let index = event.reply_userdata as usize;
        if index >= WATCHED.len() {
            return;
        }
        // SAFETY: valoarea are tipul cerut la `watch_all`.
        let value = unsafe { read_value(property) };
        let mut values = self.watched.get();
        values[index] = value;
        self.watched.set(values);
    }
}

/// SAFETY: `data` e nul sau arată spre o valoare de tipul spus de `format`.
unsafe fn read_value(property: &MpvEventProperty) -> f64 {
    if property.data.is_null() {
        return 0.;
    }
    unsafe {
        match property.format {
            FORMAT_DOUBLE => *(property.data as *const f64),
            FORMAT_FLAG => f64::from(*(property.data as *const c_int)),
            FORMAT_INT64 => *(property.data as *const i64) as f64,
            FORMAT_STRING => hdr_curve(*(property.data as *const *const c_char)),
            _ => 0.,
        }
    }
}

/// 1 dacă `video-params/gamma` e o curbă HDR, altfel 0.
/// SAFETY: `text` e nul sau un șir C valid, cum îl dă mpv.
unsafe fn hdr_curve(text: *const c_char) -> f64 {
    if text.is_null() {
        return 0.;
    }
    match unsafe { CStr::from_ptr(text) }.to_bytes() {
        b"pq" | b"hlg" => 1.,
        _ => 0.,
    }
}
