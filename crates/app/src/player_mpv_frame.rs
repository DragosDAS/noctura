//! Cadrele filmului din mpv, de partea ferestrei. Le randează firul
//! `noctura-video` (`player_mpv_frame_thread.rs`); fereastra doar spune ce mărime
//! vrea și ia ultimul cadru gata, pe care îl dă GPUI ca imagine sau, pe Mac, ca
//! buffer de pe placa video. Randarea „software” costă 8-10 ms pe cadru (primul,
//! peste 60 ms): pe firul ferestrei, interfața pierdea timpul ăsta la fiecare cadru.

use std::ffi::c_void;
use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};

use futures::channel::mpsc::{UnboundedReceiver, unbounded};
use gpui::Window;

use crate::player_mpv_ffi::*;
use crate::player_mpv_frame_thread::{Handles, Shared, Wake, start};
use crate::player_mpv_renderer::{Frame, Sizes};

pub struct Picture {
    shared: Arc<Shared>,
    /// Trezește firul: altă mărime sau închiderea.
    wake: Sender<Wake>,
    /// Semnalul „e gata un cadru nou”; îl ia o singură dată cine redesenează ecranul.
    receiver: Option<UnboundedReceiver<()>>,
    /// Ultimul cadru; îl redesenăm până vine altul.
    last: Option<Frame>,
}

impl Picture {
    /// Pornește randarea pentru playerul `mpv`. Dacă reușește, de închiderea
    /// lui `mpv` se ocupă firul de randare, după `close`.
    /// SAFETY: `mpv` trebuie să fie un player inițializat.
    pub unsafe fn new(mpv: *mut MpvHandle) -> Option<Picture> {
        let (wake, wakes) = channel();
        let for_mpv = Box::into_raw(Box::new(wake.clone()));
        let (redraw, receiver) = unbounded();
        let shared = Arc::new(Shared::default());
        let handles = Handles { mpv, for_mpv };
        if !start(handles, wakes, shared.clone(), redraw) {
            // SAFETY: firul n-a ajuns să dea canalul lui mpv, deci e tot al nostru.
            unsafe { drop(Box::from_raw(for_mpv)) };
            return None;
        }
        Some(Picture {
            shared,
            wake,
            receiver: Some(receiver),
            last: None,
        })
    }

    pub fn take_signal(&mut self) -> Option<UnboundedReceiver<()>> {
        self.receiver.take()
    }

    /// Cadrul de arătat acum; firul randează următoarele la mărimile `sizes`.
    pub fn frame(&mut self, sizes: Sizes, window: &mut Window) -> Option<Frame> {
        self.shared.want(sizes, &self.wake);
        if let Some(frame) = self.shared.take_ready() {
            self.forget(window);
            self.last = Some(frame);
        }
        self.last.clone()
    }

    /// Cere cadre HDR (pixeli cu virgulă mobilă) sau iar obișnuite (`player_hdr.rs`).
    pub fn want_hdr(&self, on: bool) {
        self.shared.want_hdr(on, &self.wake);
    }

    /// Randarea poate face HDR (pe placa video, cu cadre cu virgulă mobilă).
    pub fn can_hdr(&self) -> bool {
        self.shared.can_hdr()
    }

    /// Scoate ultima imagine din memoria GPU a ferestrei, altfel s-ar aduna acolo.
    /// Bufferele de pe placa video sunt ale firului de randare; aici doar le lăsăm.
    pub fn forget(&mut self, window: &mut Window) {
        if let Some(Frame::Image(old)) = self.last.take() {
            let _ = window.drop_image(old);
        }
    }

    /// Închide playerul pe firul de randare, fără să aștepte fereastra după el.
    /// După asta, playerul mpv nu mai poate fi folosit.
    pub fn close(&self) {
        let _ = self.wake.send(Wake::Stop);
    }
}

/// Vine din firul mpv: doar trezește firul de randare.
pub extern "C" fn on_update(ctx: *mut c_void) {
    // SAFETY: `ctx` e `for_mpv` din `Picture::new`, valabil până la `close`.
    let wake = unsafe { &*(ctx as *const Sender<Wake>) };
    let _ = wake.send(Wake::Frame);
}
