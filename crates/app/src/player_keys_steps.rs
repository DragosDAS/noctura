//! Ce fac tastele în plus (`player_keys_more.rs`) dincolo de salturi: cadrul
//! următor sau cel dinainte, viteza următoare și pista audio următoare. Viteza și
//! pista se spun în mijlocul ecranului (`player_flash.rs`), ca la volum.

use crate::player::PlayerState;
use crate::player_mpv_audio::audio_label;
use crate::player_speed::{SPEEDS, speed_label};

impl PlayerState {
    /// Un cadru, doar pe pauză: în timpul filmului n-ar avea ce să arate.
    pub fn step_frame(&mut self, forward: bool) {
        if self.playing {
            return;
        }
        if let Some(video) = &self.video {
            video.step_frame(forward);
        }
    }

    /// „]” trece la viteza următoare din panou, „[” la cea dinainte.
    pub fn step_speed(&mut self, faster: bool) {
        let speed = next_speed(self.speed, faster);
        self.set_speed(speed);
        self.flash("player-speed", speed_label(speed));
    }

    /// A: pista audio de după cea de acum, apoi iar prima.
    pub fn next_audio(&mut self) {
        let Some(video) = &self.video else {
            return;
        };
        let tracks = video.audio_tracks();
        let mut selected = None;
        for (index, track) in tracks.iter().enumerate() {
            if track.selected {
                selected = Some(index);
            }
        }
        let Some(next) = next_track(selected, tracks.len()) else {
            return;
        };
        video.choose_audio(tracks[next].id);
        self.flash("player-volume", audio_label(&tracks[next], next));
    }
}

/// Viteza de lângă `current` din `SPEEDS`; la capete rămâne pe loc.
pub fn next_speed(current: f64, faster: bool) -> f64 {
    let mut next = current;
    for speed in SPEEDS {
        let wanted = match faster {
            true => speed > current + 0.001 && (next == current || speed < next),
            false => speed < current - 0.001 && (next == current || speed > next),
        };
        if wanted {
            next = speed;
        }
    }
    next
}

/// Poziția pistei de după cea aleasă; fără nicio pistă aleasă, prima.
pub fn next_track(selected: Option<usize>, count: usize) -> Option<usize> {
    if count == 0 {
        return None;
    }
    match selected {
        Some(index) => Some((index + 1) % count),
        None => Some(0),
    }
}
