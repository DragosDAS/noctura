//! Leagă un card de meniul lui: clic dreapta (pe trackpad, cu două degete) sau
//! Control-clic, ca peste tot pe Mac. Îl folosesc cardul obișnuit (`card.rs`) și
//! cardul unui serial de pe ecranul Seriale (`series_card.rs`).

use gpui::{ClickEvent, Context, Div, InteractiveElement, MouseButton, MouseDownEvent, Stateful};

use crate::catalog::Item;
use crate::noctura::Noctura;

/// `resumable`: cardul spune unde ai rămas. `show`: cardul deschide serialul.
pub fn with_card_menu(
    el: Stateful<Div>,
    item: Item,
    resumable: bool,
    show: bool,
    cx: &mut Context<Noctura>,
) -> Stateful<Div> {
    let for_control = item.clone();
    let right = cx.listener(move |noctura, event: &MouseDownEvent, window, cx| {
        noctura.open_card_menu(item.clone(), resumable, show, event.position, window, cx)
    });
    // Control-clic vine ca un clic stâng; cardul însuși îl lasă în pace (`control_click`).
    let left = cx.listener(move |noctura, event: &MouseDownEvent, window, cx| {
        if event.modifiers.control {
            let item = for_control.clone();
            noctura.open_card_menu(item, resumable, show, event.position, window, cx)
        }
    });
    el.on_mouse_down(MouseButton::Right, right)
        .on_mouse_down(MouseButton::Left, left)
}

/// Un clic cu Control deschide meniul, deci nu mai pornește și titlul.
pub fn control_click(event: &ClickEvent) -> bool {
    event.modifiers().control
}
