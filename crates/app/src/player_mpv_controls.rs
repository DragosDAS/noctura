//! Comenzile simple ale playerului: pornește, pauză, sunet, salt și ce citim
//! înapoi (poziția, durata, cât s-a descărcat). Separat de `player_mpv.rs`, care
//! pornește mpv și aduce cadrele. Ce citim vine din `player_mpv_watch.rs`.

use crate::player_mpv::Video;
use crate::player_mpv_watch::*;

impl Video {
    pub fn play(&self) {
        self.set("pause", "no");
    }

    pub fn pause(&self) {
        self.set("pause", "yes");
    }

    pub fn set_muted(&self, muted: bool) {
        self.set("mute", if muted { "yes" } else { "no" });
    }

    /// Volumul, între 0 și 1; mpv îl vrea între 0 și 100.
    pub fn set_volume(&self, volume: f32) {
        self.set("volume", &format!("{:.0}", volume * 100.));
    }

    /// 1 e viteza normală; mpv păstrează tonul vocilor.
    pub fn set_speed(&self, speed: f64) {
        self.set("speed", &format!("{speed:.2}"));
    }

    pub fn seek(&self, seconds: f64) {
        self.command(&["seek", &format!("{seconds:.2}"), "absolute"]);
    }

    /// Un cadru înainte sau înapoi; mpv rămâne pe pauză după el.
    pub fn step_frame(&self, forward: bool) {
        match forward {
            true => self.command(&["frame-step"]),
            false => self.command(&["frame-back-step"]),
        }
    }

    pub fn position(&self) -> f64 {
        self.watched(TIME_POS)
    }

    /// Durata în secunde; 0 cât timp mpv încă n-a citit începutul fișierului.
    pub fn duration(&self) -> f64 {
        self.watched(DURATION)
    }

    /// Înălțimea imaginii în pixeli (1080 la un film 1080p); 0 până se citește filmul.
    pub fn height(&self) -> i64 {
        self.watched(HEIGHT) as i64
    }

    /// Lățimea imaginii; un film 1080p tăiat pentru ecran lat are 1920×804.
    pub fn width(&self) -> i64 {
        self.watched(WIDTH) as i64
    }

    /// Ce s-a descărcat în fața redării, ca o singură porțiune (început, sfârșit).
    pub fn buffered(&self) -> Vec<(f64, f64)> {
        let now = self.position();
        let cached = self.watched(CACHE_TIME);
        match cached > now {
            true => vec![(now, cached)],
            false => Vec::new(),
        }
    }

    /// Cât din cache-ul cerut s-a umplut, 0–100, cât redarea stă după o bucată.
    pub fn cache_percent(&self) -> f32 {
        self.watched(CACHE_STATE) as f32
    }

    /// mpv așteaptă: n-are încă fișierul (torrentul se pregătește), îl deschide,
    /// sare la altă poziție sau așteaptă să se descarce bucata de redat.
    pub fn waiting(&self) -> bool {
        self.watched(IDLE) != 0.
            || self.duration() <= 0.
            || self.watched(SEEKING) != 0.
            || self.watched(BUFFERING) != 0.
    }
}
