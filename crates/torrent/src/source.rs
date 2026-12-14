//! De unde citim filmul la o cerere a playerului: din torrent (bucățile vin de la
//! peers și rămân pe disc) sau din sursa web a torrentului, când niciun peer nu e
//! conectat. Torrentul rămâne pornit și în al doilea caz, ca la un salt ulterior
//! să poată prelua el, dacă între timp a găsit peers.
//!
//! Filmul nu mai așteaptă peers înainte să pornească. Așteptam până la 5 secunde,
//! ca prima cerere a playerului să meargă la torrent dacă avea peers: mpv citește
//! filmul dintr-o singură cerere până la primul salt, deci sursa ei rămânea. Dar
//! titlurile de pe Internet Archive au rar peers, iar așteptarea întârzia degeaba
//! aproape fiecare pornire. Acum prima cerere merge la sursa web; torrentul se
//! descarcă în paralel și preia de la primul salt, dacă are peers până atunci.

use librqbit::ManagedTorrent;

use crate::stats::read;

/// Torrentul poate da filmul: are peers sau l-a descărcat deja tot.
pub fn from_peers(torrent: &ManagedTorrent, file_index: usize) -> bool {
    let stats = read(torrent, file_index);
    stats.peers > 0 || stats.done >= 1.
}
