//! Intrarea într-un profil: datele lui (gusturile, istoricul, „Lista mea”, limba
//! și căutările recente) se citesc din folderul lui, iar Acasă se face din nou, ca la o pornire.
//! Categoriile aduse pentru profilul de dinainte pleacă: la copii ar fi nepotrivite.

use gpui::{Context, Window};

use crate::history::open_library;
use crate::lang;
use crate::my_list_disk;
use crate::noctura::{Noctura, Screen};
use crate::noctura_hero::HeroState;
use crate::recent_searches_disk;
use crate::taste::{read_taste, save_taste};
use crate::viewer::Viewers;
use crate::viewer_path::{noctura_root, set_folder};
use crate::viewers_disk::{folder_of, load, save};

/// La pornire: profilurile și folderul celui folosit ultima dată.
pub fn use_last_viewer() -> Viewers {
    let viewers = load(&noctura_root());
    set_folder(folder_of(&noctura_root(), viewers.now()));
    lang::load();
    viewers
}

impl Noctura {
    pub fn use_viewer(&mut self, id: u32, window: &mut Window, cx: &mut Context<Self>) {
        self.viewers.all.current = id;
        save(&noctura_root(), &self.viewers.all);
        self.reload_viewer(cx);
        self.viewers.entered = true;
        self.go(Screen::Home, window, cx);
    }

    /// Citește din nou datele profilului `current` și reface rândurile.
    pub fn reload_viewer(&mut self, cx: &mut Context<Self>) {
        // Gusturile de dinainte se scriu cât folderul e încă al profilului lor.
        save_taste(&self.taste);
        set_folder(folder_of(&noctura_root(), self.viewers.all.now()));
        lang::load();
        self.taste = read_taste();
        self.my_list = my_list_disk::load();
        self.library = open_library();
        self.sync_profile_entered();
        self.viewers.unlocked = None;
        self.viewers.managing = false;
        self.viewers.waiting.clear();
        self.viewers.allowed.clear();
        self.movies.discover.clear();
        self.movies.picked = None;
        self.featured = None;
        self.hero = HeroState::default();
        self.search.query.text.clear();
        self.search.results.clear();
        self.search.asked.clear();
        self.search.recent = recent_searches_disk::load();
        self.refresh_shelves();
        self.fetch_shelf_thumbs(cx);
        self.discover(cx);
    }

    /// Profilul de acum e „Copii”: vezi `kids.rs`.
    pub fn kids(&self) -> bool {
        self.viewers.all.now().kids
    }
}
