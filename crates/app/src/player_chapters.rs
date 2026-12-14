//! Capitolele în player: Shift+→ și Shift+← sar la începutul capitolului următor
//! sau al celui curent (regula e în `chapter_steps.rs`), cu numele capitolului
//! scurt în mijlocul ecranului (`player_hud.rs`), iar bara de progres arată unde
//! încep (`player_progress.rs`). Un film fără capitole, sau ultimul capitol la
//! Shift+→, sare 10 s ca înainte: Shift+săgeată făcea asta până acum, iar o tastă
//! care pare că nu merge e mai rea decât una care face lucrul obișnuit.

use std::time::Instant;

use noctura_core::chapter_steps::{chapter_marks, next_chapter, previous_chapter};

use crate::chapters::Chapter;
use crate::lang::tr;
use crate::player::PlayerState;

/// Mesajul scurt de după un salt la alt capitol.
#[derive(Default)]
pub struct ChapterHud {
    pub at: Option<Instant>,
    pub text: String,
    pub forward: bool,
}

impl PlayerState {
    /// Shift+→: începutul capitolului următor.
    pub fn next_chapter(&mut self) {
        let chapters = self.chapters();
        match next_chapter(&chapters, self.position()) {
            Some(index) => self.go_to_chapter(index, true),
            None => self.skip(10.),
        }
    }

    /// Shift+←: începutul capitolului curent sau al celui dinainte.
    pub fn previous_chapter(&mut self) {
        let chapters = self.chapters();
        match previous_chapter(&chapters, self.position()) {
            Some(index) => self.go_to_chapter(index, false),
            None => self.skip(-10.),
        }
    }

    /// Unde încep capitolele, ca fracțiuni din film; gol fără capitole.
    pub fn chapter_marks(&self) -> Vec<f32> {
        chapter_marks(&self.chapters(), self.duration())
    }

    fn go_to_chapter(&mut self, index: usize, forward: bool) {
        let chapters = self.chapters();
        let Some(chapter) = chapters.get(index) else {
            return;
        };
        self.skip(chapter.time - self.position());
        // Multe fișiere au capitole fără nume; atunci arătăm numărul, de la 1.
        let text = match chapter.title.trim() {
            "" => tr("Capitolul {}").replace("{}", &(index + 1).to_string()),
            title => title.to_string(),
        };
        self.chapter_hud = ChapterHud {
            at: Some(Instant::now()),
            text,
            forward,
        };
    }

    fn chapters(&self) -> Vec<Chapter> {
        match &self.video {
            Some(video) => video.chapters(),
            None => Vec::new(),
        }
    }
}
