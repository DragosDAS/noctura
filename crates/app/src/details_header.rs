//! Partea de sus a ferestrei de detalii: imaginea, butonul X, titlul, butoanele,
//! cât a mai rămas din film și ora la care s-ar termina (`details_ends.rs`).

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ObjectFit, ParentElement, Stateful,
    Styled, StyledImage, div, linear_color_stop, linear_gradient, px, relative, rgb, rgba,
};

use crate::catalog::Watched;
use crate::details::DetailsState;
use crate::details_buttons::buttons;
use crate::details_ends::ends_note;
use crate::focus_press::OnPress;
use crate::icon::icon;
use crate::layout;
use crate::noctura::Noctura;
use crate::theme::{ACCENT, SURFACE, TEXT, TEXT_MUTED};
use crate::thumbs::{art_image, web_image};
use crate::title_meta::shown_title;

pub fn header(state: &DetailsState, cx: &mut Context<Noctura>) -> Div {
    let d = &state.details;
    // Josul imaginii se topește în fundalul ferestrei, ca textul să se citească.
    let fade = linear_gradient(
        0.,
        linear_color_stop(rgb(SURFACE), 0.),
        linear_color_stop(rgba(0x151B2B00), 0.55),
    );
    let mut info = div()
        .absolute()
        .left(px(layout::side()))
        .right(px(layout::side()))
        .bottom(px(layout::pick(36., 20.)))
        .flex()
        .flex_col()
        .gap(px(layout::pick(20., 12.)))
        .child(
            div()
                .text_size(px(layout::pick(72., 40.)))
                .line_height(relative(0.95))
                .font_weight(FontWeight::BOLD)
                .child(shown_title(d.meta.as_ref(), &d.item.name)),
        )
        .child(buttons(state, cx));
    let ends = ends_note(state);
    match (d.watched, ends) {
        (Some(watched), ends) => info = info.child(time_left(watched, ends)),
        (None, Some(ends)) => {
            info = info.child(
                div()
                    .text_size(px(14.))
                    .text_color(rgb(TEXT_MUTED))
                    .child(ends),
            )
        }
        (None, None) => {}
    }

    // Fereastra e mai lată decât 16:9, deci `Cover` face poza puțin mai înaltă
    // decât antetul; `overflow_hidden` taie surplusul, altfel ieșea o bandă dedesubt.
    let mut el = div()
        .relative()
        .h(px(layout::pick(520., 300.)))
        .overflow_hidden();
    // O miniatură de 180 px se vede mare și neclară, dar e imaginea titlului; cât
    // se descarcă, antetul rămâne doar cu fundalul ferestrei.
    if let Some(picture) = picture(state) {
        el = el.child(picture.absolute().size_full().object_fit(ObjectFit::Cover));
    }
    el.child(div().absolute().size_full().bg(fade))
        .child(close_button(cx))
        .child(info)
}

/// Fundalul mare de la Cinemeta, când a sosit; altfel imaginea titlului.
fn picture(state: &DetailsState) -> Option<gpui::Img> {
    let d = &state.details;
    if let Some(meta) = &d.meta
        && let Some(background) = &meta.background
        && let Some(picture) = web_image(background)
    {
        return Some(picture);
    }
    art_image(&d.item.art)
}

fn close_button(cx: &mut Context<Noctura>) -> Stateful<Div> {
    div()
        .id("close-details")
        .absolute()
        .top(px(16.))
        .right(px(16.))
        .size(px(44.))
        .rounded_full()
        .bg(rgb(SURFACE))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0x252D42)))
        .on_press(cx.listener(|noctura, _: &ClickEvent, _, cx| noctura.close_details(cx)))
        .child(icon("x", 20., TEXT))
}

/// Bara cu cât s-a văzut, cât a mai rămas și, după, ora la care s-ar termina.
fn time_left(watched: Watched, ends: Option<String>) -> Div {
    let text = match ends {
        Some(ends) => format!("{} · {ends}", watched.left_in_details()),
        None => watched.left_in_details(),
    };
    let track = div()
        .w(px(220.))
        .h(px(4.))
        .rounded_full()
        .bg(rgba(0xFFFFFF40))
        .child(
            div()
                .h_full()
                .w(relative(watched.progress))
                .rounded_full()
                .bg(rgb(ACCENT)),
        );
    div()
        .flex()
        .items_center()
        .gap(px(12.))
        .text_size(px(14.))
        .text_color(rgb(TEXT_MUTED))
        .child(track)
        .child(text)
}
