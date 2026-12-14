//! Cât a durat fiecare pas al pornirii unui film. Rândurile de jurnal de la clicul
//! pe „Redă” până la primul cadru primesc secundele trecute de la click, de pildă
//! „[+2.41 s] mpv redă”. Fără ele jurnalul spunea ce s-a întâmplat, dar nu când,
//! deci nici unde se pierde timpul (`docs/STREAMING.md`). În afara unei porniri
//! rândurile rămân ca înainte.

use std::sync::Mutex;
use std::time::{Duration, Instant};

/// O pornire mai veche de atât s-a terminat fără primul cadru (o sursă moartă, un
/// „Înapoi”); următoarea numără de la ea însăși.
const STALE: Duration = Duration::from_secs(120);

static CLOCK: Mutex<Option<Instant>> = Mutex::new(None);

/// Începe numărătoarea: un click pe „Redă” sau pe un episod.
pub fn start(what: &str) {
    set(Some(Instant::now()));
    log(what);
}

/// Playerul se deschide. Dacă un click numără deja (variantele au venit după el),
/// numărătoarea continuă; altfel (un card, „Continuă vizionarea”) pornește aici.
pub fn start_unless_running(what: &str) {
    let running = match elapsed() {
        Some(seconds) => seconds < STALE.as_secs_f64(),
        None => false,
    };
    if !running {
        set(Some(Instant::now()));
    }
    log(what);
}

/// Un rând de jurnal, cu secundele pornirii în curs, dacă e una.
pub fn log(what: &str) {
    eprintln!("{}", line(elapsed(), what));
}

/// Un rând care contează doar la pornire; în rest nu se scrie deloc.
pub fn mark(what: &str) {
    if elapsed().is_some() {
        log(what);
    }
}

/// Primul cadru: ultimul pas, după care ceasul se oprește.
pub fn finish(what: &str) {
    if elapsed().is_some() {
        log(what);
        set(None);
    }
}

/// Rândul scris: cu „[+secunde]” în timpul unei porniri, altfel ca înainte.
pub fn line(elapsed: Option<f64>, what: &str) -> String {
    match elapsed {
        Some(seconds) => format!("noctura: [+{seconds:.2} s] {what}"),
        None => format!("noctura: {what}"),
    }
}

fn elapsed() -> Option<f64> {
    let clock = CLOCK.lock().ok()?;
    let started = (*clock)?;
    Some(started.elapsed().as_secs_f64())
}

fn set(started: Option<Instant>) {
    if let Ok(mut clock) = CLOCK.lock() {
        *clock = started;
    }
}
