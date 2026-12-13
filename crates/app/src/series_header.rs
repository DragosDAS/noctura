//! Partea de sus a ferestrei serialului: fundalul (de la Cinemeta sau imaginea
//! titlului), butonul X, titlul, „Continuă”, „Trailer” și „Păstrează pe disc”.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ObjectFit, ParentElement, Stateful,
    Styled, StyledImage, div, linear_color_stop, linear_gradient, px, relative, rgb, rgba,
};

use crate::anim::fade;
use crate::details_trailer::trailer_button;
use crate::focus_press::OnPress;
use crate::icon::icon;
use crate::layout;
use crate::noctura::Noctura;
use crate::series_buttons::{continue_button, keep_button};
use crate::series_show::Show;
use crate::series_words::kicker;
use crate::theme::{ACCENT, SURFACE, TEXT};
use crate::thumbs::{art_image, web_image};
use crate::title_meta::shown_title;

pub fn header(noctura: &Noctura, cx: &mut Context<Noctura>) -> Div {
    // Josul imaginii se topește în fundalul ferestrei, ca textul să se citească.
    let shade = linear_gradient(
        0.,
        linear_color_stop(rgb(SURFACE), 0.),
        linear_color_stop(rgba(0x151B2B00), 0.6),
    );
    let mut el = div()
        .relative()
        .h(px(layout::pick(460., 280.)))
        .overflow_hidden();
    if let Some(show) = &noctura.series.show {
        el = el
            .child(art(show))
            .child(div().absolute().size_full().bg(shade));
        el = el.child(info(noctura, show, cx));
    }
    el.child(close_button(cx))
}

/// Fundalul mare de la Cinemeta, dacă a sosit; altfel imaginea cardului.
fn art(show: &Show) -> Div {
    let background = show.meta.as_ref().and_then(|meta| meta.background.as_ref());
    let picture = match background.and_then(|url| web_image(url)) {
        Some(picture) => Some(picture),
        None => art_image(&show.item.art),
    };
    let mut layer = div().absolute().size_full();
    if let Some(picture) = picture {
        layer = layer.child(picture.absolute().size_full().object_fit(ObjectFit::Cover));
    }
    // Când sosește fundalul, id-ul nou îl face să apară estompat.
    let key = background.is_some() as usize;
    div()
        .absolute()
        .size_full()
        .child(fade(("series-hero", key), 300, layer))
}

fn info(noctura: &Noctura, show: &Show, cx: &mut Context<Noctura>) -> Div {
    let kept = noctura
        .kept
        .iter()
        .any(|id| id.as_str() == show.item.id.as_ref());
    let mut buttons = div().flex().flex_wrap().items_center().gap(px(12.));
    if let Some(button) = continue_button(show, cx) {
        buttons = buttons.child(button);
    }
    if let Some(button) = trailer_button("series-trailer", show.meta.as_ref(), cx) {
        buttons = buttons.child(button);
    }
    let title = match &show.meta {
        Some(meta) if !meta.title.is_empty() => shown_title(Some(meta), &meta.title),
        _ => show.item.name.to_string(),
    };
    div()
        .absolute()
        .left(px(layout::side()))
        .right(px(layout::side()))
        .bottom(px(layout::pick(32., 18.)))
        .flex()
        .flex_col()
        .gap(px(layout::pick(18., 10.)))
        .child(
            div()
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(ACCENT))
                .child(kicker(show)),
        )
        .child(
            div()
                .text_size(px(layout::pick(68., 40.)))
                .line_height(relative(0.95))
                .font_weight(FontWeight::BOLD)
                .child(title),
        )
        .child(buttons.child(keep_button(kept, cx)))
}

fn close_button(cx: &mut Context<Noctura>) -> Stateful<Div> {
    div()
        .id("close-series")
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
        .on_press(cx.listener(|noctura, _: &ClickEvent, _, cx| noctura.close_series(cx)))
        .child(icon("x", 20., TEXT))
}
