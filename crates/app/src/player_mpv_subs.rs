//! Subtitrările în mpv: un fișier descărcat se adaugă cu `sub-add` și primește un
//! număr de pistă (`sid`), pe care îl punem apoi ca să-l arătăm sau „no” ca să nu
//! se vadă nimic. Tot aici, aspectul ales în meniu (`subs_style.rs`) devine
//! opțiunile `sub-*` ale mpv. Separat de `player_mpv.rs`, ca acela să rămână scurt.

use std::path::Path;

use crate::player_mpv::Video;
use crate::subs_delay::mpv_seconds;
use crate::subs_pro::SubPro;
use crate::subs_style::SubStyle;

impl Video {
    /// Adaugă subtitrarea și întoarce numărul pistei ei, sau `None` dacă mpv n-a
    /// putut-o citi. „select” o face pista de acum, ca s-o putem citi din `sid`;
    /// cine adaugă mai multe alege la final pe care o arată (`show_subtitle`).
    pub fn add_subtitle(&self, path: &Path, label: &str) -> Option<i64> {
        let before = self.get_i64("sid");
        let path = path.to_string_lossy();
        self.command(&["sub-add", &path, "select", label]);
        let sid = self.get_i64("sid");
        match sid > 0 && sid != before {
            true => Some(sid),
            false => None,
        }
    }

    /// Pista de arătat; `None` ascunde subtitrările.
    pub fn show_subtitle(&self, sid: Option<i64>) {
        match sid {
            Some(sid) => self.set("sid", &sid.to_string()),
            None => self.set("sid", "no"),
        }
    }

    /// Decalajul pistei care se vede, în zecimi de secundă; mpv îl vrea în secunde,
    /// pozitiv când subtitrarea trebuie să apară mai târziu.
    pub fn delay_subtitles(&self, tenths: i32) {
        self.set("sub-delay", &mpv_seconds(tenths));
    }

    /// Marginea de jos, în pixeli ai unei imagini de 720 de rânduri: 22 e cea
    /// obișnuită a mpv, 120 trece de bara de progres și de butoane.
    pub fn lift_subtitles(&self, lift: bool) {
        match lift {
            true => self.set("sub-margin-y", "120"),
            false => self.set("sub-margin-y", "22"),
        }
    }

    /// Varianta din afara listei (un număr scris de mână) ia prima valoare. Cu
    /// modul Pro pornit, contează doar reglajele lui (`player_mpv_subs_pro.rs`).
    pub fn style_subtitles(&self, style: SubStyle, pro: &SubPro) {
        if pro.on {
            self.style_subtitles_pro(pro);
            return;
        }
        // Înapoi la alegerile simple: ce a schimbat modul Pro revine la normal.
        self.set("sub-font", "sans-serif");
        self.set("sub-bold", "no");
        self.set("sub-italic", "no");
        self.set("sub-border-size", "1.65");
        self.set("sub-border-color", "#FF000000");
        self.set("sub-shadow-offset", "0");
        let scale = ["0.75", "1", "1.3", "1.7"];
        self.set("sub-scale", scale.get(style.size).unwrap_or(&"1"));
        let color = ["#FFFFFF", "#FFE14D"];
        self.set("sub-color", color.get(style.color).unwrap_or(&"#FFFFFF"));
        // Caseta e un dreptunghi negru pe trei sferturi opac în spatele textului;
        // conturul e felul obișnuit al mpv.
        match style.back {
            1 => {
                self.set("sub-border-style", "background-box");
                self.set("sub-back-color", "#C0000000");
            }
            _ => self.set("sub-border-style", "outline-and-shadow"),
        }
        // 100 e marginea de jos a imaginii; „mai sus” lasă loc comenzilor.
        let place = ["100", "88"];
        self.set("sub-pos", place.get(style.place).unwrap_or(&"100"));
        // Fișierele .ass își aduc stilul lor; așa alegerea se vede și pe ele.
        self.set("sub-ass-override", "force");
    }
}
