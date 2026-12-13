//! HDR adevărat pe ecranele care îl au (EDR: MacBook Pro cu XDR, monitoare HDR pe
//! Mac). Fără asta, mpv coboară orice film HDR la SDR, deci pe un ecran XDR luminile
//! nu strălucesc. Pentru un film HDR10 sau HLG, mpv scrie aici imaginea în PQ, cu
//! primarele Display P3 (`target-trc`, `target-prim`), în cadre cu virgulă mobilă
//! (`player_gl_target.rs`), iar fereastra devine un strat EDR (patch-ul din
//! `patches/gpui`), unde luminile trec de albul SDR. Cât de sus poate ecranul
//! depinde de luminozitate și crește abia după ce cerem EDR, deci întrebăm din nou
//! la fiecare jumătate de secundă și îi spunem lui mpv (`target-peak`).

use std::time::{Duration, Instant};

use gpui::Window;

use crate::player_mpv::Video;
use crate::player_mpv_watch::HDR_VIDEO;

/// Câți niți din film ajung albul obișnuit al ecranului: 100, ca la Apple (TV,
/// QuickTime, Reference Mode pe XDR) și ca la masterizarea filmelor. Cu 203 (BT.2408,
/// din televiziune) filmele ieșeau de două ori mai întunecate decât în aplicațiile
/// Apple. Shaderul din GPUI împarte la aceeași valoare.
const SDR_WHITE: f32 = 100.;

/// La pornire, ecranul încă n-a urcat (spune 1.0): pornim de la cel mult atât,
/// apoi urmăm ce spune ecranul.
const FIRST_HEADROOM: f32 = 4.;

const EVERY: Duration = Duration::from_millis(500);

#[derive(Clone, Copy, Default)]
pub struct Hdr {
    /// Stratul e EDR, iar mpv scrie PQ în cadre cu virgulă mobilă.
    on: bool,
    /// Ultimul `target-peak` dat lui mpv, în niți.
    peak: f32,
    checked: Option<Instant>,
}

impl Video {
    /// La fiecare desen al filmului (`Video::frame`); lucrează cel mult o dată la
    /// `EVERY`. Pornește HDR când filmul e HDR și ecranul îl poate arăta.
    pub(crate) fn update_hdr(&self, window: &Window) {
        let mut hdr = self.hdr.get();
        let now = Instant::now();
        if hdr.checked.is_some_and(|at| now.duration_since(at) < EVERY) {
            return;
        }
        hdr.checked = Some(now);
        let (headroom, potential) = window.extended_dynamic_range_headroom();
        let wanted = self.watched(HDR_VIDEO) > 0. && potential > 1. && self.can_hdr();
        match (hdr.on, wanted) {
            (false, true) => hdr_on(self, &mut hdr, window, potential),
            (true, false) => hdr_off(self, &mut hdr, window),
            (true, true) => follow_screen(self, &mut hdr, headroom),
            (false, false) => {}
        }
        self.hdr.set(hdr);
    }

    /// La închiderea playerului: fereastra redevine un strat obișnuit.
    pub(crate) fn stop_hdr(&self, window: &Window) {
        let mut hdr = self.hdr.get();
        if hdr.on {
            hdr_off(self, &mut hdr, window);
            self.hdr.set(hdr);
        }
    }
}

/// Ordinea contează: întâi mpv trece pe PQ, abia apoi firul de randare pe cadre
/// cu virgulă mobilă. Invers, un cadru SDR citit ca PQ ar ieși orbitor de alb.
fn hdr_on(video: &Video, hdr: &mut Hdr, window: &Window, potential: f32) {
    window.set_extended_dynamic_range(true);
    hdr.peak = SDR_WHITE * potential.min(FIRST_HEADROOM);
    video.set("target-prim", "display-p3");
    video.set("target-trc", "pq");
    video.set("target-peak", &format!("{:.0}", hdr.peak));
    video.want_hdr(true);
    hdr.on = true;
    eprintln!(
        "noctura: HDR pe ecran (EDR), luminile până la {:.0} niți",
        hdr.peak
    );
}

/// Ordinea inversă față de `hdr_on`: un cadru PQ rămas în 8 biți iese doar șters.
fn hdr_off(video: &Video, hdr: &mut Hdr, window: &Window) {
    video.want_hdr(false);
    video.set("target-trc", "auto");
    video.set("target-prim", "auto");
    video.set("target-peak", "auto");
    window.set_extended_dynamic_range(false);
    hdr.on = false;
    eprintln!("noctura: HDR oprit");
}

/// Luminile până unde poate ecranul acum: mai sus, macOS le-ar tăia; mai jos,
/// filmul ar ieși mai stins decât poate. Ignorăm schimbările mici.
fn follow_screen(video: &Video, hdr: &mut Hdr, headroom: f32) {
    if headroom <= 1. {
        return;
    }
    let peak = SDR_WHITE * headroom;
    if (peak - hdr.peak).abs() / hdr.peak < 0.05 {
        return;
    }
    hdr.peak = peak;
    video.set("target-peak", &format!("{peak:.0}"));
    eprintln!("noctura: ecranul HDR poate acum {peak:.0} niți");
}
