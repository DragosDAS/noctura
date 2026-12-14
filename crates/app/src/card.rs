//! Un card de 300×169 (16:9) dintr-un rând de pe Acasă. Detaliile și butoanele
//! apar doar la hover, ca pe Netflix, ca rândurile să rămână curate.
//! Titlul stă jos, cu anul și nota IMDb dedesubt.

use gpui::{
    ClickEvent, Context, Div, InteractiveElement, ObjectFit, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, StyledImage, div, linear_color_stop, linear_gradient, px,
    rgb, rgba,
};

use crate::card_parts::{
    hover_buttons, out_of_cache_badge, progress_bar, round_button, title_and_info,
};
use crate::catalog::Card;
use crate::focus_press::OnPress;
use crate::noctura::Noctura;
use crate::skeleton::{pulse, waiting_for};
use crate::theme::SURFACE;
use crate::thumbs_wide::card_image;
use crate::tmdb_titles::card_title;

/// Colțurile rotunjite ale cardului; le folosesc și piesele din `card_parts`.
pub const RADIUS: f32 = 8.;

/// Click pe card deschide fereastra de detalii a titlului (▶ și + au acțiunile
/// lor, `noctura_card_buttons.rs`). Un titlu
/// început („Continuă vizionarea”) pornește direct de unde ai rămas, ca pe Netflix
/// (poziția o ia `Noctura::start_movie` din istoric).
pub fn card(c: &Card, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let item = c.item.clone();
    let started = c.watched.is_some();
    let shade = linear_gradient(
        0.,
        linear_color_stop(rgba(0x000000D9), 0.),
        linear_color_stop(rgba(0x00000000), 0.6),
    );

    // GPUI taie copiii doar la marginea dreptunghiului, nu după colțurile rotunjite,
    // așa că fiecare strat își rotunjește singur colțurile. Pozele sunt decupate
    // dinainte la 16:9 (`thumbs_wide.rs`), ca `Cover` să nu le mărească peste
    // marginea cardului: atunci colțurile lor rotunjite ar cădea în afară.
    let mut el = div()
        .id(c.item.id.clone())
        .group("card")
        .relative()
        .flex_none()
        .w(px(300.))
        .h(px(169.))
        .overflow_hidden()
        .rounded(px(RADIUS))
        .bg(rgb(SURFACE))
        .cursor_pointer()
        .on_press(
            cx.listener(move |noctura, _: &ClickEvent, window, cx| match started {
                true => noctura.play(item.clone(), window, cx),
                false => noctura.open_details(item.clone(), window, cx),
            }),
        );
    // Cât miniatura se descarcă, fundalul pulsează sub titlu (`skeleton.rs`);
    // una care n-a putut fi adusă lasă doar fundalul și titlul.
    // Variantele filmului pe care mouse-ul stă o clipă se cer dinainte
    // (`noctura_streams_ahead.rs`); unul început pornește din istoric, fără ele.
    if !started {
        let hovered = c.item.clone();
        el =
            el.on_hover(cx.listener(move |noctura, over: &bool, _, cx| {
                noctura.card_hover(&hovered, *over, cx)
            }));
    }
    match card_image(&c.item.art) {
        Some(picture) => {
            el = el.child(
                picture
                    .absolute()
                    .size_full()
                    .rounded(px(RADIUS))
                    .object_fit(ObjectFit::Cover),
            )
        }
        None if waiting_for(&c.item.art) => el = el.child(pulse("card-pulse")),
        None => {}
    }
    el = el
        .child(div().absolute().size_full().rounded(px(RADIUS)).bg(shade))
        .child(caption(c))
        .child(buttons(c, cx));

    if c.out_of_cache {
        el = el.child(out_of_cache_badge());
    }
    if let Some(watched) = c.watched {
        el = el.child(progress_bar(watched.progress));
    }
    el
}

/// ▶ și + de la hover. „Adaugă în listă” are sens doar pentru titlurile neîncepute.
fn buttons(c: &Card, cx: &mut Context<Noctura>) -> Div {
    let started = c.watched.is_some();
    let item = c.item.clone();
    let play = round_button(
        "card-play",
        "play",
        true,
        cx.listener(move |noctura, _: &ClickEvent, window, cx| {
            noctura.play_card(item.clone(), started, window, cx)
        }),
    );
    let item = c.item.clone();
    let plus = round_button(
        "card-plus",
        "plus",
        false,
        cx.listener(move |noctura, _: &ClickEvent, _, cx| noctura.list_card(item.clone(), cx)),
    );
    hover_buttons("card", play, (!started).then_some(plus))
}

fn caption(c: &Card) -> Div {
    // La un titlu început, în locul anului și notei apare cât a mai rămas.
    // La un episod, cardul spune și care e: „Cap. 4 · Rămas 8 min”.
    let info = match (c.watched, &c.item.episode) {
        (Some(watched), Some(episode)) => format!("{} · {}", episode.tag(), watched.left_on_card()),
        (Some(watched), None) => watched.left_on_card(),
        (None, _) => c.info.to_string(),
    };
    // La un titlu început contează cât a rămas, nu nota.
    let rating = c.watched.map_or(c.rating, |_| None);
    title_and_info(card_title(&c.item.id, &c.item.name), info, rating)
}
