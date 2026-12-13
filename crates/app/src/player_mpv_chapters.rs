//! Capitolele filmului din mpv (`chapter-list`), ca la celelalte proprietăți
//! urmărite: prin evenimente, nu prin citire directă (`player_mpv_watch.rs`
//! spune de ce). Cerută ca text, lista vine de la mpv în JSON.

use std::ffi::{CStr, c_char};

use crate::chapters::{Chapter, parse};
use crate::player_mpv::Video;
use crate::player_mpv_ffi::*;

/// Numărul cu care recunoaștem evenimentele listei; cele din `WATCHED` sunt mai mici.
pub const CHAPTER_LIST: u64 = 100;

/// SAFETY: `mpv` e un player inițializat.
pub unsafe fn watch_chapters(mpv: *mut MpvHandle) {
    unsafe { mpv_observe_property(mpv, CHAPTER_LIST, c"chapter-list".as_ptr(), FORMAT_STRING) };
}

impl Video {
    /// Capitolele filmului deschis; goală până le află mpv sau dacă nu are.
    pub fn chapters(&self) -> Vec<Chapter> {
        self.take_events();
        self.chapters.borrow().clone()
    }

    pub(crate) fn note_chapters(&self, property: &MpvEventProperty) {
        if property.format != FORMAT_STRING || property.data.is_null() {
            return;
        }
        // SAFETY: la `FORMAT_STRING`, `data` arată spre un `char*` valid cât evenimentul.
        let text = unsafe { CStr::from_ptr(*(property.data as *const *const c_char)) };
        let chapters = parse(&text.to_string_lossy());
        if !chapters.is_empty() {
            eprintln!("noctura: filmul are {} capitole", chapters.len());
        }
        self.chapters.replace(chapters);
    }
}
