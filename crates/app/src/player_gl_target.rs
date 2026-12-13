//! Un cadru pe placa video: un `CVPixelBuffer` BGRA cu IOSurface, în care mpv
//! desenează prin OpenGL (o textură legată la un framebuffer) și pe care GPUI îl
//! arată apoi cu Metal, fără ca pixelii să treacă prin procesor. GPUI știe să
//! deseneze BGRA datorită patch-ului din `patches/gpui` (vezi `patches/README.md`).
//! Pentru HDR (`player_hdr.rs`) cadrul are pixeli pe 16 biți cu virgulă mobilă:
//! în 8 biți, imaginea PQ ar ieși în trepte.

use std::ffi::{c_int, c_void};

use core_foundation::base::{CFType, TCFType};
use core_foundation::boolean::CFBoolean;
use core_foundation::dictionary::CFDictionary;
use core_foundation::string::CFString;
use core_video::pixel_buffer::{CVPixelBuffer, CVPixelBufferKeys, kCVPixelFormatType_32BGRA};
use core_video::pixel_buffer_io_surface::CVPixelBufferGetIOSurface;

use crate::player_gl::Gl;
use crate::player_gl_ffi::*;

/// Un cadru gata, de dat ferestrei. `CVPixelBuffer` e un obiect CoreFoundation,
/// pe care îl poți ține și elibera de pe orice fir.
#[derive(Clone)]
pub struct VideoSurface(pub CVPixelBuffer);

// SAFETY: vezi mai sus; pixelii nu-i atinge nimeni de pe procesor.
unsafe impl Send for VideoSurface {}

pub struct Target {
    pub buffer: CVPixelBuffer,
    pub framebuffer: u32,
    texture: u32,
}

/// `kCVPixelFormatType_64RGBAHalf` („RGhA”): patru canale pe 16 biți cu virgulă mobilă.
const RGBA_HALF: u32 = 0x5247_6841;

/// Cum arată pixelii unui cadru: formatul bufferului și cum îl vede OpenGL.
struct Layout {
    pixel_format: u32,
    gl_format: u32,
    gl_type: u32,
}

const SDR: Layout = Layout {
    pixel_format: kCVPixelFormatType_32BGRA,
    gl_format: BGRA,
    gl_type: UNSIGNED_INT_8_8_8_8_REV,
};

const HDR: Layout = Layout {
    pixel_format: RGBA_HALF,
    gl_format: RGBA,
    gl_type: HALF_FLOAT,
};

impl Target {
    /// SAFETY: contextul `gl` e curent pe firul acesta.
    pub unsafe fn new(gl: &Gl, width: usize, height: usize) -> Option<Target> {
        unsafe { Target::with_layout(gl, width, height, &SDR) }
    }

    /// Un cadru pentru HDR, în care mpv scrie PQ (`player_hdr.rs`).
    /// SAFETY: contextul `gl` e curent pe firul acesta.
    pub unsafe fn new_hdr(gl: &Gl, width: usize, height: usize) -> Option<Target> {
        unsafe { Target::with_layout(gl, width, height, &HDR) }
    }

    unsafe fn with_layout(gl: &Gl, width: usize, height: usize, layout: &Layout) -> Option<Target> {
        let buffer =
            CVPixelBuffer::new(layout.pixel_format, width, height, Some(&options())).ok()?;
        // Nu `get_io_surface()`: în core-video 0.4.3 eliberează un IOSurface care
        // nu e al lui, iar bufferul rămâne cu el distrus. Pointerul e al bufferului.
        // SAFETY: `buffer` e un CVPixelBuffer valid.
        let surface =
            unsafe { CVPixelBufferGetIOSurface(buffer.as_concrete_TypeRef()) } as *mut c_void;
        if surface.is_null() {
            return None;
        }
        let (mut texture, mut framebuffer) = (0, 0);
        unsafe {
            glGenTextures(1, &mut texture);
            glBindTexture(TEXTURE_RECTANGLE, texture);
            let (w, h) = (width as c_int, height as c_int);
            let bound = CGLTexImageIOSurface2D(
                gl.context,
                TEXTURE_RECTANGLE,
                RGBA,
                w,
                h,
                layout.gl_format,
                layout.gl_type,
                surface,
                0,
            );
            glGenFramebuffers(1, &mut framebuffer);
            glBindFramebuffer(FRAMEBUFFER, framebuffer);
            glFramebufferTexture2D(
                FRAMEBUFFER,
                COLOR_ATTACHMENT0,
                TEXTURE_RECTANGLE,
                texture,
                0,
            );
            let complete = glCheckFramebufferStatus(FRAMEBUFFER) == FRAMEBUFFER_COMPLETE;
            let target = Target {
                buffer,
                framebuffer,
                texture,
            };
            (bound == 0 && complete).then_some(target)
        }
    }

    /// Liber când nu-l mai ține altcineva: fereastra îl ține cât îl arată, iar
    /// GPUI cât desenează scena cu el.
    pub fn is_free(&self) -> bool {
        self.buffer.retain_count() == 1
    }

    pub fn surface(&self) -> VideoSurface {
        VideoSurface(self.buffer.clone())
    }

    pub fn before_render(&mut self) -> bool {
        true
    }

    /// Metal citește bufferul abia după ce OpenGL a terminat de scris în el.
    pub fn after_render(&mut self) {
        // SAFETY: contextul e curent pe firul de randare, singurul care are ținte.
        unsafe { glFinish() };
    }
}

impl Drop for Target {
    fn drop(&mut self) {
        // SAFETY: țintele trăiesc doar pe firul de randare, cu contextul curent.
        unsafe {
            glDeleteFramebuffers(1, &self.framebuffer);
            glDeleteTextures(1, &self.texture);
        }
    }
}

/// Bufferul trebuie să aibă IOSurface și să meargă și cu OpenGL, și cu Metal.
fn options() -> CFDictionary<CFString, CFType> {
    let no_options: CFDictionary<CFString, CFType> = CFDictionary::from_CFType_pairs(&[]);
    let yes = CFBoolean::true_value().as_CFType();
    CFDictionary::from_CFType_pairs(&[
        (
            CVPixelBufferKeys::IOSurfaceProperties.into(),
            no_options.as_CFType(),
        ),
        (CVPixelBufferKeys::OpenGLCompatibility.into(), yes.clone()),
        (CVPixelBufferKeys::MetalCompatibility.into(), yes),
    ])
}
