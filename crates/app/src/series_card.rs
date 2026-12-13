//! Cardul unui serial, cu același aspect ca `card::card`. Acela deschide
//! fereastra unui film, de aceea serialele au cardul lor, care deschide serialul.
//! Un serial început spune episodul la care ai rămas („Cap. 4 · Rămas 8 min”).

use gpui::{
    ClickEvent, Context, Div, InteractiveElement, ObjectFit, ParentElement, Stateful, Styled,
    StyledImage, div, linear_color_stop, linear_gradient, px, rgb, rgba,
};

use crate::card::RADIUS;
use crate::card_menu_hook::{control_click, with_card_menu};
use crate::card_parts::{hover_buttons, progress_bar, round_button, title_and_info};
use crate::catalog::{Card, Item};
use crate::focus_press::OnPress;
use crate::noctura::Noctura;
use crate::skeleton::{pulse, waiting_for};
use crate::theme::SURFACE;
use crate::thumbs_wide::card_image;
use crate::tmdb_titles::card_title;

pub fn show_card(index: usize, card: &Card, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let shade = linear_gradient(
        0.,
        linear_color_stop(rgba(0x000000D9), 0.),
        linear_color_stop(rgba(0x00000000), 0.6),
    );
    let info = match (card.watched, &card.item.episode) {
        (Some(watched), Some(episode)) => format!("{} · {}", episode.tag(), watched.left_on_card()),
        _ => card.info.to_string(),
    };
    let item = card.item.clone();

    // Fiecare strat își rotunjește colțurile, ca în `card::card`.
    let el = div()
        .id(("series-card", index))
        .group("series-card")
        .relative()
        .flex_none()
        .w(px(300.))
        .h(px(169.))
        .overflow_hidden()
        .rounded(px(RADIUS))
        .bg(rgb(SURFACE))
        .cursor_pointer()
        .on_press(cx.listener(move |noctura, event: &ClickEvent, window, cx| {
            if !control_click(event) {
                noctura.open_show(item.clone(), None, window, cx)
            }
        }));
    let resumable = card.watched.is_some();
    let mut el = with_card_menu(el, card.item.clone(), resumable, true, cx);
    // Cât poza e pe drum, fundalul pulsează, ca în `card::card`.
    match card_image(&card.item.art) {
        Some(picture) => {
            el = el.child(
                picture
                    .absolute()
                    .size_full()
                    .rounded(px(RADIUS))
                    .object_fit(ObjectFit::Cover),
            )
        }
        None if waiting_for(&card.item.art) => el = el.child(pulse("card-pulse")),
        None => {}
    }
    el = el
        .child(div().absolute().size_full().rounded(px(RADIUS)).bg(shade))
        .child(title_and_info(
            card_title(&card.item.id, &card.item.name),
            info,
            card.rating,
        ))
        .child(hover_buttons("series-card", play(&card.item, cx), None));
    match card.watched {
        Some(watched) => el.child(progress_bar(watched.progress)),
        None => el,
    }
}

/// ▶ de la hover: serialul se deschide și pornește episodul de la care continui.
fn play(item: &Item, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let item = item.clone();
    round_button(
        "series-play",
        "play",
        true,
        cx.listener(move |noctura, _: &ClickEvent, window, cx| {
            noctura.play_hero(item.clone(), window, cx)
        }),
    )
}
