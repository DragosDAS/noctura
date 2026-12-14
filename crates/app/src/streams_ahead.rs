//! Cererile de variante făcute dinainte, înainte de „Redă”: pentru filmul din
//! imaginea mare și pentru cardul pe care mouse-ul stă o clipă (`DWELL`). Torrentio
//! răspunde cu 429 la prea multe cereri, așa că o singură cerere e pe drum odată;
//! cât merge ea, se ține minte doar ultima dorință, iar un card doar trecut cu
//! mouse-ul, cum se întâmplă la derularea unui rând, nu cere nimic.

use std::time::Duration;

use noctura_addons::Addon;

/// Cât stă mouse-ul pe un card până îi cerem variantele. Un card trece pe sub
/// mouse în câteva zecimi la derulare; până la un click, omul stă de obicei mai mult.
pub const DWELL: Duration = Duration::from_millis(600);

/// O cerere de făcut: cheia din `streams_cache.rs` și ce se cere.
#[derive(Clone)]
pub struct Wish {
    pub key: String,
    pub kind: String,
    pub id: String,
    pub askers: Vec<Addon>,
}

#[derive(Default)]
pub struct Ahead {
    /// Cardul de sub mouse și al câtelea hover e; un hover mai nou anulează așteptarea.
    resting: Option<String>,
    turn: u64,
    /// Cheia cererii de pe drum, ca a doua cerere pentru același titlu să nu plece.
    asking: Option<String>,
    next: Option<Wish>,
}

impl Ahead {
    /// Mouse-ul a intrat pe card; întoarce numărul cu care se verifică după `DWELL`.
    pub fn rest(&mut self, id: &str) -> u64 {
        self.turn += 1;
        self.resting = Some(id.to_string());
        self.turn
    }

    /// Mouse-ul a ieșit de pe card. Ieșirea de pe cel vechi poate veni după intrarea
    /// pe cel nou, deci nu șterge cardul nou.
    pub fn leave(&mut self, id: &str) {
        if self.resting.as_deref() == Some(id) {
            self.resting = None;
        }
    }

    /// Adevărat dacă mouse-ul a rămas pe card de la hover-ul `turn` încoace.
    pub fn rested(&self, id: &str, turn: u64) -> bool {
        self.turn == turn && self.resting.as_deref() == Some(id)
    }

    pub fn is_asking(&self, key: &str) -> bool {
        self.asking.as_deref() == Some(key)
    }

    /// Cererea de pornit acum, dacă nu e alta pe drum; altfel o ține pe cea mai nouă.
    pub fn want(&mut self, wish: Wish) -> Option<Wish> {
        match &self.asking {
            Some(key) if *key == wish.key => None,
            Some(_) => {
                self.next = Some(wish);
                None
            }
            None => {
                self.asking = Some(wish.key.clone());
                Some(wish)
            }
        }
    }

    /// Cererea de pe drum s-a terminat; întoarce pe cea care o urmează, dacă e.
    pub fn done(&mut self) -> Option<Wish> {
        self.asking = None;
        let next = self.next.take()?;
        self.asking = Some(next.key.clone());
        Some(next)
    }
}
