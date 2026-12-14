//! Mesajele scurte din mijlocul ecranului: „Volum 60%” sau „Sunet oprit” când
//! sunetul se schimbă de la tastatură, limba subtitrării când o schimbi și numele
//! capitolului după Shift+←/→ (`player_chapters.rs`). Stau
//! peste comenzi, ca să se vadă și când ele sunt ascunse, și dispar singure după
//! aproximativ o secundă.

use gpui::{Div, FontWeight, ParentElement, Styled, div, px, rgba};

use crate::icon::icon;
use crate::lang::tr;
use crate::player::PlayerState;
use crate::player_sound::hud_opacity;
use crate::theme::TEXT;

pub fn volume_hud(state: &PlayerState) -> Div {
    let text = match state.muted {
        true => tr("Sunet oprit").to_string(),
        false => {
            let percent = format!("{:.0}", state.volume * 100.);
            tr("Volum {}%").replace("{}", &percent)
        }
    };
    hud(state, state.volume_icon(), text, state.volume_hud_opacity())
}

pub fn subs_hud(state: &PlayerState) -> Div {
    let text = state.subs.hud_text();
    hud(
        state,
        "player-subtitles",
        text,
        hud_opacity(state.subs.hud_at),
    )
}

pub fn chapter_hud(state: &PlayerState) -> Div {
    let chapter = &state.chapter_hud;
    let icon_name = match chapter.forward {
        true => "player-forward",
        false => "player-rewind",
    };
    let text = chapter.text.clone();
    hud(state, icon_name, text, hud_opacity(chapter.at))
}

fn hud(state: &PlayerState, icon_name: &str, text: String, opacity: f32) -> Div {
    let card = div()
        .flex()
        .items_center()
        .gap(px(12.))
        .px(px(22.))
        .py(px(14.))
        .rounded(px(12.))
        .bg(rgba(0x111626D9))
        .text_size(px(18.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(icon(icon_name, 26., TEXT))
        .child(text);
    // Mijlocul e ocupat de mesajul de eroare (`player_notice.rs`); mesajul scurt
    // coboară sub el, altfel s-ar suprapune și nu s-ar citi niciunul.
    let below = match &state.notice {
        Some(_) => 280.,
        None => 0.,
    };
    div()
        .absolute()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .opacity(opacity)
        .child(div().mt(px(below)).child(card))
}
