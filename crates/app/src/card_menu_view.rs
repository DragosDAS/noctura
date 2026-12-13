//! Cum arată meniul de la clic dreapta pe un card: un panou ca meniurile din bara
//! de sus (`nav_menu.rs`), deschis chiar unde s-a dat clic și ținut în fereastră.
//! Se închide la alegere, la un clic în afara lui și la Escape.

use gpui::{
    ClickEvent, Context, Div, InteractiveElement, KeyDownEvent, MouseButton, MouseDownEvent,
    ParentElement, Stateful, Styled, Window, anchored, deferred, div, px, rgb,
};

use crate::anim::fade_up;
use crate::card_menu::{CardMenu, Choice};
use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::nav_menu::{divider, panel};
use crate::noctura::Noctura;
use crate::overlay::{backdrop, window_layer};

/// Ca fereastra de detalii, care acoperă cardurile, deci nu se văd niciodată
/// împreună; peste meniurile de sus și sub cardul de actualizare.
const LAYER: usize = 3;

pub fn card_menu_layer(menu: &CardMenu, window: &Window, cx: &mut Context<Noctura>) -> Div {
    let close = cx.listener(|noctura, _: &MouseDownEvent, _, cx| noctura.close_card_menu(cx));
    let close_right = cx.listener(|noctura, _: &MouseDownEvent, _, cx| noctura.close_card_menu(cx));
    let shade = backdrop(window, 0x00000000)
        .on_mouse_down(MouseButton::Left, close)
        .on_mouse_down(MouseButton::Right, close_right);
    let escape = cx.listener(|noctura, event: &KeyDownEvent, _, cx| {
        if event.keystroke.key == "escape" {
            noctura.close_card_menu(cx);
        }
    });
    let mut list = panel(280.).track_focus(&menu.focus).on_key_down(escape);
    for (index, choice) in menu.choices.iter().enumerate() {
        // „Detalii” stă deasupra, despărțit de ce schimbă ceva.
        if index == 1 {
            list = list.child(divider());
        }
        list = list.child(row(*choice, cx));
    }
    let shown = anchored()
        .position(menu.at)
        .snap_to_window_with_margin(px(8.))
        .child(fade_up("card-menu", -6., div().child(list)));
    div()
        .child(window_layer(LAYER, shade))
        .child(deferred(shown).with_priority(LAYER + 1))
}

fn row(choice: Choice, cx: &mut Context<Noctura>) -> Stateful<Div> {
    div()
        .id(choice.label())
        .px(px(12.))
        .py(px(10.))
        .rounded(px(8.))
        .text_size(px(14.))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0x252D42)))
        .on_press(cx.listener(move |noctura, _: &ClickEvent, window, cx| {
            noctura.pick_card_choice(choice, window, cx)
        }))
        .child(tr(choice.label()))
}
