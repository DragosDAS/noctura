//! Cursa scurtă dintre primii candidați, ca parte din `Noctura` (PLAN.md, 4c, pasul
//! 4): „Redă” pornește până la trei torente deodată, iar motorul îl păstrează pe
//! primul care aduce bufferul de pornire (`Engine::race`). Cursa înseamnă
//! conexiuni la mai mulți peers, deci se face doar cu protecția activă sau în
//! modul direct ales de om; altfel pornește doar primul candidat, ca până acum.
//! Vitezele văzute în cursă rămân în bibliotecă (`noctura_speeds.rs`).
//!
//! De făcut (PLAN.md, 4c, pasul 5, rezerva în timpul redării): playerul să țină
//! ceilalți candidați de aceeași calitate și, dacă viteza stă sub bitrate-ul
//! fișierului (`Opened::len` / durata din mpv) ~20 de secunde, să elibereze
//! torrentul și să deschidă următorul candidat la aceeași poziție (`video.load`).

use gpui::Context;
use noctura_addons::Play;
use noctura_torrent::{Pick, Protection, Won};

use crate::episode_ref::EpisodeRef;
use crate::goal::Goal;
use crate::noctura::Noctura;
use crate::noctura_movie_addon::torrent_pick;
use crate::pick_group::Candidate;
use crate::pick_text::quality;
use crate::quality::step;
use crate::resume_point::resume_share;

/// Câți candidați intră în cursă: destui cât să ocolim un torrent mort, puțini
/// cât să nu împărțim viteza între prea mulți.
const RACERS: usize = 3;

impl Noctura {
    /// Candidații pentru cursă: primii torente din listă, dacă sunt cel puțin doi.
    /// Un link direct în frunte se redă singur: motorul nu-l poate măsura.
    pub fn racers_of(&self, ranked: &[Candidate]) -> Vec<Candidate> {
        let protected = matches!(
            self.protection(),
            Protection::Protected | Protection::Direct
        );
        let mut racers: Vec<Candidate> = Vec::new();
        for candidate in ranked {
            let Play::Torrent { .. } = candidate.version.play else {
                break;
            };
            // Pentru cea mai bună imagine, cursa e doar între variante de aceeași
            // calitate: altfel un 1080p rapid ar bate 4K-ul ales.
            let picture = self.prefs.goal == Goal::Picture;
            if picture
                && racers
                    .first()
                    .is_some_and(|first| step_of(first) != step_of(candidate))
            {
                continue;
            }
            if racers.len() < RACERS {
                racers.push(candidate.clone());
            }
        }
        match protected && racers.len() >= 2 {
            true => racers,
            false => Vec::new(),
        }
    }

    pub fn open_race(&mut self, racers: Vec<Candidate>, cx: &mut Context<Self>) {
        let (Some(engine), Some(player)) = (&self.torrents, &self.player) else {
            self.movie_failed(anyhow::anyhow!("motorul de torrent nu a pornit"));
            return;
        };
        // `racers_of` dă doar torente, deci locul din `sources` e același cu cel din `racers`.
        let mut sources = Vec::new();
        for racer in &racers {
            if let Some(source) = source_of(&racer.version.play, player.item.episode.as_ref()) {
                sources.push(source);
            }
        }
        // Un film început: candidații aduc din timp bucata de unde continuă (`race.rs`).
        let resume = match &self.library {
            Some(library) => resume_share(library, &player.item),
            None => None,
        };
        match resume {
            Some(share) => eprintln!(
                "noctura: cursă între {} candidați, cu reluare de la {:.0}%",
                sources.len(),
                share * 100.
            ),
            None => eprintln!("noctura: cursă între {} candidați", sources.len()),
        }
        let answer = engine.race(sources, resume);
        // Ca la `load_movie`: dacă s-a ieșit din player între timp, răspunsul se aruncă.
        let visit = self.visit;
        cx.spawn(async move |noctura, cx| {
            let won = match answer.await {
                Ok(won) => won,
                Err(_) => Err(anyhow::anyhow!("motorul de torrent s-a oprit")),
            };
            let _ = noctura.update(cx, |noctura, cx| noctura.race_done(visit, racers, won, cx));
        })
        .detach();
    }

    /// Playerul ține minte varianta care a câștigat; restul e ca la un torrent obișnuit.
    fn race_done(
        &mut self,
        visit: usize,
        racers: Vec<Candidate>,
        won: anyhow::Result<Won>,
        cx: &mut Context<Self>,
    ) {
        let won = match won {
            Ok(won) => won,
            Err(error) => return self.movie_ready(visit, "", Err(error), cx),
        };
        self.save_speeds(&racers, &won.measured);
        let winner = &racers[won.index].version;
        eprintln!(
            "noctura: cursa a câștigat-o [{}] {}",
            winner.addon, winner.label
        );
        let link = match &winner.play {
            Play::Torrent { magnet, .. } => magnet.clone(),
            _ => String::new(),
        };
        if let Some(player) = &mut self.player
            && self.visit == visit
        {
            player.item.stream = Some(winner.play.clone());
        }
        self.movie_ready(visit, &link, Ok(won.opened), cx);
    }
}

/// Linkul și fișierul unui candidat, cum le cere motorul.
fn source_of(play: &Play, episode: Option<&EpisodeRef>) -> Option<(String, Pick)> {
    let Play::Torrent {
        magnet,
        file_idx,
        filename,
    } = play
    else {
        return None;
    };
    Some((
        magnet.clone(),
        torrent_pick(*file_idx, filename.clone(), episode),
    ))
}

/// Treapta de calitate a unui candidat, din textele surselor lui.
fn step_of(candidate: &Candidate) -> u32 {
    for label in &candidate.labels {
        if let Some(height) = quality(label) {
            return step(Some(height));
        }
    }
    0
}
