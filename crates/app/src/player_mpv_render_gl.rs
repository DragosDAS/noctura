//! Randarea filmului pe placa video: mpv desenează cu OpenGL direct în cadrele
//! fiecărui sistem (`player_gl_platform.rs`), iar fereastra le arată fără copii
//! prin procesor. Pe Mac, față de randarea „software”, un cadru 4K HDR costă ~6 ms
//! în loc de ~18, desenăm la mărimea reală a ecranului (Retina), iar decodarea
//! rămâne pe placa video. Câteva cadre pe rând, ca mpv să nu scrie în cel de pe ecran.
//! Pentru HDR (doar pe Mac, `player_hdr.rs`) cadrele au pixeli cu virgulă mobilă.

use std::ffi::c_int;
use std::ptr;

pub use crate::player_gl_platform::VideoSurface;
use crate::player_gl_platform::{Gl, Target, proc_address};
use crate::player_mpv_ffi::*;
#[cfg(target_os = "macos")]
use crate::player_mpv_props::set_property;
use crate::player_mpv_render::{end, param};

/// Destule cât să fie mereu unul liber: cel gata, cel de pe ecran și cel din GPUI.
const MAX_TARGETS: usize = 4;

/// Biții pe culoare ai țintelor HDR, pentru mpv: fără ei, mpv nu află din țintă
/// cât are și face dithering pe 8 biți, adică trepte în imaginea PQ.
const HDR_DEPTH: c_int = 16;

pub struct GlRender {
    // Țintele se distrug înaintea contextului (ordinea câmpurilor).
    targets: Vec<Target>,
    next: usize,
    size: (usize, usize),
    /// Țintele de acum sunt pentru HDR.
    hdr: bool,
    /// Placa video poate desena în ținte cu virgulă mobilă (încercat la pornire).
    pub can_hdr: bool,
    gl: Gl,
}

impl GlRender {
    /// `None` dacă OpenGL sau randarea mpv cu OpenGL nu pornesc.
    /// SAFETY: `mpv` e un player inițializat; contextul rămâne pe firul care cheamă.
    pub unsafe fn create(mpv: *mut MpvHandle) -> Option<(GlRender, *mut MpvRenderContext)> {
        let gl = Gl::new()?;
        // Un cadru mic de probă: dacă placa video nu-l poate împărți cu fereastra,
        // aflăm acum, cât mai putem randa pe procesor, nu la primul cadru.
        drop(unsafe { Target::new(&gl, 64, 64)? });
        let can_hdr = unsafe { probe_hdr(&gl) };
        let mut init = MpvOpenglInitParams {
            get_proc_address: proc_address,
            get_proc_address_ctx: ptr::null_mut(),
        };
        let mut params = [
            param(PARAM_API_TYPE, c"opengl".as_ptr().cast_mut().cast()),
            param(PARAM_OPENGL_INIT_PARAMS, ptr::from_mut(&mut init).cast()),
            end(),
        ];
        let mut ctx = ptr::null_mut();
        if unsafe { mpv_render_context_create(&mut ctx, mpv, params.as_mut_ptr()) } < 0 {
            return None;
        }
        // Cadrele decodate de VideoToolbox merg direct în OpenGL, fără copia în
        // memorie de care avea nevoie randarea „software” (`player_mpv.rs`). Pe
        // Linux și Windows contextul nostru nu e al ferestrei, deci păstrăm copia.
        #[cfg(target_os = "macos")]
        unsafe {
            set_property(mpv, "hwdec", "auto-safe")
        };
        let render = GlRender {
            targets: Vec::new(),
            next: 0,
            size: (0, 0),
            hdr: false,
            can_hdr,
            gl,
        };
        Some((render, ctx))
    }

    pub fn render(
        &mut self,
        ctx: *mut MpvRenderContext,
        width: usize,
        height: usize,
        hdr: bool,
    ) -> Option<VideoSurface> {
        let hdr = hdr && self.can_hdr;
        if self.size != (width, height) || self.hdr != hdr {
            self.targets.clear();
            self.size = (width, height);
            self.hdr = hdr;
        }
        let index = self.free_target()?;
        let target = &mut self.targets[index];
        let mut fbo = MpvOpenglFbo {
            fbo: target.framebuffer as c_int,
            w: width as c_int,
            h: height as c_int,
            internal_format: 0,
        };
        // 0 lasă mpv să aleagă singur, ca înainte.
        let mut depth: c_int = if hdr { HDR_DEPTH } else { 0 };
        // Rândul 0 al bufferului e sus, cum îl vrea GPUI: deci fără întoarcere.
        let mut flip: c_int = 0;
        let mut block: c_int = 0;
        let mut params = [
            param(PARAM_OPENGL_FBO, ptr::from_mut(&mut fbo).cast()),
            param(PARAM_FLIP_Y, ptr::from_mut(&mut flip).cast()),
            param(PARAM_DEPTH, ptr::from_mut(&mut depth).cast()),
            param(
                PARAM_BLOCK_FOR_TARGET_TIME,
                ptr::from_mut(&mut block).cast(),
            ),
            end(),
        ];
        // Pe Windows, cadrul poate fi încă desenat de fereastră: îl sărim pe ăsta.
        if !target.before_render() {
            return None;
        }
        // SAFETY: contextul OpenGL e curent pe firul ăsta, iar ținta trăiește cât apelul.
        let status = unsafe { mpv_render_context_render(ctx, params.as_mut_ptr()) };
        // Și după o eroare: pe Windows ținta trebuie descuiată oricum.
        target.after_render();
        if status < 0 {
            return None;
        }
        Some(target.surface())
    }

    /// Următorul cadru liber, pe rând; unul nou dacă toate sunt ocupate.
    fn free_target(&mut self) -> Option<usize> {
        for step in 0..self.targets.len() {
            let index = (self.next + step) % self.targets.len();
            if self.targets[index].is_free() {
                self.next = index + 1;
                return Some(index);
            }
        }
        if self.targets.len() >= MAX_TARGETS {
            return None;
        }
        // SAFETY: contextul e curent pe firul ăsta din `create`.
        let target = unsafe { self.new_target()? };
        self.targets.push(target);
        self.next = 0;
        Some(self.targets.len() - 1)
    }
}

impl GlRender {
    /// O țintă nouă, de mărimea de acum; cu virgulă mobilă pentru HDR.
    /// SAFETY: contextul e curent pe firul ăsta.
    unsafe fn new_target(&self) -> Option<Target> {
        let (width, height) = self.size;
        #[cfg(target_os = "macos")]
        {
            if self.hdr {
                return unsafe { Target::new_hdr(&self.gl, width, height) };
            }
        }
        unsafe { Target::new(&self.gl, width, height) }
    }
}

/// HDR cere cadre cu virgulă mobilă, legate de OpenGL; îl încercăm o dată, mic,
/// ca un film HDR să nu rămână fără imagine pe un Mac care nu le are.
/// SAFETY: contextul `gl` e curent pe firul ăsta.
#[cfg(target_os = "macos")]
unsafe fn probe_hdr(gl: &Gl) -> bool {
    unsafe { Target::new_hdr(gl, 64, 64) }.is_some()
}

/// Pe Linux și Windows, HDR nu e încă făcut: fereastra n-are strat EDR.
#[cfg(not(target_os = "macos"))]
unsafe fn probe_hdr(_gl: &Gl) -> bool {
    false
}
