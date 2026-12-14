//! Bara de progres a playerului, între timpul trecut și cel rămas. Pe lângă cât
//! s-a vizionat (coral), arată și ce s-a descărcat deja (alb estompat): acolo se
//! poate sări fără așteptare. Un click oriunde pe bară sare în acel punct. Unde
//! filmul are capitole, bara are mici tăieturi la începutul lor (`player_chapters.rs`).

use gpui::{
    Context, Div, InteractiveElement, MouseButton, MouseDownEvent, ParentElement, Styled, Window,
    div, px, relative, rgb, rgba,
};

use crate::noctura::Noctura;
use crate::player::PlayerState;
use crate::theme::ACCENT;

/// Lățimea etichetelor de timp; fixă, ca bara să nu tremure când se schimbă cifrele.
const LABEL: f32 = 64.;
/// Marginea laterală a barei de jos și spațiul dintre etichete și bară.
const EDGE: f32 = 32.;
const GAP: f32 = 16.;

pub fn progress_row(state: &PlayerState, cx: &mut Context<Noctura>) -> Div {
    let now = state.position();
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

fn track(state: &PlayerState, cx: &mut Context<Noctura>) -> Div {
    let played = fraction(state.position(), state.duration());
    let seek = cx.listener(|noctura, event: &MouseDownEvent, window, cx| {
        let at = click_fraction(f32::from(event.position.x), window);
        if let Some(player) = &mut noctura.player {
            player.seek_fraction(at);
        }
        cx.notify();
    });

    let mut bar = div()
        .relative()
        .flex_1()
        .h(px(20.))
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, seek)
        .child(line(0., 1.).bg(rgba(0xFFFFFF33)));
    for (start, end) in state.buffered() {
        bar = bar.child(line(start, end).bg(rgba(0xFFFFFF80)));
    }
    bar = bar.child(line(0., played).bg(rgb(ACCENT)));
    for mark in state.chapter_marks() {
        bar = bar.child(chapter_mark(mark));
    }
    bar.child(knob(played))
}

/// O tăietură în linie la începutul unui capitol, ca pe YouTube: se vede și pe
/// partea vizionată, și pe cea rămasă, fără să acopere bulina.
fn chapter_mark(at: f32) -> Div {
    div()
        .absolute()
        .top(px(8.))
        .left(relative(at.clamp(0., 1.)))
        .ml(px(-1.5))
        .w(px(3.))
        .h(px(4.))
        .bg(rgba(0x000000B3))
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

/// Unde cade click-ul pe bară, ca fracțiune. Bara începe după marginea și
/// eticheta din stânga și se termină înaintea celor din dreapta.
fn click_fraction(x: f32, window: &Window) -> f32 {
    let start = EDGE + LABEL + GAP;
    let width = f32::from(window.viewport_size().width) - 2. * start;
    ((x - start) / width).clamp(0., 1.)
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
