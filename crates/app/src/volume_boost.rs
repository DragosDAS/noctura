//! Volum peste 100%, până la 150%: unele filme sunt mixate încet, iar difuzoarele
//! unui laptop nu ajung. mpv amplifică singur peste 100 (`volume-max` din
//! `player_mpv.rs`). Glisorul crește de la 100 la 150 px, iar 100% rămâne unde era,
//! cu un semn mic: partea de după el e amplificarea. Volumul ținut minte pentru
//! filmul următor nu trece de 100%, ca un film să nu pornească niciodată amplificat.
//! Fără GPUI, ca regulile să se poată testa (`player_volume.rs`, `player_sound.rs`).

/// 150%, ca fracțiune; tot volumul din aplicație e între 0 și 1 pentru 0–100%.
pub const MAX: f32 = 1.5;

/// Cât de aproape de 100% trebuie să ajungă glisorul ca să se oprească fix acolo:
/// altfel întoarcerea la volumul normal ar ieși 98% sau 103%.
const SNAP: f32 = 0.04;

/// Volumul ales de mouse la `fraction` din lungimea glisorului (0 = stânga).
pub fn slider_volume(fraction: f32) -> f32 {
    let volume = fraction.clamp(0., 1.) * MAX;
    match (volume - 1.).abs() < SNAP {
        true => 1.,
        false => volume,
    }
}

/// Cât din glisor e plin la `volume`.
pub fn slider_level(volume: f32) -> f32 {
    (volume / MAX).clamp(0., 1.)
}

/// Unde stă semnul de 100% pe glisor.
pub fn normal_mark() -> f32 {
    slider_level(1.)
}

/// Volumul nou, oprit între 0 și 150%.
pub fn limited(volume: f32) -> f32 {
    volume.clamp(0., MAX)
}

/// Ce ține minte aplicația pentru filmul următor: cel mult 100%.
pub fn remembered(volume: f32) -> f32 {
    volume.clamp(0., 1.)
}
