//! Reglajele imaginii din player, pentru scenele prea întunecate: „Luminozitate”
//! și „Contrast”, în pași de 5, între −50 și +50 (mpv primește −100…100, dar
//! dincolo de 50 imaginea arată stricat). „Luminozitate” mișcă `gamma` din mpv, nu
//! `brightness`: pe un cadru întunecat, `brightness` +20 a făcut negrul gri (cel mai
//! închis punct a urcat de la 0 la 29 din 255), pe când `gamma` +20 a luminat
//! tonurile de mijloc (media de la 58 la 75) și a lăsat negrul negru.

/// Cât mută un click pe − sau +.
pub const STEP: i64 = 5;
/// Cât de departe merge fiecare reglaj, în ambele sensuri.
pub const LIMIT: i64 = 50;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Picture {
    /// Trimis lui mpv ca `gamma`.
    pub light: i64,
    pub contrast: i64,
}

impl Picture {
    /// Imaginea filmului, nereglată.
    pub fn is_plain(&self) -> bool {
        self.light == 0 && self.contrast == 0
    }
}

/// Un pas în sus sau în jos, fără să treacă de `LIMIT`.
pub fn step(value: i64, up: bool) -> i64 {
    let next = match up {
        true => value + STEP,
        false => value - STEP,
    };
    next.clamp(-LIMIT, LIMIT)
}

/// „+15”, „0”, „−10”, cu minusul tipografic, ca la timpul rămas din player.
pub fn value_text(value: i64) -> String {
    match value {
        0 => "0".to_string(),
        v if v > 0 => format!("+{v}"),
        v => format!("−{}", -v),
    }
}
