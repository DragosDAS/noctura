//! Textele despre unde ai rămas într-un titlu: „Ai rămas la 6:12” pe Acasă,
//! „Rămas 8 min” sau „Rămas 1 h 20 min” pe card și „8 min rămase” în fereastra de
//! detalii. Se scriu la desenare, din cifrele din istoric, ca să iasă în limba aleasă
//! chiar atunci.

use noctura_library::Progress;

use crate::catalog::Watched;
use crate::duration_text::duration;
use crate::lang::tr;
use crate::player_progress::clock;

impl Watched {
    pub fn from_progress(progress: &Progress) -> Watched {
        Watched {
            progress: progress.fraction(),
            position_s: progress.position_s,
            duration_s: progress.duration_s,
        }
    }

    /// Rotunjite în sus, ca în ultimul minut să scrie „1 min”, nu „0 min”.
    fn minutes_left(&self) -> u64 {
        let left = (self.duration_s - self.position_s).max(0.);
        (left / 60.).ceil() as u64
    }

    pub fn stopped_at(&self) -> String {
        tr("Ai rămas la {}").replace("{}", &clock(self.position_s))
    }

    /// Pentru eticheta butonului „Redă de la 6:12”.
    pub fn position_clock(&self) -> String {
        clock(self.position_s)
    }

    pub fn left_on_card(&self) -> String {
        tr("Rămas {}").replace("{}", &duration(self.minutes_left()))
    }

    pub fn left_in_details(&self) -> String {
        tr("{} rămase").replace("{}", &duration(self.minutes_left()))
    }
}
