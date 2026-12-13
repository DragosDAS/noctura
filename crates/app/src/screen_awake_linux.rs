//! Ecranul aprins pe Linux: portalul `org.freedesktop.portal.Inhibit` cu `Idle`, pe
//! care îl ascultă GNOME, KDE și aplicațiile din Flatpak. Cererea ține cât conexiunea
//! D-Bus și cererea însăși, deci un fir al ei o păstrează până la `drop`, apoi o
//! închide. Același `ashpd` ca în GPUI, cu același executor (`async-std`).

use std::thread;

use ashpd::desktop::inhibit::{InhibitFlags, InhibitProxy};
use futures::channel::oneshot;
use futures::executor::block_on;

/// Cât există, ecranul nu se stinge singur; la `drop`, firul închide cererea.
pub struct Hold {
    _done: oneshot::Sender<()>,
}

pub fn hold() -> Option<Hold> {
    let (done, release) = oneshot::channel();
    let started = thread::Builder::new()
        .name("noctura-awake".into())
        .spawn(move || block_on(keep(release)));
    match started {
        Ok(_) => Some(Hold { _done: done }),
        Err(error) => {
            eprintln!("noctura: nu pot ține ecranul aprins: {error}");
            None
        }
    }
}

async fn keep(release: oneshot::Receiver<()>) {
    // Fără portal (de exemplu, un desktop minimal), ecranul se poartă ca înainte.
    let proxy = match InhibitProxy::new().await {
        Ok(proxy) => proxy,
        Err(error) => {
            eprintln!("noctura: fără portalul Inhibit, ecranul se poate stinge: {error}");
            return;
        }
    };
    let flags = InhibitFlags::Idle.into();
    let request = match proxy
        .inhibit(None, flags, "Noctura is playing a film")
        .await
    {
        Ok(request) => request,
        Err(error) => {
            eprintln!("noctura: portalul n-a ținut ecranul aprins: {error}");
            return;
        }
    };
    // Se termină când `Hold` dispare: pauză, final sau ieșirea din player.
    let _ = release.await;
    if let Err(error) = request.close().await {
        eprintln!("noctura: nu pot ridica cererea de ecran aprins: {error}");
    }
}
