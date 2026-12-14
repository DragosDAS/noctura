//! Când pornește „Redă” la un film din add-on-uri cât variantele încă vin. Înainte
//! așteptam răspunsul tuturor add-on-urilor, deci cel mai lent hotăra: unul căzut
//! ținea filmul pe loc până la 20 s (limita cererii), iar unul care cere să revii
//! (429) și mai mult. Acum, după primul răspuns cu variante, celelalte mai au
//! `GRACE`; ce vine după aceea se vede în listă, dar nu mai schimbă filmul pornit.
//! Detaliile (durata filmului) trebuie să fi venit: alegerea le folosește.

use std::time::Duration;

/// Cât mai așteptăm celelalte add-on-uri după primul răspuns cu variante. Un add-on
/// sănătos răspunde de obicei într-o secundă (Torrentio, din cache-ul lui, în sub
/// 0,2 s); o secundă în plus nu se simte după click, iar un add-on mai lent decât
/// atât rar schimbă primii trei candidați ai cursei.
pub const GRACE: Duration = Duration::from_secs(1);

/// `true` dacă „Redă” trebuie să mai aștepte. `chosen_missing`: omul a ales o
/// variantă pentru titlu, iar ea n-a venit încă; atunci așteptăm toate add-on-urile,
/// fiindcă poate vine de la cel mai lent.
pub fn must_wait(loaded: bool, loading: bool, grace_over: bool, chosen_missing: bool) -> bool {
    if !loaded {
        return true;
    }
    if !loading {
        return false;
    }
    chosen_missing || !grace_over
}
