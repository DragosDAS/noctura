//! Mersul din capitol în capitol, ca în celelalte playere: Shift+→ duce la începutul
//! capitolului următor, Shift+← la începutul celui curent sau, dacă abia a început,
//! la cel dinainte. Tot de aici vin semnele de pe bara de progres. Regula e aceeași
//! pe telefon și pe calculator, de aceea stă aici.

use crate::chapters::Chapter;

/// Cât de aproape de începutul unui capitol socotim că suntem chiar la el. După un
/// salt, mpv poate raporta poziția cu o fracțiune de secundă înainte de capitol;
/// fără marjă, Shift+→ ar duce iar în același loc.
const AT_START: f64 = 0.5;

/// Cât din capitol trebuie să fi trecut ca Shift+← să ducă la începutul lui, nu la
/// capitolul dinainte: ca la piesele dintr-un album.
pub const RESTART_AFTER: f64 = 3.;

/// Capitolul următor după `position`; `None` dacă suntem în ultimul.
pub fn next_chapter(chapters: &[Chapter], position: f64) -> Option<usize> {
    for (index, chapter) in chapters.iter().enumerate() {
        if chapter.time > position + AT_START {
            return Some(index);
        }
    }
    None
}

/// Unde duce Shift+←: începutul capitolului curent sau al celui dinainte. `None`
/// dacă poziția e înaintea primului capitol.
pub fn previous_chapter(chapters: &[Chapter], position: f64) -> Option<usize> {
    let mut current = None;
    for (index, chapter) in chapters.iter().enumerate() {
        if chapter.time <= position + AT_START {
            current = Some(index);
        }
    }
    let index = current?;
    if position - chapters[index].time > RESTART_AFTER || index == 0 {
        return Some(index);
    }
    Some(index - 1)
}

/// Unde încep capitolele pe bara de progres, ca fracțiuni din film. Fără semne la
/// un singur capitol (e tot filmul) și nici la începutul filmului, unde nu despart nimic.
pub fn chapter_marks(chapters: &[Chapter], duration: f64) -> Vec<f32> {
    let mut marks = Vec::new();
    if chapters.len() < 2 || duration <= 0. {
        return marks;
    }
    for chapter in chapters {
        if chapter.time > 0. && chapter.time < duration {
            marks.push((chapter.time / duration) as f32);
        }
    }
    marks
}
