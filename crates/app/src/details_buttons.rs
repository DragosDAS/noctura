//! Butoanele din fereastra de detalii: „Redă”, „De la început” la un film început
//! (`details_start_over.rs`), „Lista mea” (+ / ✓), 👍 / 👎 (`details_thumbs.rs`) și
//! „Păstrează pe disc”, care oprește ștergerea automată din cache.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Styled, div, px, rgb,
};

use crate::anim::slide_in;
use crate::details::DetailsState;
use crate::details_start_over::{Restart, start_over_button};
use crate::details_streams::nothing_to_play;
use crate::details_thumbs::thumbs;
use crate::details_toggle::round_toggle;
use crate::focus_press::OnPress;
use crate::icon::icon;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::noctura_start_over::worth_starting_over;
use crate::theme::{ACCENT, BG, TEXT, TEXT_MUTED};

pub fn buttons(state: &DetailsState, cx: &mut Context<Noctura>) -> Div {
    let play_label = match state.details.watched {
        Some(watched) => tr("Redă de la {}").replace("{}", &watched.position_clock()),
        None => tr("Redă").to_string(),
    };
    let play = div()
        .id("details-play")
        .flex()
        .items_center()
        .gap(px(12.))
        .h(px(52.))
        .pl(px(22.))
        .pr(px(28.))
        .rounded(px(8.))
        .bg(rgb(TEXT))
        .text_color(rgb(BG))
        .text_size(px(17.))
        .font_weight(FontWeight::BOLD)
        .on_press(
            cx.listener(|noctura, _: &ClickEvent, window, cx| noctura.play_details(window, cx)),
        )
        .child(icon("play", 24., BG))
        .child(play_label);
    // Fără nicio variantă, „Redă” se stinge; dedesubt scrie de ce și ce e de făcut.
    let play = match nothing_to_play(state) {
        true => play.opacity(0.4).cursor_default(),
        false => play.cursor_pointer(),
    };

    let list_icon = match state.in_list {
        true => "check",
        false => "plus",
    };
    let list = round_toggle("toggle-list", list_icon, TEXT, false, state.list_turn)
        .on_press(cx.listener(|noctura, _: &ClickEvent, _, cx| noctura.toggle_in_list(cx)));

    let keep_color = match state.keep {
        true => ACCENT,
        false => TEXT,
    };
    let keep = round_toggle(
        "toggle-keep",
        "download",
        keep_color,
        state.keep,
        state.keep_turn,
    )
    .on_press(cx.listener(|noctura, _: &ClickEvent, _, cx| noctura.toggle_keep(cx)));

    // Doar la un film început, și doar dacă „Redă” chiar poate porni ceva.
    let started = match state.details.watched {
        Some(watched) => worth_starting_over(watched.position_s, false),
        None => false,
    };
    let start_over = match started && !nothing_to_play(state) {
        true => Some(start_over_button(Restart::Details, cx)),
        false => None,
    };

    let mut row = div()
        .flex()
        .items_center()
        .gap(px(12.))
        .child(play)
        .children(start_over)
        .child(list)
        .child(thumbs(state, cx))
        .child(keep);
    if state.keep {
        // Explicația alunecă din stânga, dinspre buton, în loc să apară brusc.
        let note = div()
            .text_size(px(14.))
            .text_color(rgb(TEXT_MUTED))
            .child(tr("Păstrat pe disc, nu se șterge automat"));
        row = row.child(slide_in(("keep-note", state.keep_turn), -16., note));
    }
    row
}
