//! Imaginea mare de pe Acasă ca parte din `Noctura`. Titlul ales rămâne cât timp e
//! încă printre candidați (`hero_pick.rs`), ca imaginea să nu sară la fiecare rând
//! sosit. Altfel îi cerem metadatele următorului candidat; abia când vin știm dacă
//! are o poză destul de mare. Până atunci Acasă arată doar meniul și rândurile.

use gpui::{Context, SharedString};

use crate::catalog::Featured;
use crate::hero_pick::{HeroCandidate, hero_candidates, hero_picture};
use crate::history::watched;
use crate::noctura::Noctura;
use crate::title_meta::Meta;

/// Candidatul încercat acum și cei care n-au avut poză. `fresh` cere alt titlu
/// decât cel de acum: Acasă s-a reîmprospătat (`noctura_tabs.rs`).
#[derive(Default)]
pub struct HeroState {
    pub asking: Option<HeroCandidate>,
    pub tried: Vec<SharedString>,
    pub fresh: bool,
}

impl Noctura {
    pub fn pick_featured(&mut self, cx: &mut Context<Self>) {
        let candidates = hero_candidates(&self.shelves, self.home_seed);
        let current = self
            .featured
            .as_ref()
            .map(|featured| featured.item.id.clone());
        if !self.hero.fresh && self.keep_featured(&candidates) {
            return;
        }
        for candidate in candidates {
            let same = current.as_ref() == Some(&candidate.item.id);
            if same || self.hero.tried.contains(&candidate.item.id) {
                continue;
            }
            let asking = self.hero.asking.as_ref();
            if asking.is_some_and(|asking| asking.item.id == candidate.item.id) {
                return;
            }
            let item = candidate.item.clone();
            self.hero.asking = Some(candidate);
            self.fetch_meta(&item, cx);
            return;
        }
    }

    /// Din `meta_ready`: metadatele candidatului au sosit (sau n-au venit deloc).
    pub fn hero_meta_ready(&mut self, id: &str, meta: &Option<Meta>, cx: &mut Context<Self>) {
        if let Some(featured) = &mut self.featured
            && featured.item.id.as_ref() == id
            && meta.is_some()
        {
            featured.meta = meta.clone();
        }
        let Some(candidate) = self
            .hero
            .asking
            .take_if(|asking| asking.item.id.as_ref() == id)
        else {
            return;
        };
        let Some(picture) = hero_picture(&candidate.item, meta.as_ref()) else {
            eprintln!("noctura: imaginea mare: {id} n-are poză mare, trec mai departe");
            self.hero.tried.push(candidate.item.id);
            self.pick_featured(cx);
            return;
        };
        eprintln!(
            "noctura: imaginea mare: {} ({:?})",
            candidate.item.name, picture
        );
        let watched = self
            .library
            .as_ref()
            .and_then(|library| watched(library, id));
        self.hero.fresh = false;
        // Filmul din imaginea mare e cel mai des pornit: variantele lui se cer de acum.
        self.want_streams(&candidate.item, cx);
        self.featured = Some(Featured {
            item: candidate.item,
            kicker: candidate.kicker,
            picture,
            meta: meta.clone(),
            watched,
        });
    }

    /// Titlul de acum rămâne cât timp e încă pe Acasă, ca imaginea să nu sară la
    /// fiecare rând sosit. Eticheta e numele rândului: după schimbarea limbii se
    /// traduce din nou.
    fn keep_featured(&mut self, candidates: &[HeroCandidate]) -> bool {
        let Some(featured) = &mut self.featured else {
            return false;
        };
        for candidate in candidates {
            if candidate.item.id == featured.item.id {
                featured.kicker = candidate.kicker.clone();
                return true;
            }
        }
        let id = featured.item.id.clone();
        self.shelves
            .iter()
            .any(|shelf| shelf.cards.iter().any(|card| card.item.id == id))
    }
}
