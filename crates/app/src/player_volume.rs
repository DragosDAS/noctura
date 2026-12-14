//! Butonul de volum și glisorul lui. Click pe buton oprește sau pornește sunetul;
//! cu mouse-ul deasupra sau câteva secunde după o atingere, alături alunecă un
//! glisor de 150 px, pe care un click sau o tragere alege volumul: primii 100 px
//! până la 100%, cum erau, iar după semnul mic, amplificarea până la 150%
//! (`volume_boost.rs`).

use gpui::{
    Context, Div, InteractiveElement, MouseButton, MouseDownEvent, MouseMoveEvent, ParentElement,
    Stateful, StatefulInteractiveElement, Styled, div, px, relative, rgb, rgba,
};

use crate::anim::slide_in;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::player::PlayerState;
use crate::player_buttons::player_button;
use crate::theme::ACCENT;
use crate::volume_boost::{normal_mark, slider_level, slider_volume};

/// Unde începe glisorul pe orizontală: marginea barei (32), trei butoane de 52
/// cu spațiile lor de 12 și butonul de volum. Rândul de comenzi are mereu aceeași
/// formă, deci poziția e fixă și nu trebuie măsurată.
const SLIDER_LEFT: f32 = 32. + 4. * (52. + 12.);
const SLIDER_WIDTH: f32 = 150.;

pub fn volume_control(state: &PlayerState, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let hover = cx.listener(|noctura, hovered: &bool, _, cx| {
        if let Some(player) = &mut noctura.player {
            player.hover_volume(*hovered);
        }
        cx.notify();
    });
    let icon = state.volume_icon();
    let mut group = div()
        .id("player-volume-group")
        .flex()
        .items_center()
        .gap(px(12.))
        .on_hover(hover)
        .child(player_button(
            "player-volume",
            icon,
            sound_label(state),
            30.,
            PlayerState::mute_and_reveal,
            cx,
        ));
    if state.volume_shown() {
        let id = ("player-volume-slider", state.volume_opened);
        group = group.child(slide_in(id, -16., slider(state, cx)));
    }
    group
}

fn sound_label(state: &PlayerState) -> String {
    let label = match state.muted {
        true => tr("Pornește sunetul (M)"),
        false => tr("Oprește sunetul (M)"),
    };
    label.to_string()
}

fn slider(state: &PlayerState, cx: &mut Context<Noctura>) -> Div {
    let level = match state.muted {
        true => 0.,
        false => slider_level(state.volume),
    };
    let press = cx.listener(|noctura, event: &MouseDownEvent, _, cx| {
        set_from_mouse(noctura, f32::from(event.position.x));
        cx.notify();
    });
    // Tragerea cu butonul apăsat schimbă volumul continuu.
    let drag = cx.listener(|noctura, event: &MouseMoveEvent, _, cx| {
        if event.pressed_button == Some(MouseButton::Left) {
            set_from_mouse(noctura, f32::from(event.position.x));
            cx.notify();
        }
    });
    div()
        .relative()
        .w(px(SLIDER_WIDTH))
        .h(px(20.))
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, press)
        .on_mouse_move(drag)
        .child(bar(1.).bg(rgba(0xFFFFFF33)))
        .child(bar(level).bg(rgb(ACCENT)))
        .child(normal_tick())
        .child(
            div()
                .absolute()
                .top(px(4.))
                .left(relative(level))
                .ml(px(-6.))
                .size(px(12.))
                .rounded_full()
                .bg(rgb(ACCENT)),
        )
}

/// Semnul de 100%, ca să se vadă de unde începe amplificarea.
fn normal_tick() -> Div {
    div()
        .absolute()
        .top(px(5.))
        .left(relative(normal_mark()))
        .ml(px(-1.))
        .w(px(2.))
        .h(px(10.))
        .rounded_full()
        .bg(rgba(0xFFFFFF99))
}

fn bar(level: f32) -> Div {
    div()
        .absolute()
        .top(px(8.))
        .left_0()
        .w(relative(level))
        .h(px(4.))
        .rounded_full()
}

fn set_from_mouse(noctura: &mut Noctura, x: f32) {
    if let Some(player) = &mut noctura.player {
        player.set_volume(slider_volume((x - SLIDER_LEFT) / SLIDER_WIDTH));
        player.reveal_volume();
        player.wake();
    }
}
