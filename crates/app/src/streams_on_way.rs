//! Răspunsurile unei cereri de variante încă pe drum, pe cheia din `streams_cache.rs`.
//! O fereastră de detalii deschisă cât merge cererea (făcută dinainte, de exemplu)
//! ia de aici ce a sosit deja și așteaptă restul, fără să întrebe a doua oară
//! aceleași add-on-uri; la sfârșit, toate răspunsurile intră în memorie.

use crate::versions_ask::Answer;

#[derive(Default)]
pub struct OnTheWay {
    asking: Vec<(String, Vec<Answer>)>,
}

impl OnTheWay {
    pub fn start(&mut self, key: &str) {
        if !self.has(key) {
            self.asking.push((key.to_string(), Vec::new()));
        }
    }

    pub fn has(&self, key: &str) -> bool {
        self.so_far(key).is_some()
    }

    /// Ce a sosit până acum; nimic dacă cererea nu e pe drum.
    pub fn so_far(&self, key: &str) -> Option<Vec<Answer>> {
        for (asked, answers) in &self.asking {
            if asked == key {
                return Some(answers.clone());
            }
        }
        None
    }

    pub fn add(&mut self, key: &str, answer: Answer) {
        for (asked, answers) in &mut self.asking {
            if asked == key {
                answers.push(answer);
                return;
            }
        }
    }

    /// Cererea s-a terminat: întoarce toate răspunsurile ei.
    pub fn finish(&mut self, key: &str) -> Vec<Answer> {
        let mut found = Vec::new();
        let mut kept = Vec::new();
        for (asked, answers) in self.asking.drain(..) {
            if asked == key {
                found = answers;
            } else {
                kept.push((asked, answers));
            }
        }
        self.asking = kept;
        found
    }
}
