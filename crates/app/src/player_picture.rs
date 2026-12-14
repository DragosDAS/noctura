//! Butonul „Imagine” din player și panoul lui: „Luminozitate” și „Contrast”, cu −,
//! valoarea și +, plus „Resetează” cât imaginea e reglată (`picture_adjust.rs`).
//! Butonul e coral cât imaginea nu e cea a filmului, ca la viteza de redare.
//! Reglajele trec la episodul următor și la altă sursă (`Noctura::picture`), dar
//! nu și la alt film: un film întunecat nu face și următorul mai luminos.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, div, px, rgb, rgba,
};

use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::picture_adjust::{Picture, step, value_text};
use crate::player::PlayerState;
use crate::player_buttons::button;
use crate::player_menu_parts::{heading, title};
use crate::player_mpv::Video;
use crate::theme::{ACCENT, TEXT};

/// Ce reglaj mișcă un rând din panou.
#[derive(Clone, Copy)]
enum Knob {
    Light,
    Contrast,
}

impl Video {
    pub fn set_picture(&self, picture: Picture) {
        self.set("gamma", &picture.light.to_string());
        self.set("contrast", &picture.contrast.to_string());
    }
}

impl PlayerState {
    pub fn set_picture(&mut self, picture: Picture) {
        self.picture = picture;
        if let Some(video) = &self.video {
            video.set_picture(picture);
        }
    }

    fn nudge_picture(&mut self, knob: Knob, up: bool) {
        let mut picture = self.picture;
        match knob {
            Knob::Light => picture.light = step(picture.light, up),
            Knob::Contrast => picture.contrast = step(picture.contrast, up),
        }
        self.set_picture(picture);
    }
}

pub fn picture_button(state: &PlayerState, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let color = match !state.picture.is_plain() || state.picture_menu {
        true => ACCENT,
        false => TEXT,
    };
    let click = cx.listener(|noctura, _: &ClickEvent, _, cx| {
        if let Some(player) = &mut noctura.player {
            let open = !player.picture_menu;
            player.close_panels();
            player.picture_menu = open;
            player.wake();
        }
        cx.notify();
    });
    let label = tr("Imagine").to_string();
    button("player-picture", "player-picture", label, 30., color).on_click(click)
}

/// În același loc ca panoul vitezei; rămâne deschis cât reglezi.
pub fn picture_panel(state: &PlayerState, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let picture = state.picture;
    let mut list = div()
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(title(tr("Imagine")))
        .child(heading(tr("Luminozitate")))
        .child(knob_row(Knob::Light, picture.light, cx))
        .child(heading(tr("Contrast")))
        .child(knob_row(Knob::Contrast, picture.contrast, cx));
    if !picture.is_plain() {
        list = list.child(div().px(px(12.)).pt(px(6.)).child(reset(cx)));
    }
    div()
        .id("player-picture-menu")
        .occlude()
        .absolute()
        .right(px(32.))
        .bottom(px(150.))
        .p(px(12.))
        .rounded(px(12.))
        .bg(rgba(0x111626F2))
        .child(list)
}

fn knob_row(knob: Knob, value: i64, cx: &mut Context<Noctura>) -> Div {
    let ids = match knob {
        Knob::Light => ("player-light-down", "player-light-up"),
        Knob::Contrast => ("player-contrast-down", "player-contrast-up"),
    };
    let shown = div()
        .w(px(72.))
        .flex()
        .justify_center()
        .text_size(px(15.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(TEXT))
        .child(value_text(value));
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .px(px(12.))
        .pb(px(8.))
        .child(nudge(ids.0, "−", knob, false, cx))
        .child(shown)
        .child(nudge(ids.1, "+", knob, true, cx))
}

fn nudge(
    id: &'static str,
    text: &str,
    knob: Knob,
    up: bool,
    cx: &mut Context<Noctura>,
) -> Stateful<Div> {
    let click = cx.listener(move |noctura, _: &ClickEvent, _, cx| {
        if let Some(player) = &mut noctura.player {
            player.nudge_picture(knob, up);
            player.wake();
        }
        cx.notify();
    });
    small_button(id, text.to_string())
        .w(px(36.))
        .text_size(px(18.))
        .on_press(click)
}

fn reset(cx: &mut Context<Noctura>) -> Stateful<Div> {
    let click = cx.listener(|noctura, _: &ClickEvent, _, cx| {
        if let Some(player) = &mut noctura.player {
            player.set_picture(Picture::default());
            player.wake();
        }
        cx.notify();
    });
    small_button("player-picture-reset", tr("Resetează").to_string())
        .px(px(10.))
        .text_size(px(14.))
        .on_press(click)
}

fn small_button(id: &'static str, text: String) -> Stateful<Div> {
    div()
        .id(id)
        .h(px(32.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(8.))
        .bg(rgba(0xFFFFFF14))
        .hover(|s| s.bg(rgba(0xFFFFFF29)))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(TEXT))
        .cursor_pointer()
        .child(text)
}
