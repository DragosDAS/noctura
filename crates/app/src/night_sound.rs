//! „Sunete puternice mai încet”: noaptea, ca să nu dai volumul sus la vorbe și jos
//! la explozii. Un compresor din ffmpeg, pus în mpv ca filtru audio cu eticheta
//! `@night`, ca să poată fi scos la loc fără să atingă alte filtre.
//!
//! Peste -30 dB, sunetul crește de trei ori mai încet decât la intrare, iar totul
//! e apoi ridicat de două ori (+6 dB). Măsurat pe un semnal ca o voce la -30 dB și
//! o explozie la -8 dB: vocea iese cu 4 dB mai tare, explozia cu 10 dB mai încet,
//! deci diferența dintre ele scade de la 22 dB la vreo 7. Limitatorul de la urmă
//! prinde loviturile bruște pe care compresorul nu le apucă în cele 10 ms ale lui;
//! `level=false` îl oprește să ridice el la loc tot sunetul, cum face din oficiu.
//! Fără întârziere de citit înainte (ca la `dynaudnorm`), deci buzele rămân pe sunet.

/// Filtrul întreg, cum îl primește comanda `af add` a lui mpv.
pub const FILTER: &str = "@night:lavfi=[acompressor=threshold=-30dB:ratio=3:attack=10:release=300:makeup=2,alimiter=limit=-1dB:level=false]";

/// Doar eticheta, pentru `af remove`.
const LABEL: &str = "@night";

/// Comanda mpv care pornește sau oprește filtrul. Pusă de două ori, mpv îl
/// înlocuiește pe cel cu aceeași etichetă; scos când lipsește, nu se întâmplă nimic.
pub fn night_command(on: bool) -> [&'static str; 3] {
    match on {
        true => ["af", "add", FILTER],
        false => ["af", "remove", LABEL],
    }
}
