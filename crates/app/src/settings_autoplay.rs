//! „Redare automată” din fila Redare a Setărilor: dacă episodul următor pornește
//! singur la final și dacă intro-ul se sare singur. Se aleg o dată și țin pentru
//! toate serialele, ca restul alegerilor din filă (`prefs.rs`).

use gpui::{Context, Div, ParentElement, Styled, div, px};

use crate::noctura::Noctura;
use crate::settings_parts::heading;
use crate::settings_switch_row::switch_row;

pub fn autoplay_section(noctura: &Noctura, cx: &mut Context<Noctura>) -> Div {
    let prefs = &noctura.prefs;
    let next = switch_row(
        "settings-auto-next",
        "Pornește singur episodul următor",
        "La finalul unui episod, următorul pornește după 10 secunde. Oprit, îl pornești tu din cardul „Urmează”.",
        prefs.auto_next,
        flip_next,
        cx,
    );
    let intro = switch_row(
        "settings-auto-skip-intro",
        "Sari singur peste intro",
        "Când un episod are intro-ul marcat, filmul trece peste el fără să apeși butonul. Dacă te întorci în intro, îl lasă să ruleze.",
        prefs.auto_skip_intro,
        flip_intro,
        cx,
    );
    div()
        .flex()
        .flex_col()
        .gap(px(18.))
        .child(heading("Redare automată"))
        .child(next)
        .child(intro)
}

fn flip_next(noctura: &mut Noctura, _: &mut Context<Noctura>) {
    noctura.prefs.auto_next = !noctura.prefs.auto_next;
}

fn flip_intro(noctura: &mut Noctura, _: &mut Context<Noctura>) {
    noctura.prefs.auto_skip_intro = !noctura.prefs.auto_skip_intro;
}
