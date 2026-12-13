//! Firul `noctura-video`: pregătește randarea (`player_mpv_renderer.rs`), randează
//! cadrele filmului în afara ferestrei, iar la final închide playerul. mpv permite
//! randarea de pe orice fir, dacă firul acela nu cheamă alte funcții libmpv cât
//! merge filmul. Contextul OpenGL trebuie creat și folosit pe același fir, deci
//! se creează tot aici. Închiderea stă tot aici, pentru că
//! `mpv_render_context_free` și `mpv_terminate_destroy` așteaptă după mpv, care
//! poate fi ocupat secunde întregi cu deschiderea filmului.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, sync_channel};
use std::sync::{Arc, Mutex};
use std::thread;

use futures::channel::mpsc::UnboundedSender;

use crate::player_mpv_ffi::*;
use crate::player_mpv_frame::on_update;
use crate::player_mpv_renderer::{Frame, Renderer, Sizes};

/// De ce se trezește firul: mpv are un cadru nou sau fereastra vrea altă mărime;
/// ori playerul se închide.
pub enum Wake {
    Frame,
    Stop,
}

/// Ce împarte firul cu fereastra.
#[derive(Default)]
pub struct Shared {
    /// Mărimile cadrelor cerute de fereastră.
    size: Mutex<Sizes>,
    /// Cel mai nou cadru gata, încă neluat de fereastră.
    ready: Mutex<Option<Frame>>,
    /// Fereastra vrea cadre HDR (`player_hdr.rs`).
    hdr: AtomicBool,
    /// Randarea poate face HDR; aflăm la pornirea firului.
    can_hdr: AtomicBool,
}

impl Shared {
    /// Fereastra vrea cadre de mărimea `sizes`. La schimbare trezim firul, ca să
    /// refacă și cadrul de acum (de exemplu, cu filmul pe pauză).
    pub fn want(&self, sizes: Sizes, wake: &Sender<Wake>) {
        let Ok(mut wanted) = self.size.lock() else {
            return;
        };
        if *wanted != sizes {
            *wanted = sizes;
            let _ = wake.send(Wake::Frame);
        }
    }

    pub fn take_ready(&self) -> Option<Frame> {
        self.ready.lock().ok()?.take()
    }

    /// Cadre HDR sau nu. Ca la mărime, trezim firul, ca să refacă și cadrul de acum.
    pub fn want_hdr(&self, on: bool, wake: &Sender<Wake>) {
        if self.hdr.swap(on, Ordering::AcqRel) != on {
            let _ = wake.send(Wake::Frame);
        }
    }

    pub fn can_hdr(&self) -> bool {
        self.can_hdr.load(Ordering::Acquire)
    }
}

/// Pointerii mpv de care are nevoie firul.
pub struct Handles {
    pub mpv: *mut MpvHandle,
    /// Capătul de canal dat lui mpv pentru `on_update` (`player_mpv_frame.rs`).
    pub for_mpv: *mut Sender<Wake>,
}

// SAFETY: după pornirea firului, fereastra nu mai folosește `for_mpv`, iar `mpv`
// îl folosește doar până trimite `Wake::Stop`.
unsafe impl Send for Handles {}

/// Pornește firul și așteaptă să fie gata randarea: mpv trebuie s-o aibă înainte
/// de `loadfile`, altfel pornește filmul fără imagine. Durează câteva ms (driverul
/// OpenGL e deja încărcat de `player_gl::warm_up`). `false` dacă n-a mers.
pub fn start(
    handles: Handles,
    wakes: Receiver<Wake>,
    shared: Arc<Shared>,
    redraw: UnboundedSender<()>,
) -> bool {
    let (created, result) = sync_channel(1);
    let run = move || {
        // SAFETY: `mpv` e inițializat; contextul de randare rămâne pe firul ăsta.
        let Some((mut renderer, ctx)) = (unsafe { Renderer::create(handles.mpv) }) else {
            let _ = created.send(false);
            return;
        };
        unsafe { mpv_render_context_set_update_callback(ctx, on_update, handles.for_mpv.cast()) };
        shared.can_hdr.store(renderer.can_hdr(), Ordering::Release);
        let _ = created.send(true);
        draw_frames(ctx, &mut renderer, &wakes, &shared, &redraw);
        // SAFETY: bucla s-a oprit, deci nimic nu mai folosește pointerii.
        unsafe { close(ctx, renderer, handles) };
    };
    let thread = thread::Builder::new().name("noctura-video".into());
    thread.spawn(run).is_ok() && result.recv().unwrap_or(false)
}

fn draw_frames(
    ctx: *mut MpvRenderContext,
    renderer: &mut Renderer,
    wakes: &Receiver<Wake>,
    shared: &Shared,
    redraw: &UnboundedSender<()>,
) {
    // Mărimea și felul (HDR sau nu) ultimului cadru randat.
    let mut drawn = ((0, 0), false);
    let mut has_frame = false;
    while let Ok(Wake::Frame) = wakes.recv() {
        // SAFETY: `ctx` e valid până la `close`.
        let flags = unsafe { mpv_render_context_update(ctx) };
        let new_frame = flags & UPDATE_FRAME != 0;
        has_frame |= new_frame;
        let sizes = shared.size.lock().map(|size| *size).unwrap_or_default();
        let size = renderer.size(sizes);
        let hdr = shared.hdr.load(Ordering::Acquire);
        // Fără mărime încă, cerem fereastrei un desen: abia atunci o află.
        if size.0 == 0 || size.1 == 0 {
            if new_frame {
                let _ = redraw.unbounded_send(());
            }
            continue;
        }
        if !has_frame || (!new_frame && (size, hdr) == drawn) {
            continue;
        }
        if let Some(frame) = renderer.render(ctx, size, hdr) {
            drawn = (size, hdr);
            if let Ok(mut ready) = shared.ready.lock() {
                *ready = Some(frame);
            }
            let _ = redraw.unbounded_send(());
        }
    }
}

/// Contextul de randare se eliberează înaintea playerului, cum cere mpv (și cu
/// contextul OpenGL încă viu); după eliberare, mpv nu mai cheamă `on_update`,
/// deci putem arunca și canalul lui.
unsafe fn close(ctx: *mut MpvRenderContext, renderer: Renderer, handles: Handles) {
    unsafe {
        mpv_render_context_free(ctx);
        drop(renderer);
        drop(Box::from_raw(handles.for_mpv));
        mpv_terminate_destroy(handles.mpv);
    }
}
