//! Bara de progres a playerului, între timpul trecut și cel rămas. Pe lângă cât
//! s-a vizionat (coral), arată și ce s-a descărcat deja (alb estompat): acolo se
//! poate sări fără așteptare. Un click oriunde pe bară sare în acel punct; tragerea
//! mută bulina și sare când dai drumul (`player_seek_drag.rs`), iar deasupra barei
//! se vede ora de sub mouse (`player_seek_time.rs`).

use gpui::{
    Context, Div, InteractiveElement, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    ParentElement, Stateful, StatefulInteractiveElement, Styled, div, px, relative, rgb, rgba,
};

use crate::noctura::Noctura;
use crate::player::PlayerState;
use crate::player_seek_drag::{follow_mouse, press, release};
use crate::player_seek_time::seek_time;
use crate::theme::ACCENT;

/// Lățimea etichetelor de timp; fixă, ca bara să nu tremure când se schimbă cifrele.
const LABEL: f32 = 64.;
/// Marginea laterală a barei de jos și spațiul dintre etichete și bară.
const EDGE: f32 = 32.;
const GAP: f32 = 16.;

pub fn progress_row(state: &PlayerState, cx: &mut Context<Noctura>) -> Div {
    let now = shown_position(state);
    let left = (state.duration() - now).max(0.);
    div()
        .flex()
        .items_center()
        .gap(px(GAP))
        .text_size(px(15.))
        .child(div().w(px(LABEL)).child(clock(now)))
        .child(track(state, cx))
        .child(
            div()
                .w(px(LABEL))
                .text_right()
                .child(format!("−{}", clock(left))),
        )
}

/// Cât tragi de bară, etichetele și bulina arată unde ajungi, nu unde e filmul.
fn shown_position(state: &PlayerState) -> f64 {
    match state.seek_drag {
        Some(at) => state.duration() * at as f64,
        None => state.position(),
    }
}

fn track(state: &PlayerState, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let played = fraction(shown_position(state), state.duration());
    let mut bar = div()
        .id("player-seek")
        .relative()
        .flex_1()
        .h(px(20.))
        .cursor_pointer()
        .child(line(0., 1.).bg(rgba(0xFFFFFF33)));
    bar = listen(bar, cx);
    for (start, end) in state.buffered() {
        bar = bar.child(line(start, end).bg(rgba(0xFFFFFF80)));
    }
    bar = bar
        .child(line(0., played).bg(rgb(ACCENT)))
        .child(knob(played))
        .children(seek_time(state));
    if state.seek_drag.is_some() {
        bar = bar.child(follow_mouse(cx));
    }
    bar
}

/// Apăsarea, ridicarea (pe bară sau oriunde altundeva) și mouse-ul de deasupra.
fn listen(bar: Stateful<Div>, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let down = cx.listener(|noctura, event: &MouseDownEvent, window, cx| {
        press(noctura, f32::from(event.position.x), window);
        cx.notify();
    });
    let up = cx.listener(|noctura, _: &MouseUpEvent, _, cx| {
        release(noctura);
        cx.notify();
    });
    let up_out = cx.listener(|noctura, _: &MouseUpEvent, _, cx| {
        release(noctura);
        cx.notify();
    });
    let hover = cx.listener(|noctura, event: &MouseMoveEvent, window, cx| {
        let width = f32::from(window.viewport_size().width);
        let at = bar_fraction(f32::from(event.position.x), width);
        if let Some(player) = &mut noctura.player {
            player.seek_hover = Some(at);
        }
        cx.notify();
    });
    let leave = cx.listener(|noctura, hovered: &bool, _, cx| {
        if let Some(player) = &mut noctura.player
            && !*hovered
        {
            player.seek_hover = None;
        }
        cx.notify();
    });
    bar.on_mouse_down(MouseButton::Left, down)
        .on_mouse_up(MouseButton::Left, up)
        .on_mouse_up_out(MouseButton::Left, up_out)
        .on_mouse_move(hover)
        .on_hover(leave)
}

/// O bucată din bară, de la `start` la `end` (fracțiuni din film).
fn line(start: f32, end: f32) -> Div {
    div()
        .absolute()
        .top(px(8.))
        .left(relative(start.clamp(0., 1.)))
        .w(relative((end - start).clamp(0., 1.)))
        .h(px(4.))
        .rounded_full()
}

fn knob(played: f32) -> Div {
    div()
        .absolute()
        .top(px(2.))
        .left(relative(played))
        .ml(px(-8.))
        .size(px(16.))
        .rounded_full()
        .bg(rgb(ACCENT))
}

/// Unde cade mouse-ul pe bară, ca fracțiune, într-o fereastră lată de `width`. Bara
/// începe după marginea și eticheta din stânga și se termină înaintea celor din dreapta.
pub fn bar_fraction(x: f32, width: f32) -> f32 {
    let start = EDGE + LABEL + GAP;
    let length = width - 2. * start;
    if length <= 0. {
        return 0.;
    }
    ((x - start) / length).clamp(0., 1.)
}

fn fraction(part: f64, whole: f64) -> f32 {
    match whole > 0. {
        true => (part / whole).clamp(0., 1.) as f32,
        false => 0.,
    }
}

/// Timpul ca „6:12” sau, peste o oră, „1:02:45”; îl folosesc și textele din `watched.rs`.
pub fn clock(seconds: f64) -> String {
    let total = seconds.max(0.) as u64;
    let (hours, minutes, secs) = (total / 3600, total / 60 % 60, total % 60);
    match hours {
        0 => format!("{minutes}:{secs:02}"),
        _ => format!("{hours}:{minutes:02}:{secs:02}"),
    }
}
