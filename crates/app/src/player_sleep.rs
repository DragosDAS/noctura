//! Butonul cu luna din rândul de comenzi și panoul lui: oprirea la ora de somn
//! (`sleep_timer.rs`), ca la viteza de redare. Cât e pornită, butonul e coral, iar
//! eticheta lui și panoul spun cât a mai rămas.

use gpui::{
    ClickEvent, Context, Div, InteractiveElement, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, div, px, rgba,
};

use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::player::PlayerState;
use crate::player_buttons::button;
use crate::player_menu_parts::{column, heading, line, title};
use crate::sleep_timer::{MINUTES, Sleep, SleepChoice, left_text};
use crate::theme::{ACCENT, TEXT};

pub fn sleep_button(
    state: &PlayerState,
    sleep: &Sleep,
    cx: &mut Context<Noctura>,
) -> Stateful<Div> {
    let color = match sleep.on() || state.sleep_menu {
        true => ACCENT,
        false => TEXT,
    };
    let click = cx.listener(|noctura, _: &ClickEvent, _, cx| {
        if let Some(player) = &mut noctura.player {
            let open = !player.sleep_menu;
            player.close_panels();
            player.sleep_menu = open;
            player.wake();
        }
        cx.notify();
    });
    let label = match status(state, sleep) {
        Some(status) => status,
        None => tr("Oprire automată").to_string(),
    };
    button("player-sleep", "player-sleep", label, 26., color).on_click(click)
}

/// În același loc ca celelalte panouri; alegerea îl închide.
pub fn sleep_panel(state: &PlayerState, sleep: &Sleep, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let mut list = column("player-sleep-list", 420.).child(title(tr("Oprire automată")));
    if let Some(status) = status(state, sleep) {
        list = list.child(heading(&status));
    }
    let mut choices = vec![(SleepChoice::Off, tr("Oprit").to_string())];
    for minutes in MINUTES {
        let label = tr("{} min").replace("{}", &minutes.to_string());
        choices.push((SleepChoice::Minutes(minutes), label));
    }
    // Un film se oprește oricum la final; doar la un serial ar porni altceva după.
    if state.item.episode.is_some() {
        let label = tr("După episodul ăsta").to_string();
        choices.push((SleepChoice::AfterEpisode, label));
    }
    for (index, (choice, label)) in choices.into_iter().enumerate() {
        let color = match sleep.choice == choice {
            true => ACCENT,
            false => TEXT,
        };
        let pick = cx.listener(move |noctura, _: &ClickEvent, _, cx| {
            if let Some(player) = &mut noctura.player {
                player.sleep_menu = false;
                player.wake();
            }
            noctura.choose_sleep(choice, cx);
        });
        let row = line(("player-sleep-choice", index), label, color);
        list = list.child(row.on_press(pick));
    }
    div()
        .id("player-sleep-menu")
        .occlude()
        .absolute()
        .right(px(32.))
        .bottom(px(150.))
        .p(px(12.))
        .rounded(px(12.))
        .bg(rgba(0x111626F2))
        .child(list)
}

/// „Se oprește în 23 min”, pe buton și în panou; `None` cât e oprită.
fn status(state: &PlayerState, sleep: &Sleep) -> Option<String> {
    if sleep.choice == SleepChoice::AfterEpisode {
        return Some(tr("Se oprește la finalul episodului").to_string());
    }
    let now = std::time::Instant::now();
    let left = sleep.seconds_left(now, state.position(), state.duration())?;
    Some(tr("Se oprește în {}").replace("{}", &left_text(left)))
}
