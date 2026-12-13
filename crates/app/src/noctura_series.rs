//! Fereastra unui serial ca parte din `Noctura`: deschiderea (de pe ecranul Seriale
//! sau din detaliile unui titlu, cu metadatele pe care le are deja), închiderea,
//! metadatele care sosesc mai târziu și progresul episoadelor din istoric.

use gpui::{Context, Window};

use crate::catalog::Item;
use crate::history::source_of;
use crate::noctura::{Noctura, Screen};
use crate::series_show::Show;
use crate::title_meta::Meta;

impl Noctura {
    /// `meta`, dacă se știe deja (din detalii); altfel se cere acum.
    pub fn open_show(
        &mut self,
        item: Item,
        meta: Option<Meta>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.screen != Screen::Series {
            self.go(Screen::Series, window, cx);
        }
        let mut show = Show::new(item.clone(), meta);
        // Același serial, deschis din nou: metadatele de data trecută ajung.
        if let Some(old) = self.series.show.take()
            && old.item.id == item.id
            && show.meta.is_none()
        {
            show.meta = old.meta;
            show.loaded = old.loaded;
        }
        let loaded = show.loaded;
        self.series.show = Some(show);
        self.refresh_series_seen();
        self.pick_resume_season();
        self.series.open = Some(self.visit);
        self.menu = None;
        window.focus(&self.series.focus);
        match loaded {
            true => self.fetch_show_pictures(cx),
            false => self.fetch_meta(&item, cx),
        }
        cx.notify();
    }

    pub fn close_series(&mut self, cx: &mut Context<Self>) {
        self.series.open = None;
        // Ca la detalii: un „De la început” care aștepta sursele se uită.
        self.start_over = None;
        cx.notify();
    }

    /// Din `meta_ready`: metadatele serialului deschis au sosit.
    pub fn series_meta_ready(&mut self, id: &str, meta: &Option<Meta>, cx: &mut Context<Self>) {
        let Some(show) = &mut self.series.show else {
            return;
        };
        if show.item.id.as_ref() != id || show.loaded {
            return;
        }
        show.meta = meta.clone();
        show.loaded = true;
        self.pick_resume_season();
        self.fetch_show_pictures(cx);
        self.start_show_soon(cx);
    }

    /// Progresul episoadelor; se reface și după ieșirea din player.
    pub fn refresh_series_seen(&mut self) {
        let (Some(library), Some(show)) = (&self.library, &mut self.series.show) else {
            return;
        };
        match library.episodes_seen(source_of(&show.item), &show.item.id) {
            Ok(seen) => show.seen = seen,
            Err(error) => eprintln!("noctura: nu pot citi episoadele văzute: {error:#}"),
        }
    }

    /// Fereastra se deschide la sezonul episodului de la care continui.
    fn pick_resume_season(&mut self) {
        let Some(show) = &self.series.show else {
            return;
        };
        let resume = show
            .resume_index()
            .and_then(|index| show.episodes().get(index));
        self.series.season = match resume {
            Some(episode) => episode.season,
            None => 1,
        };
    }

    /// Fundalul de la Cinemeta și imaginile mici ale episodelor.
    fn fetch_show_pictures(&self, cx: &mut Context<Self>) {
        let Some(meta) = self
            .series
            .show
            .as_ref()
            .and_then(|show| show.meta.as_ref())
        else {
            return;
        };
        let mut urls = Vec::new();
        if let Some(background) = &meta.background {
            urls.push(background.clone());
        }
        for episode in &meta.episodes {
            if let Some(thumbnail) = &episode.thumbnail {
                urls.push(thumbnail.clone());
            }
        }
        self.fetch_pictures(urls, cx);
    }
}
