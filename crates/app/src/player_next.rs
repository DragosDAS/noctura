//! Cardul „Urmează” din colțul playerului, la finalul unui episod: numele
//! episodului următor, câte secunde mai sunt până pornește singur (dacă pornește
//! singur, vezi Setări → Redare) și două butoane, „Pornește acum” și „Anulează”.
//! Starea lui e în `next_up.rs`.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, div, px, rgb, rgba,
};

use crate::lang::tr;
use crate::noctura::Noctura;
use crate::player::PlayerState;
use crate::series_chapters::TEXT_FAINT;
use crate::theme::{ACCENT, BG, TEXT};

pub fn next_card(state: &PlayerState, cx: &mut Context<Noctura>) -> Div {
    let layer = div().absolute().size_full();
    let Some(left) = state.next.seconds_left() else {
        return layer;
    };
    // Cu pornirea singură oprită din Setări, cardul nu numără: doar așteaptă.
    let starts = match state.next.manual {
        true => None,
        false => Some(tr("Pornește în {} s").replace("{}", &left.to_string())),
    };
    let now = cx.listener(|noctura, _: &ClickEvent, window, cx| noctura.start_next(window, cx));
    let cancel = cx.listener(|noctura, _: &ClickEvent, _, cx| noctura.cancel_next(cx));
    let buttons = div()
        .flex()
        .gap(px(10.))
        .mt(px(16.))
        .child(card_button("next-now", "Pornește acum", true).on_click(now))
        .child(card_button("next-cancel", "Anulează", false).on_click(cancel));
    let card = div()
        .occlude()
        .w(px(380.))
        .p(px(20.))
        .rounded(px(12.))
        .bg(rgba(0x111626F0))
        .child(
            div()
                .text_size(px(13.))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(ACCENT))
                .child(tr("Urmează").to_uppercase()),
        )
        .child(
            div()
                .mt(px(6.))
                .text_size(px(19.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(state.next.label.clone()),
        )
        .children(starts.map(|starts| {
            div()
                .mt(px(4.))
                .text_size(px(14.))
                .text_color(rgb(TEXT_FAINT))
                .child(starts)
        }))
        .child(buttons);
    // Deasupra rândului de comenzi, ca bara de progres să rămână la îndemână.
    layer
        .flex()
        .justify_end()
        .items_end()
        .pr(px(40.))
        .pb(px(150.))
        .child(card)
}

pub fn card_button(id: &'static str, label: &'static str, main: bool) -> Stateful<Div> {
    let button = div()
        .id(id)
        .h(px(40.))
        .px(px(18.))
        .flex()
        .items_center()
        .rounded(px(8.))
        .text_size(px(15.))
        .font_weight(FontWeight::BOLD)
        .cursor_pointer()
        .child(tr(label));
    match main {
        true => button
            .bg(rgb(TEXT))
            .text_color(rgb(BG))
            .hover(|s| s.bg(rgb(0xE6E6E6))),
        false => button
            .border_1()
            .border_color(rgba(0xFFFFFFB3))
            .hover(|s| s.bg(rgba(0xFFFFFF1A))),
    }
}
