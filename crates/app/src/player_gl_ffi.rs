//! Funcțiile OpenGL și CGL (doar macOS) de care are nevoie randarea filmului pe
//! placa video, scrise de mână după `OpenGL/OpenGL.h` și `OpenGL/gl3.h`. Sunt
//! puține, deci nu merită un crate de legături. Le folosesc doar `player_gl*.rs`.

use std::ffi::{c_char, c_int, c_void};

/// Un context CGL e opac: îl ținem doar ca pointer.
pub type CglContext = *mut c_void;

/// Din `CGLPixelFormatAttribute`.
pub const PFA_ACCELERATED: c_int = 73;
pub const PFA_ALLOW_OFFLINE_RENDERERS: c_int = 96;
pub const PFA_OPENGL_PROFILE: c_int = 99;
pub const OPENGL_3_2_CORE: c_int = 0x3200;

/// Din `gl3.h`.
pub const TEXTURE_RECTANGLE: u32 = 0x84F5;
pub const RGBA: u32 = 0x1908;
pub const BGRA: u32 = 0x80E1;
pub const UNSIGNED_INT_8_8_8_8_REV: u32 = 0x8367;
pub const HALF_FLOAT: u32 = 0x140B;
pub const FRAMEBUFFER: u32 = 0x8D40;
pub const COLOR_ATTACHMENT0: u32 = 0x8CE0;
pub const FRAMEBUFFER_COMPLETE: u32 = 0x8CD5;

/// Pentru `dlsym`: caută în toate bibliotecile deja încărcate.
pub const RTLD_DEFAULT: *mut c_void = -2isize as *mut c_void;

#[link(name = "OpenGL", kind = "framework")]
unsafe extern "C" {
    pub fn CGLChoosePixelFormat(
        attributes: *const c_int,
        format: *mut *mut c_void,
        count: *mut c_int,
    ) -> c_int;
    pub fn CGLDestroyPixelFormat(format: *mut c_void) -> c_int;
    pub fn CGLCreateContext(format: *mut c_void, share: CglContext, ctx: *mut CglContext) -> c_int;
    pub fn CGLDestroyContext(ctx: CglContext) -> c_int;
    pub fn CGLSetCurrentContext(ctx: CglContext) -> c_int;
    pub fn CGLTexImageIOSurface2D(
        ctx: CglContext,
        target: u32,
        internal_format: u32,
        width: c_int,
        height: c_int,
        format: u32,
        kind: u32,
        surface: *mut c_void,
        plane: u32,
    ) -> c_int;

    pub fn glGenTextures(count: c_int, textures: *mut u32);
    pub fn glDeleteTextures(count: c_int, textures: *const u32);
    pub fn glBindTexture(target: u32, texture: u32);
    pub fn glGenFramebuffers(count: c_int, framebuffers: *mut u32);
    pub fn glDeleteFramebuffers(count: c_int, framebuffers: *const u32);
    pub fn glBindFramebuffer(target: u32, framebuffer: u32);
    pub fn glFramebufferTexture2D(
        target: u32,
        attachment: u32,
        texture_target: u32,
        texture: u32,
        level: c_int,
    );
    pub fn glCheckFramebufferStatus(target: u32) -> u32;
    pub fn glFinish();
}

unsafe extern "C" {
    pub fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
}
