//! Partea motorului care ține de rețea, pentru aplicație: starea protecției (pentru
//! semnul din player) și oprirea motorului, ca aplicația să-l pornească din nou pe
//! alt drum (alt mod ales în Setări, sau VPN-ul revenit după o cădere).

use std::num::NonZeroU32;

use crate::engine::Engine;
use crate::guard::{Guard, Protection, Unprotected};
use crate::health::interface_up;
use crate::network::{Network, Route};
use crate::watch::watch;

impl Engine {
    pub fn protection(&self) -> Protection {
        self.shared.guard.get()
    }

    /// Oprește tot: torente, seed, serverul local. Nu așteaptă task-urile: altfel o
    /// scriere lentă pe disc ar ține fereastra pe loc.
    pub fn stop(self) {
        let Engine { runtime, shared } = self;
        drop(shared);
        runtime.shutdown_background();
    }

    /// Limitează toată descărcarea la `bytes_per_s` (0 = fără limită). Doar pentru
    /// măsurători (`examples/race.rs`): așa se vede o legătură lentă, la care cursa
    /// durează mai mult, fără alt program și fără drepturi de administrator.
    pub fn limit_download(&self, bytes_per_s: u32) {
        let limit = NonZeroU32::new(bytes_per_s);
        self.shared.session.ratelimits.set_download_bps(limit);
    }

    pub(crate) fn watch(&self, network: &Network) {
        if network.route == Route::Direct {
            return;
        }
        let route = network.route.clone();
        self.runtime.spawn(watch(self.shared.clone(), route));
    }
}

/// Starea de la pornire. Cu VPN cerem interfața chiar acum: librqbit nu poate lega
/// sesiunea de o interfață care lipsește, iar fără legare torentele ar pleca direct.
/// Proxy-ul îl verifică abia bucla din `watch.rs`, ca pornirea să nu aștepte rețeaua.
pub fn first_guard(network: &Network) -> anyhow::Result<Guard> {
    let enforce = network.kill_switch;
    match &network.route {
        Route::Direct => Ok(Guard::new(Protection::Direct, false)),
        Route::Interface(name) => match interface_up(name) {
            true => Ok(Guard::new(Protection::Protected, enforce)),
            false => Err(Unprotected.into()),
        },
        // Kill switch-ul nu oprește nimic cu proxy: librqbit nu ocolește un proxy căzut.
        Route::Socks5(_) => Ok(Guard::new(Protection::Down, false)),
    }
}
