//! Tastele în plus din player, ca pe YouTube și în VLC: 0–9 sar la 0–90% din film,
//! J și L cu 10 s înapoi și înainte, K pauză, „,” și „.” un cadru înapoi și înainte
//! cât filmul stă pe pauză, „[” și „]” viteza, A pista audio următoare. Merg doar
//! fără ⌘, Ctrl sau Option: ⌘1–5 și ⌘[ sunt scurtăturile aplicației, iar pe unele
//! tastaturi „[” se scrie cu Option și ar ajunge aici ca o cifră.

use gpui::Keystroke;

use crate::player::PlayerState;

/// `true` dacă tasta era una de-a noastre; altfel `player_screen.rs` merge mai departe.
pub fn more_keys(player: &mut PlayerState, keystroke: &Keystroke) -> bool {
    let held = &keystroke.modifiers;
    if held.platform || held.control || held.alt {
        return false;
    }
    let key = keystroke.key.as_str();
    if let Some(fraction) = digit_fraction(key) {
        player.seek_fraction(fraction);
        return true;
    }
    match key {
        "j" => player.skip(-10.),
        "l" => player.skip(10.),
        "k" => player.toggle_play(),
        "," => player.step_frame(false),
        "." => player.step_frame(true),
        "[" => player.step_speed(false),
        "]" => player.step_speed(true),
        "a" => player.next_audio(),
        _ => return false,
    }
    true
}

/// „0” … „9”: unde sare filmul, ca fracțiune; `None` pentru orice altă tastă.
pub fn digit_fraction(key: &str) -> Option<f32> {
    let mut chars = key.chars();
    let digit = chars.next()?.to_digit(10)?;
    match chars.next() {
        Some(_) => None,
        None => Some(digit as f32 / 10.),
    }
}
