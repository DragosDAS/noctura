//! „Urmează” în player: episodul de după cel pornit, dintr-un serial. Pe la 90%
//! din episod îi cerem motorului fișierul următorului capitol, ca să se descarce
//! dinainte; la final, un card numără zece secunde și îl pornește (PLAN.md, 9b).

use std::time::{Duration, Instant};

use noctura_torrent::Opened;

/// Cât așteaptă cardul „Urmează” până pornește singur episodul.
pub const COUNTDOWN: Duration = Duration::from_secs(10);

/// Ține de playerul deschis, deci se uită odată cu el.
#[derive(Default)]
pub struct NextUp {
    /// Episodul următor, ca index în serialul din `Noctura::series`; `None` cât nu
    /// se știe sau dacă acesta e ultimul.
    pub index: Option<usize>,
    /// „Cap. 5 · The Destroying Ray”, pentru card.
    pub label: String,
    /// Fișierul următorului capitol, deschis în motor ca să se descarce dinainte.
    /// Fiecare `Opened` cere un `release`, ca la orice film.
    pub prefetch: Option<Opened>,
    /// Am cerut deja fișierul (sau nu se poate cere), ca să nu-l cerem iar.
    pub asked: bool,
    /// Când a ajuns filmul la final; de atunci numără cardul.
    pub countdown_from: Option<Instant>,
    /// „Anulează”: cardul nu mai apare pentru acest episod.
    pub cancelled: bool,
    /// „Pornește singur episodul următor” e oprit în Setări: cardul apare, dar nu
    /// numără și așteaptă „Pornește acum”.
    pub manual: bool,
}

/// Dacă numărătoarea s-a terminat și episodul trebuie pornit acum. Cu pornirea
/// singură oprită, niciodată: omul apasă „Pornește acum” când vrea.
pub fn starts_now(auto: bool, waited: Duration) -> bool {
    auto && waited >= COUNTDOWN
}

impl NextUp {
    /// Secundele rămase până pornește singur, rotunjite în sus; `None` fără card.
    pub fn seconds_left(&self) -> Option<u64> {
        let started = self.countdown_from?;
        let left = COUNTDOWN.saturating_sub(started.elapsed());
        Some(left.as_millis().div_ceil(1000) as u64)
    }
}
