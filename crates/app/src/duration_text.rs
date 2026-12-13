//! O durată scrisă pe înțeles: „45 min” sub o oră, „2 h” sau „1 h 20 min” peste,
//! ca un film lung să nu apară „135 min”. O folosesc cardurile, detaliile, rândul
//! cu anul și genurile și episoadele serialelor.

use crate::lang::tr;

pub fn duration(minutes: u64) -> String {
    let hours = minutes / 60;
    let rest = minutes % 60;
    match (hours, rest) {
        (0, _) => tr("{} min").replace("{}", &rest.to_string()),
        (_, 0) => tr("{} h").replace("{}", &hours.to_string()),
        _ => tr("{} h {} min")
            .replacen("{}", &hours.to_string(), 1)
            .replacen("{}", &rest.to_string(), 1),
    }
}

/// Rândul de sub titlul unui card de film: „1974 · 1 h 15 min”, doar anul dacă
/// durata nu se știe. Serialele dau `None`: durata lor e uneori a tuturor episoadelor.
pub fn year_and_length(year: Option<u32>, minutes: Option<u32>) -> String {
    let mut parts = Vec::new();
    if let Some(year) = year {
        parts.push(year.to_string());
    }
    if let Some(minutes) = minutes
        && minutes > 0
    {
        parts.push(duration(minutes.into()));
    }
    parts.join(" · ")
}
