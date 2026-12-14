//! Variantele de redare ale titlului deschis, de la add-on-urile de stream-uri:
//! ce scrie add-on-ul despre fiecare (calitatea, mărimea) și ce se face la click.
//! Un titlu de pe archive.org are oricum varianta lui; acestea vin pe lângă.

use crate::catalog::Item;
use crate::episode_ref::EpisodeRef;
use crate::versions_ask::Answer;

// Varianta însăși e comună cu telefonul (`noctura-core`), ca alegerea din `pick`.
pub use noctura_core::version::Version;

#[derive(Default)]
pub struct Versions {
    /// Id-ul cerut add-on-urilor (al episodului, la seriale); un răspuns pentru alt
    /// id, venit după ce s-a ales alt episod, se aruncă.
    pub asked_for: String,
    /// Câte add-on-uri pornite știu să dea stream-uri pentru titlu.
    pub asked: usize,
    pub loading: bool,
    pub list: Vec<Version>,
    /// Cheia variantei alese de om pentru titlu (`noctura_chosen.rs`), ca rândul ei
    /// să se vadă altfel în listă.
    pub chosen: Option<String>,
    /// Calitatea preferată când s-au cerut variantele (`noctura_quality.rs`).
    pub preferred: u32,
    /// Treapta aleasă din pastilele de deasupra listei (`details_quality.rs`);
    /// `None` până alege omul, iar atunci se arată treapta preferată.
    pub filter: Option<u32>,
    /// Câte rânduri s-au adăugat cu „Arată încă” peste primele (`details_more.rs`).
    pub extra: usize,
    /// Cheia variantei pe care o alege Noctura, arătată în locul listei (`details_pick.rs`).
    pub best: Option<String>,
    /// Lista întreagă se vede doar după „Altă sursă”; altfel ar fi zeci de rânduri
    /// de citit pentru o alegere pe care o face oricum aplicația.
    pub open: bool,
    /// Răspunsurile venite până acum, câte unul de la fiecare add-on (`versions_ask.rs`).
    pub answers: Vec<Answer>,
    /// A venit primul răspuns cu variante, deci a pornit așteptarea celorlalte
    /// (`versions_wait.rs`).
    pub waiting_rest: bool,
    /// Așteptarea s-a terminat: „Redă” pornește cu ce a venit, fără cele întârziate.
    pub grace_over: bool,
    /// Lista arătată e din memorie (`streams_cache.rs`); cererea de pe fundal o
    /// înlocuiește doar când au răspuns toate add-on-urile.
    pub cached: bool,
}

/// Titlul cu varianta aleasă, gata de dat la `Noctura::play`; la un episod, playerul
/// și istoricul știu și care e („Flash Gordon · S1 E4”).
pub fn with_version(item: &Item, version: &Version, episode: Option<EpisodeRef>) -> Item {
    let mut chosen = item.clone();
    chosen.stream = Some(version.play.clone());
    chosen.episode = episode;
    chosen
}
