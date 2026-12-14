# Patched dependencies

- `xattr` 0.2.3 (pulled in by GPUI through `zed-async-tar`) asks libc for `ENOATTR`,
  which libc 0.2.191 no longer has on Linux. The copy here uses `ENODATA`, the same
  value, on Linux and Android. The rest is unchanged. Remove it once GPUI moves to
  xattr 1.x.
- `librqbit` 9.1.0 (the torrent engine) gives a slow peer the piece a player is
  waiting for and lets it keep that piece for seconds: its steal rule takes the oldest
  piece of all, and only after the streamed pieces were already handed out. Opening
  Sintel, the 600 KB MP4 index at the end of the file often took 4–6 s while the
  rest came at 8–15 MiB/s. The copy here changes only `acquire_piece` and adds
  `try_steal_urgent` in `src/piece_tracker.rs` (marked "Noctura patch"): free
  streamed pieces are reserved first, and one of the next 8 streamed pieces moves to
  a peer that is twice as fast. The median time to the first frame on a fresh
  Sintel went from about 5 s to about 3 s. Remove it once librqbit picks pieces for
  streams this way itself.
  The same copy also adds `src/bitv_folder.rs` and the `bitv_folder` session
  option. Upstream, fastresume (remembering which pieces a torrent has) works only
  with full session persistence, which Noctura doesn't use. Without it, the first
  Play of each cached film after an app start re-hashed the whole file: 13 GB on a
  USB disk took about 2 minutes, and a 1.4 GB file took 18 s versus 2 s with it.
  Remove it once librqbit offers fastresume without persistence.
- `gpui` 0.2.2 (the UI toolkit), without its examples. On macOS the film is drawn by
  mpv through OpenGL into an IOSurface-backed `CVPixelBuffer` and shown with
  `gpui::surface`, so no frame passes through the CPU. Upstream, the Metal renderer
  only accepts YCbCr 4:2:0 pixel buffers and asserts otherwise. The copy here
  (marked "Noctura patch") also accepts `kCVPixelFormatType_32BGRA`: a second
  pipeline in `src/platform/mac/metal_renderer.rs` and the `surface_bgra_fragment`
  shader in `shaders.metal`. For HDR video it also accepts half-float
  (`kCVPixelFormatType_64RGBAHalf`) buffers with PQ frames (`surface_hdr_fragment`)
  and adds `Window::set_extended_dynamic_range` and
  `Window::extended_dynamic_range_headroom`: while HDR video plays, the layer
  becomes RGBA16Float in extended Display P3 with EDR on, and the pipelines that
  draw into it are rebuilt for that format (`LayerPipelines`). With a 1440×836 window on a Retina Mac, CPU use while
  playing went from about 54% to 17% at 1080p and from about 91% to 20% at 4K HDR.
  `over()` in `shaders.metal` returns transparent black when both colors are fully
  transparent instead of dividing 0 by 0: the half-float layer keeps that NaN, and
  the corners of hidden rounded quads (the player's centre messages, faded to
  opacity 0) showed as white arcs over HDR films.
  Remove it once GPUI draws BGRA surfaces itself.
  The same copy also draws video textures on Linux (Vulkan, through blade) and
  Windows (Direct3D 11), so the film can skip the CPU there too. `VideoTextures`
  (from `Window::video_textures`) creates textures the app's OpenGL context can
  render into: on Linux an exportable Vulkan image (opaque FD, see
  `src/platform/blade/blade_video.rs`), on Windows a shared D3D11 texture (see
  `src/platform/windows/directx_video.rs`). `gpui::surface` accepts them and both
  renderers draw them as one polychrome sprite. On Windows each texture has a keyed
  mutex (key 0, used as a plain lock): the app holds it while OpenGL writes a frame
  and `draw_surfaces` holds it while drawing one. Without it the two D3D11 devices
  didn't wait for each other and users saw black frames, half-drawn frames (one
  triangle of mpv's quad) and doubled subtitles.
- `blade-graphics` 0.7.1 (GPUI's Vulkan renderer on Linux). Upstream, creating a
  texture with external memory panics on any failure and may pick a memory type the
  driver can't export. The copy here adds `Context::create_exported_texture` in
  `src/vulkan/export.rs` (marked "Noctura patch"): it returns `None` instead, so the
  app falls back to drawing the film on the CPU. Remove it once blade handles these
  errors itself.
