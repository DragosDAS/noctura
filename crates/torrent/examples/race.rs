//! Cursa dintre candidați, fără interfață, pentru verificări:
//! `cargo run -p noctura-torrent --example race -- <folder> [opțiuni] <link 1> <link 2> …`.
//! Pornește toate linkurile deodată (ca „Redă” cu mai mulți candidați) și scrie
//! cine a câștigat și ce viteză s-a văzut la fiecare. Mereu în modul direct, deci
//! doar cu conținut liber; `folder` e un cache de test, de șters după.
//!
//! Pentru reluare (`scripts/measure_resume.py`):
//! - `--resume 0.5`: cursa cere din timp bucata de la jumătatea fiecărui candidat;
//! - `--warm-after 0.5`: o cere abia după cursă, ca aplicația de dinainte;
//! - `--first-file`: primul fișier din fiecare torrent, nu cel mai mare video, ca
//!   un torrent mare și liber cu altceva decât un film (o imagine ISO) să poată
//!   ține locul unui film în măsurători;
//! - `--limit-mib 3`: toată descărcarea limitată la 3 MiB/s, ca o legătură lentă.
//!
//! Cu una dintre ele, după cursă scrie `URL <adresă> <octeți>` și ține filmul
//! deschis până se închide intrarea standard, ca scriptul să-l poată citi.

use std::io::Read;
use std::path::PathBuf;
use std::time::Duration;

use noctura_torrent::{Engine, Network, Pick};

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 {
        eprintln!("folosire: race <folder> [opțiuni, vezi mai sus] <link 1> <link 2> …");
        std::process::exit(2);
    }
    let engine = Engine::start(PathBuf::from(&args[1]), &Network::direct())?;
    let (mut resume, mut warm_after, mut first_file) = (None, None, false);
    let mut links = Vec::new();
    let mut rest = args[2..].iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--resume" => resume = rest.next().and_then(|share| share.parse().ok()),
            "--warm-after" => warm_after = rest.next().and_then(|share| share.parse().ok()),
            "--first-file" => first_file = true,
            "--limit-mib" => {
                let mib: u32 = rest.next().and_then(|mib| mib.parse().ok()).unwrap_or(0);
                engine.limit_download(mib * 1024 * 1024);
            }
            link => links.push(link.to_string()),
        }
    }
    let mut sources = Vec::new();
    for link in links {
        let pick = match first_file {
            true => Pick::Index(0),
            false => Pick::Largest(None),
        };
        sources.push((link, pick));
    }
    let won = futures::executor::block_on(engine.race(sources, resume))??;
    if let Some(share) = warm_after {
        engine.warm_at(&won.opened, share);
    }
    println!("câștigă {}: {}", won.index, won.opened.file_name);
    for seen in &won.measured {
        println!(
            "  {} {} · {:.2} MiB/s · {} peers",
            seen.index,
            seen.info_hash,
            seen.bytes_per_s / 1024. / 1024.,
            seen.peers
        );
    }
    if resume.is_some() || warm_after.is_some() {
        println!("URL {} {}", won.opened.url, won.opened.len);
        let _ = std::io::stdin().read_to_end(&mut Vec::new());
    }
    engine.release(&won.opened.info_hash);
    // Cei care au pierdut se pun pe pauză pe firele motorului; le lăsăm o clipă.
    std::thread::sleep(Duration::from_secs(2));
    Ok(())
}
