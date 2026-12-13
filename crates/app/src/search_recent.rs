//! Rândul „Căutări recente” de sub câmpul gol, deasupra sugestiilor și în stilul
//! lor: un click pe pastilă caută din nou, ✕ din ea o scoate, iar „Șterge tot”
//! le scoate pe toate. Cât e ceva scris în câmp, rândul nu apare.

use gpui::{
    ClickEvent, Context, Div, InteractiveElement, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, div, px, rgb,
};

use crate::chip::chip;
use crate::focus_press::OnPress;
use crate::icon::icon;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::search_hints::FAINT;
use crate::theme::{TEXT, TEXT_MUTED};

pub fn search_recent(noctura: &Noctura, cx: &mut Context<Noctura>) -> Option<Div> {
    let search = &noctura.search;
    if search.recent.is_empty() || !search.query.text.trim().is_empty() {
        return None;
    }
    let label = div()
        .mr(px(6.))
        .text_size(px(15.))
        .text_color(rgb(FAINT))
        .child(tr("Căutări recente:"));
    let mut row = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(10.))
        .child(label);
    for (index, recent) in search.recent.iter().enumerate() {
        row = row.child(recent_chip(index, &recent.text, cx));
    }
    Some(row.child(clear_all(cx)))
}

fn recent_chip(index: usize, text: &str, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let typed = text.to_string();
    let again = cx.listener(move |noctura, _: &ClickEvent, window, cx| {
        noctura.search.query.text = typed.clone();
        noctura.search_changed(cx);
        window.focus(&noctura.search.query.focus);
    });
    let gone = text.to_string();
    // Click-ul pe ✕ se oprește aici: altfel ajungea și la pastilă, care caută.
    let remove = cx.listener(move |noctura, _: &ClickEvent, _, cx| {
        cx.stop_propagation();
        noctura.forget_search(&gone);
        cx.notify();
    });
    let cross = div()
        .id(("search-recent-forget", index))
        .size(px(22.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .hover(|s| s.bg(rgb(0x2A3248)))
        .on_click(remove)
        .child(icon("x", 12., TEXT_MUTED));
    chip(("search-recent", index), text.to_string(), false)
        .gap(px(6.))
        .pr(px(9.))
        .on_press(again)
        .child(cross)
}

fn clear_all(cx: &mut Context<Noctura>) -> Stateful<Div> {
    let clear = cx.listener(|noctura, _: &ClickEvent, _, cx| {
        noctura.clear_searches();
        cx.notify();
    });
    div()
        .id("search-recent-clear")
        .ml(px(4.))
        .text_size(px(14.))
        .text_color(rgb(FAINT))
        .cursor_pointer()
        .hover(|s| s.text_color(rgb(TEXT)))
        .on_press(clear)
        .child(tr("Șterge tot"))
}
