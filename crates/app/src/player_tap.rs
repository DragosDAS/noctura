//! Ce face un click pe film, după câte click-uri au venit la rând. Unul pune pauză
//! sau pornește filmul, imediat, ca în orice player. Al doilea, imediat după, trece
//! pe tot ecranul sau iese, ca în QuickTime, IINA sau VLC; primul click pusese deja
//! pauză, așa că îl anulăm și filmul merge mai departe cum mergea. Am fi putut aștepta
//! să vedem dacă vine al doilea click, dar atunci orice pauză ar întârzia.

#[derive(Debug, PartialEq)]
pub enum Tap {
    /// Pauză sau pornire.
    Play,
    /// Ecran complet, iar pauza primului click se anulează.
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
