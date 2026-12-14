//! Ce face un click pe film, după câte click-uri au venit la rând. Unul pune pauză
//! sau pornește filmul, al doilea, imediat după, trece pe tot ecranul sau iese, ca în
//! QuickTime, IINA sau VLC. Ca filmul să nu se oprească o clipă la un dublu-click,
//! pauza primului click așteaptă puțin (`WAIT`): dacă vine al doilea, nu mai are loc.
//! Așteptăm mai puțin decât un dublu-click al sistemului (0,5 s pe Mac și Windows),
//! ca pauza să nu pară întârziată; un dublu-click mai lent găsește pauza pusă deja și
//! o anulează, cum făceam la început pentru orice dublu-click.

use std::time::{Duration, Instant};

use gpui::Context;

use crate::noctura::Noctura;

/// Cât așteaptă pauza unui click, în caz că vine al doilea.
pub const WAIT: Duration = Duration::from_millis(300);

#[derive(Debug, PartialEq)]
pub enum Tap {
    /// Pauză sau pornire, după `WAIT`.
    Play,
    /// Ecran complet, fără pauza primului click.
    FullScreen,
    /// Al treilea click la rând și următoarele: nimic, ca să nu clipească filmul.
    Nothing,
}

pub fn tap(count: usize) -> Tap {
    match count {
        0 | 1 => Tap::Play,
        2 => Tap::FullScreen,
        _ => Tap::Nothing,
    }
}

/// Click pe film a cărui pauză încă așteaptă un eventual al doilea click.
#[derive(Default)]
pub struct PendingTap {
    at: Option<Instant>,
}

impl PendingTap {
    /// Primul click: ține minte când a venit.
    pub fn hold(&mut self) -> Instant {
        let at = Instant::now();
        self.at = Some(at);
        at
    }

    /// După `WAIT`: `true` dacă acum e momentul pauzei, adică acel click n-a devenit
    /// între timp dublu-click și nici n-a venit altul după el.
    pub fn due(&mut self, at: Instant) -> bool {
        if self.at != Some(at) {
            return false;
        }
        self.at = None;
        true
    }

    /// Al doilea click: pauza care așteaptă nu mai vine. `true` dacă apucase să vină
    /// (dublu-click mai lent decât `WAIT`) și trebuie desfăcută.
    pub fn cancel(&mut self) -> bool {
        self.at.take().is_none()
    }
}

/// Pune pauza primului click după `WAIT`, dacă între timp n-a venit al doilea.
pub fn wait_for_second_click(at: Instant, cx: &mut Context<Noctura>) {
    cx.spawn(async move |noctura, cx| {
        cx.background_executor().timer(WAIT).await;
        let _ = noctura.update(cx, |noctura, cx| {
            let Some(player) = &mut noctura.player else {
                return;
            };
            if player.tap.due(at) {
                player.toggle_play();
                cx.notify();
            }
        });
    })
    .detach();
}
