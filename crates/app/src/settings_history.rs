//! „Istoricul de vizionare” pe fila Confidențialitate: butonul care golește
//! „Continuă vizionarea”, semnele „Văzut” și barele de progres ale profilului de
//! acum. Nu se poate anula, așa că întâi întrebăm, cu fereastra sistemului, ca la
//! „Golește cache-ul” (`settings_clear_cache.rs`). Ce face e în `noctura_history_clear.rs`.

use gpui::{
    ClickEvent, Context, Div, FontWeight, ParentElement, PromptLevel, Styled, Window, div, px, rgb,
};

use crate::controls::section_box;
use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::settings_parts::outline_button;
use crate::theme::TEXT_MUTED;

pub fn history_section(cx: &mut Context<Noctura>) -> Div {
    let button = outline_button("settings-clear-history", "Șterge istoricul", 40.)
        .on_press(cx.listener(|_, _: &ClickEvent, window, cx| ask_first(window, cx)));
    let text = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(
            div()
                .text_size(px(16.))
                .font_weight(FontWeight::BOLD)
                .child(tr("Istoricul de vizionare")),
        )
        .child(div().text_size(px(14.)).text_color(rgb(TEXT_MUTED)).child(tr(
            "Golește „Continuă vizionarea”, semnele „Văzut” și barele de progres ale acestui profil, și pe dispozitivele legate. „Lista mea” și recomandările rămân.",
        )));
    section_box()
        .flex_row()
        .items_center()
        .gap(px(16.))
        .child(text)
        .child(button)
}

fn ask_first(window: &mut Window, cx: &mut Context<Noctura>) {
    let answers = [tr("Șterge"), tr("Renunță")];
    let answer = window.prompt(
        PromptLevel::Warning,
        tr("Ștergi istoricul?"),
        Some(tr(
            "Se golesc „Continuă vizionarea”, semnele „Văzut” și barele de progres ale acestui profil. Nu se poate anula.",
        )),
        &answers,
        cx,
    );
    cx.spawn(async move |noctura, cx| {
        // Primul buton e „Șterge”; orice altceva (și Escape) lasă istoricul cum e.
        if answer.await == Ok(0) {
            let _ = noctura.update(cx, |noctura, cx| noctura.clear_history_now(cx));
        }
    })
    .detach();
}
