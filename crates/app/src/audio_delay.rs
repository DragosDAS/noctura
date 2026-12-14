//! Sincronizarea sunetului: când vocile nu se potrivesc cu buzele, fie pentru că
//! niște căști Bluetooth întârzie sunetul, fie pentru că torrentul a fost lipit
//! prost, muți sunetul câte 50 ms (Ctrl+G mai devreme, Ctrl+H mai târziu; cu
//! Shift, câte o jumătate de secundă). Decalajul e în milisecunde întregi, ca
//! două apăsări să dea fix 0,10 s, nu 0,0999999. Fără mpv, ca regulile să se
//! poată testa (`player_audio_delay.rs`).

use crate::lang::{local_number, tr};

/// O apăsare: 50 ms, cât să prinzi buzele fără să sari peste; cu Shift, 0,5 s.
pub const STEP: i32 = 50;
pub const BIG_STEP: i32 = 500;
/// Zece secunde în fiecare parte ajung și pentru un fișier lipit foarte prost.
const LIMIT: i32 = 10_000;

/// Decalajul după încă o apăsare, oprit la `LIMIT`.
pub fn shifted(delay: i32, by: i32) -> i32 {
    (delay + by).clamp(-LIMIT, LIMIT)
}

/// „+0.10 s”, „−1.25 s”, „0.00 s”: cu semn, ca să se vadă încotro e mutat.
pub fn signed_seconds(ms: i32) -> String {
    let sign = match ms {
        0 => "",
        1.. => "+",
        _ => "−",
    };
    let size = ms.unsigned_abs();
    format!("{sign}{}.{:02} s", size / 1000, size % 1000 / 10)
}

/// Ca mai sus, cu virgula limbii alese.
pub fn delay_text(ms: i32) -> String {
    local_number(signed_seconds(ms))
}

/// Mesajul din mijlocul ecranului.
pub fn hud_line(ms: i32) -> String {
    tr("Decalaj sunet: {}").replace("{}", &delay_text(ms))
}

/// Cum îl vrea mpv (`audio-delay`): secunde cu punct, pozitiv = sunetul mai târziu.
pub fn mpv_seconds(ms: i32) -> String {
    let sign = match ms < 0 {
        true => "-",
        false => "",
    };
    let size = ms.unsigned_abs();
    format!("{sign}{}.{:03}", size / 1000, size % 1000)
}
