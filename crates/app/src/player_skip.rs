//! Butonul „Sari peste intro” (sau „rezumat”) din colțul playerului, ca pe
//! Netflix: apare cât filmul e într-un capitol de intro, chiar dacă celelalte
//! comenzi sunt ascunse, și sare la capitolul următor. Enter face același lucru.
//! Capitolele și numele lor le citește `chapters.rs`.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px, rgba,
};

use crate::chapters::{Skippable, in_credits, skippable_at};
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::player::PlayerState;

impl PlayerState {
    /// Ce se poate sări acum și unde se termină.
    pub fn skippable(&self) -> Option<(Skippable, f64)> {
        let video = self.video.as_ref()?;
        skippable_at(&video.chapters(), video.position())
    }

    /// Dacă a început genericul de final; fără capitole numite așa, niciodată.
    pub fn in_credits(&self) -> bool {
        match &self.video {
            Some(video) => in_credits(&video.chapters(), video.position()),
            None => false,
        }
    }

    /// Sare la sfârșitul intro-ului; `false` dacă nu e niciun intro acum.
    pub fn skip_intro(&mut self) -> bool {
        let Some((kind, end)) = self.skippable() else {
            return false;
        };
        // Sărit o dată, de la buton sau singur: dacă revii în el, îl lăsăm să ruleze
        // (`player_auto_skip.rs`). Rezumatul nu contează: după el vine adesea intro-ul.
        if kind == Skippable::Intro {
            self.auto_skip.done = true;
        }
        self.skip(end - self.position());
        true
    }
}

pub fn skip_button(state: &PlayerState, cx: &mut Context<Noctura>) -> Div {
    let layer = div().absolute().size_full();
    // Cu „Urmează” sau outro-ul pe ecran (finalul episodului), locul e al lor.
    if state.next.seconds_left().is_some() || state.finale_shown() {
        return layer;
    }
    let Some((kind, _)) = state.skippable() else {
        return layer;
    };
    let label = match kind {
        Skippable::Intro => tr("Sari peste intro"),
        Skippable::Recap => tr("Sari peste rezumat"),
    };
    let click = cx.listener(|noctura, _: &ClickEvent, _, cx| {
        if let Some(player) = &mut noctura.player {
            player.skip_intro();
        }
        cx.notify();
    });
    let button = div()
        .id("skip-intro")
        .occlude()
        .h(px(46.))
        .px(px(22.))
        .flex()
        .items_center()
        .rounded(px(8.))
        .border_1()
        .border_color(rgba(0xFFFFFFB3))
        .bg(rgba(0x111626D9))
        .text_size(px(16.))
        .font_weight(FontWeight::BOLD)
        .cursor_pointer()
        .hover(|s| s.bg(rgba(0x2A3045F0)))
        .on_click(click)
        .child(label);
    // Deasupra rândului de comenzi, în același loc ca „Urmează”.
    layer
        .flex()
        .justify_end()
        .items_end()
        .pr(px(40.))
        .pb(px(150.))
        .child(button)
}
