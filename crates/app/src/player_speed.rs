//! Viteza de redare, ca pe Netflix: un buton în rândul de comenzi deschide un
//! panou cu 0.5× … 2×. Butonul e coral cât viteza nu e cea normală. mpv păstrează
//! tonul vocilor la orice viteză, iar subtitrările merg odată cu filmul.

use gpui::{
    ClickEvent, Context, Div, InteractiveElement, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, div, px, rgba,
};

use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::player::PlayerState;
use crate::player_buttons::button;
use crate::player_menu_parts::{column, line, title};
use crate::theme::{ACCENT, TEXT};

const SPEEDS: [f64; 6] = [0.5, 0.75, 1., 1.25, 1.5, 2.];

impl PlayerState {
    pub fn set_speed(&mut self, speed: f64) {
        self.speed = speed;
        if let Some(video) = &self.video {
            video.set_speed(speed);
        }
    }

    /// Închide panourile din dreapta; deschis rămâne cel mult unul.
    pub fn close_panels(&mut self) {
        self.stats = false;
        self.episodes = false;
        self.subs_menu = false;
        self.sources_menu = false;
        self.speed_menu = false;
        self.picture_menu = false;
    }
}

pub fn speed_button(state: &PlayerState, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let color = match state.speed != 1. || state.speed_menu {
        true => ACCENT,
        false => TEXT,
    };
    let click = cx.listener(|noctura, _: &ClickEvent, _, cx| {
        if let Some(player) = &mut noctura.player {
            let open = !player.speed_menu;
            player.close_panels();
            player.speed_menu = open;
            player.wake();
        }
        cx.notify();
    });
    let label = tr("Viteza de redare").to_string();
    button("player-speed", "player-speed", label, 30., color).on_click(click)
}

/// În același loc ca celelalte panouri; alegerea îl închide.
pub fn speed_panel(state: &PlayerState, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let mut list = column("player-speed-list", 400.).child(title(tr("Viteza de redare")));
    for (index, speed) in SPEEDS.into_iter().enumerate() {
        let color = match state.speed == speed {
            true => ACCENT,
            false => TEXT,
        };
        let pick = cx.listener(move |noctura, _: &ClickEvent, _, cx| {
            if let Some(player) = &mut noctura.player {
                player.set_speed(speed);
                player.speed_menu = false;
                player.wake();
            }
            cx.notify();
        });
        let row = line(("player-speed-choice", index), speed_label(speed), color);
        list = list.child(row.on_press(pick));
    }
    div()
        .id("player-speed-menu")
        .occlude()
        .absolute()
        .right(px(32.))
        .bottom(px(150.))
        .p(px(12.))
        .rounded(px(12.))
        .bg(rgba(0x111626F2))
        .child(list)
}

/// „1× (normală)”, „1.5×”.
fn speed_label(speed: f64) -> String {
    match speed == 1. {
        true => tr("1× (normală)").to_string(),
        false => format!("{speed}×"),
    }
}
