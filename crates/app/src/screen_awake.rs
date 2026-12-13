//! Ecranul rămâne aprins cât rulează un film, ca la orice player: altfel sistemul îl
//! stinge după câteva minute fără mouse și tastatură (la mulți, chiar în mijlocul
//! filmului). mpv nu face asta aici: oprirea stingerii ține de fereastra lui, iar
//! noi îl folosim fără fereastră (`vo=libmpv`, `player_mpv.rs`). Pe pauză, la final
//! și la ieșirea din player, ecranul se poate stinge din nou, ca înainte.

use crate::player::PlayerState;

#[cfg(target_os = "macos")]
use crate::screen_awake_mac::{Hold, hold};
#[cfg(windows)]
use crate::screen_awake_windows::{Hold, hold};

/// Pe Linux ar trebui portalul `org.freedesktop.portal.Inhibit`; deocamdată
/// ecranul se poartă acolo ca înainte.
#[cfg(not(any(target_os = "macos", windows)))]
pub struct Hold;

#[cfg(not(any(target_os = "macos", windows)))]
fn hold() -> Option<Hold> {
    None
}

/// Ține minte ce s-a cerut ultima dată, ca sistemul să fie întrebat doar la o
/// schimbare, nu la fiecare cadru, și să nu reîncercăm la nesfârșit dacă refuză.
#[derive(Default)]
pub struct Awake {
    wanted: bool,
    hold: Option<Hold>,
}

impl Awake {
    fn set(&mut self, wanted: bool) {
        if wanted == self.wanted {
            return;
        }
        self.wanted = wanted;
        // Când `hold` devine `None`, sistemul e anunțat că ecranul se poate stinge.
        self.hold = match wanted {
            true => hold(),
            false => None,
        };
    }
}

impl PlayerState {
    /// La fiecare desenare a playerului (`player_screen.rs`): aprins cât merge filmul.
    pub fn keep_screen_awake(&mut self) {
        let wanted = self.playing && self.video.is_some() && self.notice.is_none();
        self.awake.set(wanted);
    }
}
