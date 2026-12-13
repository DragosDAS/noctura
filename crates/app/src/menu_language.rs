//! Alegerea limbii. În meniul profilului e un singur rând, „Limba · Română ›”,
//! care deschide lista limbilor în același panou. O listă pe verticală, cu
//! derulare, rămâne ordonată oricâte limbi s-ar adăuga; pastilele puse una
//! lângă alta nu mai încăpeau de la câteva limbi în sus.

use gpui::{
    ClickEvent, Context, Div, InteractiveElement, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, div, px, rgb,
};

use crate::focus_press::OnPress;
use crate::focus_scroll::scroll_area;
use crate::icon::icon;
use crate::lang::{self, Lang, tr};
use crate::nav_menu::{NavMenu, divider, panel};
use crate::noctura::Noctura;
use crate::theme::{ACCENT, TEXT, TEXT_MUTED};

/// Rândul din meniul profilului: arată limba de acum și duce la listă.
pub fn language_row(cx: &mut Context<Noctura>) -> Stateful<Div> {
    menu_row("language-row")
        .on_press(
            cx.listener(|noctura, _: &ClickEvent, _, cx| noctura.open_menu(NavMenu::Language, cx)),
        )
        .child(div().flex_1().child(tr("Limba")))
        .child(
            div()
                .text_color(rgb(TEXT_MUTED))
                .child(lang::current().name()),
        )
        .child(icon("chevron-right", 14., TEXT_MUTED))
}

/// Panoul cu lista: sus, săgeata înapoi la meniul profilului.
pub fn language_panel(cx: &mut Context<Noctura>) -> Div {
    let back = menu_row("language-back")
        .on_press(
            cx.listener(|noctura, _: &ClickEvent, _, cx| noctura.open_menu(NavMenu::Profile, cx)),
        )
        .child(icon("chevron-left", 14., TEXT))
        .child(tr("Limba"));
    panel(240.)
        .child(back)
        .child(divider())
        .child(language_list(
            "menu-languages",
            |noctura| noctura.menu = None,
            cx,
        ))
}

/// Lista limbilor, fiecare scrisă în limba ei, cu bifă la cea aleasă. Are o
/// înălțime maximă și se derulează. După alegere face `after` (de pildă închide meniul).
pub fn language_list(
    id: &'static str,
    after: fn(&mut Noctura),
    cx: &mut Context<Noctura>,
) -> Stateful<Div> {
    let mut list = scroll_area(id)
        .max_h(px(280.))
        .overflow_y_scroll()
        .flex()
        .flex_col();
    for (index, language) in lang::ALL.into_iter().enumerate() {
        list = list.child(language_option(index, language, after, cx));
    }
    list
}

fn language_option(
    index: usize,
    language: Lang,
    after: fn(&mut Noctura),
    cx: &mut Context<Noctura>,
) -> Stateful<Div> {
    let pick = cx.listener(move |noctura, _: &ClickEvent, _, cx| {
        noctura.pick_language(language, cx);
        after(noctura);
    });
    // Locul bifei rămâne gol la celelalte limbi, ca numele să stea aliniate.
    let check = div().size(px(16.));
    let check = match lang::current() == language {
        true => check.child(icon("check", 16., ACCENT)),
        false => check,
    };
    menu_row(("language", index))
        .on_press(pick)
        .child(div().flex_1().min_w(px(0.)).child(language.name()))
        .child(check)
}

/// Rama unui rând din meniu: spațiere, colțuri și evidențiere la hover.
fn menu_row(id: impl Into<gpui::ElementId>) -> Stateful<Div> {
    div()
        .id(id)
        .px(px(12.))
        .py(px(10.))
        .flex()
        .items_center()
        .gap(px(10.))
        .rounded(px(8.))
        .text_size(px(14.))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0x252D42)))
}

impl Noctura {
    /// Limba nouă, de aici sau din meniul de sus (`app_menu_language.rs`).
    pub fn pick_language(&mut self, language: Lang, cx: &mut Context<Noctura>) {
        lang::set(language);
        // Și meniul de sus, care altfel ar rămâne în limba de la pornire.
        crate::app_menu::put_menus(cx);
        // Numele rândurilor de pe Acasă sunt deja traduse; le refacem în limba nouă.
        self.refresh_shelves();
        self.pick_featured(cx);
        // Toată interfața se redesenează, deci fiecare text se traduce din nou.
        cx.notify();
    }
}
