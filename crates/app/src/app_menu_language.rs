//! Submeniul „Limba” din meniul Noctura: toate limbile aplicației, fiecare cu
//! numele în limba ei, ca în lista din meniul profilului (`menu_language.rs`).
//! O singură acțiune, cu poziția limbii în `ALL`, în loc de câte una pe limbă.

use gpui::{Action, App, Menu, MenuItem};

use crate::lang::{ALL, tr};
use crate::noctura_shortcuts::on_noctura;

#[derive(Clone, PartialEq, Action)]
#[action(namespace = noctura, no_json)]
pub struct PickLanguage {
    pub index: usize,
}

pub fn set_up_language(cx: &mut App) {
    cx.on_action(|pick: &PickLanguage, cx| {
        let Some(language) = ALL.get(pick.index).copied() else {
            return;
        };
        on_noctura(cx, move |noctura, _, cx| {
            noctura.pick_language(language, cx)
        });
    });
}

pub fn language_menu() -> MenuItem {
    let mut items = Vec::new();
    for (index, language) in ALL.into_iter().enumerate() {
        items.push(MenuItem::action(language.name(), PickLanguage { index }));
    }
    MenuItem::submenu(Menu {
        name: tr("Limba").into(),
        items,
    })
}
