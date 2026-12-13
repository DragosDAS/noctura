//! Ce face „Șterge istoricul” după confirmare (`settings_history.rs`): pozițiile
//! profilului se întorc la început în bibliotecă (`Library::clear_history`), pleacă
//! la celelalte dispozitive legate și ecranele care le arată se refac pe loc.
//! Gusturile („Pentru că ai văzut”, recomandările), aprecierile și „Lista mea”
//! nu se ating: sunt alegerile omului, nu istoricul, și au butoanele lor.

use gpui::Context;

use crate::noctura::Noctura;

impl Noctura {
    pub fn clear_history_now(&mut self, cx: &mut Context<Self>) {
        let Some(library) = &self.library else {
            return;
        };
        let ids = match library.clear_history() {
            Ok(ids) => ids,
            Err(error) => {
                eprintln!("noctura: nu pot șterge istoricul: {error:#}");
                return;
            }
        };
        eprintln!("noctura: istoricul șters, {} fișiere", ids.len());
        self.queue_files(&ids);
        // „Continuă vizionarea”, barele de progres și semnele „Văzut” din serial.
        self.refresh_shelves();
        self.refresh_series_seen();
        cx.notify();
    }
}
