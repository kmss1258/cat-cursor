//! OpenGL 3.3 through EGL, straight into an X11 window.
use std::collections::HashMap;
use std::ffi::{c_char, c_int, c_void};
use std::sync::OnceLock;

use glow::HasContext;
use libloading::Library;
use tiny_skia::Pixmap;

use crate::shader::{Area, Shot, Vertex, glsl};

pub type Fail = Box<dyn std::error::Error + Send + Sync>;
type P = *mut c_void;
struct Egl { _lib: Library, get_display: extern "C" fn(P) -> P, initialize: extern "C" fn(P, *mut c_int, *mut c_int) -> u32, terminate: extern "C" fn(P) -> u32, bind_api: extern "C" fn(u32) -> u32, choose: extern "C" fn(P, *const c_int, *mut P, c_int, *mut c_int) -> u32,
    attribute: extern "C" fn(P, P, c_int, *mut c_int) -> u32, pbuffer: extern "C" fn(P, P, *const c_int) -> P, window: extern "C" fn(P, P, u64, *const c_int) -> P, context: extern "C" fn(P, P, P, *const c_int) -> P, current: extern "C" fn(P, P, P, P) -> u32,
    swap: extern "C" fn(P, P) -> u32, interval: extern "C" fn(P, c_int) -> u32, destroy_surface: extern "C" fn(P, P) -> u32, destroy_context: extern "C" fn(P, P) -> u32, proc: extern "C" fn(*const c_char) -> P, error: extern "C" fn() -> c_int }
static EGL: OnceLock<Option<Egl>> = OnceLock::new();
fn egl() -> Result<&'static Egl, Fail> {
    EGL.get_or_init(|| unsafe {
        let lib = Library::new("libEGL.so.1").ok()?;
        macro_rules! f { ($n:literal) => { *lib.get(concat!($n, "\0").as_bytes()).ok()? } }
        Some(Egl { get_display: f!("eglGetDisplay"), initialize: f!("eglInitialize"), terminate: f!("eglTerminate"), bind_api: f!("eglBindAPI"), choose: f!("eglChooseConfig"), attribute: f!("eglGetConfigAttrib"), pbuffer: f!("eglCreatePbufferSurface"), window: f!("eglCreateWindowSurface"),
            context: f!("eglCreateContext"), current: f!("eglMakeCurrent"), swap: f!("eglSwapBuffers"), interval: f!("eglSwapInterval"), destroy_surface: f!("eglDestroySurface"), destroy_context: f!("eglDestroyContext"), proc: f!("eglGetProcAddress"), error: f!("eglGetError"), _lib: lib })
    }).as_ref().ok_or_else(|| "libEGL.so.1 is not installed".into())
}
fn fail<T>(what: &str) -> Result<T, Fail> { Err(format!("{what} (0x{:X})", egl().map_or(0, |e| (e.error)())).into()) }

/// A window that can be drawn in.
pub struct Surface { e: &'static Egl, d: P, off: P, ctx: P, s: P, window: u64, w: i32, h: i32 }
impl Surface { fn forget(&mut self) { if !self.s.is_null() { (self.e.current)(self.d, self.off, self.off, self.ctx); (self.e.destroy_surface)(self.d, self.s); self.s = std::ptr::null_mut(); } } }
/// Has to go before the window does.
impl Drop for Surface { fn drop(&mut self) { self.forget(); } }
/// Opened by `Gpu::connect`: knows which kind of window it can draw in.
/// Without a `visual` pictures are copied into windows instead: older software renderers cannot draw in see-through ones.
pub struct Card { e: &'static Egl, x: P, shown: P, d: P, config: P, pub visual: Option<u64> }
pub struct Gpu { e: &'static Egl, x: Option<P>, shown: P, copy: Option<(glow::Framebuffer, glow::Texture)>, d: P, config: P, off: P, ctx: P, gl: glow::Context, cat: glow::Program, high: Option<glow::UniformLocation>, flat: glow::Program, size: Option<glow::UniformLocation>, blocks: [glow::Buffer; 2], corners: glow::Buffer, order: glow::Buffer,
    textures: HashMap<u64, (glow::Texture, i32, i32)>, h: i32, w: i32, pub name: String,
    /// There is no graphics card: the processor does the drawing.
    pub soft: bool }
/// Something with an X11 window of its own.
pub trait Window { fn id(&self) -> u64; }

impl Card {
    /// `display`: an open X11 connection, or null to open one that belongs to the card.
    pub fn open(display: P, see_through: bool) -> Result<Card, Fail> {
        let e = egl()?; let mut x = std::ptr::null_mut();
        if display.is_null() { let l = x11_dl::xlib::Xlib::open()?; x = unsafe { (l.XOpenDisplay)(std::ptr::null()) } as P; if x.is_null() { return Err("There is no X11 display to draw on".into()); } }
        let shown = if display.is_null() { x } else { display }; let d = (e.get_display)(shown);
        if (e.initialize)(d, std::ptr::null_mut(), std::ptr::null_mut()) == 0 { return fail("no EGL on this display"); }
        (e.bind_api)(0x30A2);
        let want = [0x3033, 5, 0x3040, 8, 0x3024, 8, 0x3023, 8, 0x3022, 8, 0x3021, if see_through { 8 } else { 0 }, 0x3038]; let mut all = [std::ptr::null_mut(); 128]; let mut n = 0;
        if (e.choose)(d, want.as_ptr(), all.as_mut_ptr(), 128, &mut n) == 0 || n == 0 { return fail("no graphics driver for OpenGL"); }
        let get = |c: P, a| { let mut v = 0; (e.attribute)(d, c, a, &mut v); v };
        // Mesa also offers configurations with alpha for ordinary windows, so the window's own depth decides.
        let depth = if see_through { 32 } else { 24 };
        let good = all[..n as usize].iter().copied().find(|&c| visual_depth(shown, get(c, 0x302E) as u64) == depth); let config = good.unwrap_or(all[0]);
        Ok(Card { e, x, shown, d, config, visual: good.map(|c| get(c, 0x302E) as u64) })
    }
    pub fn start(self) -> Result<Gpu, Fail> {
        let Card { e, x, shown, d, config, visual } = self;
        let off = (e.pbuffer)(d, config, [0x3057, 1, 0x3056, 1, 0x3038].as_ptr());
        let ctx = (e.context)(d, config, std::ptr::null_mut(), [0x3098, 3, 0x30FB, 3, 0x30FD, 1, 0x3038].as_ptr());
        if ctx.is_null() || (e.current)(d, off, off, ctx) == 0 { return fail("OpenGL 3.3 is not available"); }
        unsafe {
            let gl = glow::Context::from_loader_function_cstr(|n| (e.proc)(n.as_ptr()));
            let name = format!("OpenGL on {}", gl.get_parameter_string(glow::RENDERER));
            let cat = program(&gl, "#version 330 core\nvoid main() { vec2 p = vec2(gl_VertexID & 2, (gl_VertexID << 1) & 2); gl_Position = vec4(p * 2 - 1, 0, 1); }", &glsl())?;
            let flat = program(&gl, "#version 330 core\nlayout(location = 0) in vec2 at; layout(location = 1) in vec2 uv; layout(location = 2) in vec4 color; uniform vec2 size; out vec2 t; out vec4 c;\nvoid main() { gl_Position = vec4(at.x / size.x * 2 - 1, 1 - at.y / size.y * 2, 0, 1); t = uv; c = color; }",
                "#version 330 core\nuniform sampler2D tex; in vec2 t; in vec4 c; out vec4 result;\nvoid main() { result = c * texture(tex, t); }")?;
            let blocks = [gl.create_buffer()?, gl.create_buffer()?];
            for (i, b) in blocks.iter().enumerate() { gl.bind_buffer_base(glow::UNIFORM_BUFFER, i as u32, Some(*b)); let n = gl.get_uniform_block_index(cat, &format!("C{i}")).ok_or("the shader has lost its data")?; gl.uniform_block_binding(cat, n, i as u32); }
            let copy = if visual.is_none() { Some((gl.create_framebuffer()?, gl.create_texture()?)) } else { None };
            let (corners, order, vao) = (gl.create_buffer()?, gl.create_buffer()?, gl.create_vertex_array()?);
            gl.bind_vertex_array(Some(vao)); gl.bind_buffer(glow::ARRAY_BUFFER, Some(corners)); gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(order));
            gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, 20, 0); gl.vertex_attrib_pointer_f32(1, 2, glow::FLOAT, false, 20, 8); gl.vertex_attrib_pointer_f32(2, 4, glow::UNSIGNED_BYTE, true, 20, 16);
            for i in 0..3 { gl.enable_vertex_attrib_array(i); }
            gl.enable(glow::BLEND); gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA); gl.enable(glow::SCISSOR_TEST); gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
            Ok(Gpu { e, x: (!x.is_null()).then_some(x), shown, copy, d, config, off, ctx, high: gl.get_uniform_location(cat, "high"), size: gl.get_uniform_location(flat, "size"), cat, flat, blocks, corners, order, gl, textures: HashMap::new(), h: 1, w: 1, soft: name.contains("llvmpipe") || name.contains("softpipe"), name })
        }
    }
}
fn visual_depth(x: P, id: u64) -> i32 {
    let Ok(l) = x11_dl::xlib::Xlib::open() else { return 0 };
    unsafe { let mut v: x11_dl::xlib::XVisualInfo = std::mem::zeroed(); v.visualid = id; let mut n = 0; let p = (l.XGetVisualInfo)(x as _, 1, &mut v, &mut n); if p.is_null() { return 0; } let d = (*p).depth; (l.XFree)(p as _); d }
}
unsafe fn program(gl: &glow::Context, v: &str, f: &str) -> Result<glow::Program, Fail> { unsafe {
    let p = gl.create_program()?;
    for (kind, src) in [(glow::VERTEX_SHADER, v), (glow::FRAGMENT_SHADER, f)] {
        let s = gl.create_shader(kind)?; gl.shader_source(s, src); gl.compile_shader(s);
        if !gl.get_shader_compile_status(s) { return Err(format!("the shader does not compile: {}", gl.get_shader_info_log(s)).into()); }
        gl.attach_shader(p, s); gl.delete_shader(s);
    }
    gl.link_program(p);
    if gl.get_program_link_status(p) { Ok(p) } else { Err(format!("the shader does not link: {}", gl.get_program_info_log(p)).into()) }
} }

impl Gpu {
    pub fn offscreen() -> Result<Gpu, Fail> { Card::open(std::ptr::null_mut(), true)?.start() }
    pub fn surface(&self, layer: &impl Window) -> Result<Surface, Fail> { Ok(Surface { e: self.e, d: self.d, off: self.off, ctx: self.ctx, s: std::ptr::null_mut(), window: layer.id(), w: 0, h: 0 }) }

    /// Everything until `end` goes into this window.
    pub fn begin(&mut self, s: &mut Surface, w: i32, h: i32, clear: [f32; 4]) -> Result<(), Fail> {
        if let Some((f, t)) = self.copy { if (self.w, self.h) != (w, h) { unsafe { self.canvas(f, t, w, h); } } self.fresh(w, h, clear); return Ok(()); }
        if (s.w, s.h) != (w, h) { s.forget(); s.s = (self.e.window)(self.d, self.config, s.window, std::ptr::null()); if s.s.is_null() { return fail("cannot draw in this window"); } (s.w, s.h) = (w, h); }
        if (self.e.current)(self.d, s.s, s.s, self.ctx) == 0 { return fail("the graphics card is gone"); } (self.e.interval)(self.d, 0); self.fresh(w, h, clear); Ok(())
    }
    fn fresh(&mut self, w: i32, h: i32, c: [f32; 4]) { (self.w, self.h) = (w, h); unsafe { self.gl.scissor(0, 0, w, h); self.gl.clear_color(c[0], c[1], c[2], c[3]); self.gl.clear(glow::COLOR_BUFFER_BIT); } }
    unsafe fn canvas(&self, f: glow::Framebuffer, t: glow::Texture, w: i32, h: i32) { unsafe {
        self.gl.bind_texture(glow::TEXTURE_2D, Some(t)); self.gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, w, h, 0, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(None));
        self.gl.bind_framebuffer(glow::FRAMEBUFFER, Some(f)); self.gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(t), 0);
    } }
    pub fn end(&mut self, s: &Surface) -> Result<(), Fail> { if self.copy.is_some() { put(self.shown, s.window, &self.read()); Ok(()) } else if (self.e.swap)(self.d, s.s) == 0 { fail("the picture cannot be shown") } else { Ok(()) } }

    pub fn cat(&mut self, s: &Shot, clip: Option<Area>) {
        let [x, y, w, h] = s.area; let c = clip.map_or(s.area, |c| crate::shader::overlap(c, s.area)); let gl = &self.gl;
        unsafe {
            gl.use_program(Some(self.cat)); gl.uniform_1_f32(self.high.as_ref(), self.h as f32);
            gl.viewport(x, self.h - y - h, w, h); gl.scissor(c[0], self.h - c[1] - c[3], c[2], c[3]);
            gl.bind_buffer(glow::UNIFORM_BUFFER, Some(self.blocks[0])); gl.buffer_data_u8_slice(glow::UNIFORM_BUFFER, bytes(std::slice::from_ref(&s.u)), glow::STREAM_DRAW);
            // The whole array has to be there, even though the shader stops at the last bone.
            gl.bind_buffer(glow::UNIFORM_BUFFER, Some(self.blocks[1])); gl.buffer_data_size(glow::UNIFORM_BUFFER, (crate::rig::MOST * 96) as i32, glow::STREAM_DRAW); gl.buffer_sub_data_u8_slice(glow::UNIFORM_BUFFER, 0, bytes(&s.prims));
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
        }
    }
    pub fn mesh(&mut self, v: &[Vertex], i: &[u32], texture: u64, c: Area) {
        let Some(&(t, ..)) = self.textures.get(&texture) else { return }; let gl = &self.gl;
        unsafe {
            gl.use_program(Some(self.flat)); gl.uniform_2_f32(self.size.as_ref(), self.w as f32, self.h as f32); gl.viewport(0, 0, self.w, self.h); gl.scissor(c[0], self.h - c[1] - c[3], c[2], c[3]); gl.bind_texture(glow::TEXTURE_2D, Some(t));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.corners)); gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(v), glow::STREAM_DRAW); gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(self.order)); gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, bytes(i), glow::STREAM_DRAW);
            gl.draw_elements(glow::TRIANGLES, i.len() as i32, glow::UNSIGNED_INT, 0);
        }
    }
    /// Stores a picture, or with `part` changes a piece of one that is there.
    pub fn texture(&mut self, id: u64, w: i32, h: i32, part: Option<(i32, i32)>, rgba: &[u8]) {
        let gl = &self.gl; let px = glow::PixelUnpackData::Slice(Some(rgba));
        unsafe {
            let old = self.textures.get(&id); let part = part.or(old.filter(|t| (t.1, t.2) == (w, h)).map(|_| (0, 0)));
            if let (Some((x, y)), Some(&(t, ..))) = (part, old) { gl.bind_texture(glow::TEXTURE_2D, Some(t)); gl.tex_sub_image_2d(glow::TEXTURE_2D, 0, x, y, w, h, glow::RGBA, glow::UNSIGNED_BYTE, px); return; }
            let e = self.textures.entry(id).or_insert_with(|| (gl.create_texture().unwrap(), 0, 0)); (e.1, e.2) = (w, h); let t = e.0; gl.bind_texture(glow::TEXTURE_2D, Some(t));
            gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, w, h, 0, glow::RGBA, glow::UNSIGNED_BYTE, px);
            for (k, v) in [(glow::TEXTURE_MIN_FILTER, glow::LINEAR), (glow::TEXTURE_MAG_FILTER, glow::LINEAR), (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE), (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE)] { gl.tex_parameter_i32(glow::TEXTURE_2D, k, v as i32); }
        }
    }
    pub fn drop_texture(&mut self, id: u64) { if let Some((t, ..)) = self.textures.remove(&id) { unsafe { self.gl.delete_texture(t); } } }

    /// What has been drawn since `begin`.
    pub fn read(&self) -> Pixmap {
        let (w, h) = (self.w as usize, self.h as usize); let mut raw = vec![0; w * h * 4]; let mut p = Pixmap::new(w as u32, h as u32).unwrap();
        unsafe { self.gl.read_pixels(0, 0, self.w, self.h, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelPackData::Slice(Some(&mut raw))); }
        for (to, from) in p.data_mut().chunks_exact_mut(w * 4).zip(raw.chunks_exact(w * 4).rev()) { to.copy_from_slice(from); }
        p
    }
    /// One cat as a picture of its own.
    pub fn still(&mut self, s: Option<&Shot>, w: i32, h: i32) -> Pixmap {
        let Some(s) = s else { return Pixmap::new(w as u32, h as u32).unwrap() }; let was = (self.w, self.h);
        unsafe {
            let (t, f) = (self.gl.create_texture().unwrap(), self.gl.create_framebuffer().unwrap());
            self.canvas(f, t, w, h);
            self.fresh(w, h, [0.0; 4]); self.cat(s, None); let p = self.read();
            self.gl.bind_framebuffer(glow::FRAMEBUFFER, self.copy.map(|c| c.0)); self.gl.delete_framebuffer(f); self.gl.delete_texture(t); (self.w, self.h) = was; p
        }
    }
    pub fn wait(&self) { unsafe { self.gl.finish(); } }
}
impl Drop for Gpu {
    fn drop(&mut self) {
        let e = self.e; (e.current)(self.d, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut()); (e.destroy_context)(self.d, self.ctx); (e.destroy_surface)(self.d, self.off); (e.terminate)(self.d);
        if let Some(x) = self.x { if let Ok(l) = x11_dl::xlib::Xlib::open() { unsafe { (l.XCloseDisplay)(x as _); } } }
    }
}
fn bytes<T>(v: &[T]) -> &[u8] { unsafe { std::slice::from_raw_parts(v.as_ptr() as *const u8, size_of_val(v)) } }
/// Copies a picture into a window without the graphics card.
pub fn put(display: P, window: u64, p: &Pixmap) {
    let Ok(l) = x11_dl::xlib::Xlib::open() else { return }; let mut b: Vec<u8> = p.data().chunks_exact(4).flat_map(|c| [c[2], c[1], c[0], c[3]]).collect(); let (d, w, h) = (display as *mut x11_dl::xlib::Display, p.width(), p.height());
    unsafe { let gc = (l.XCreateGC)(d, window, 0, std::ptr::null_mut()); let i = (l.XCreateImage)(d, std::ptr::null_mut(), 32, 2, 0, b.as_mut_ptr() as _, w, h, 32, w as i32 * 4); (l.XPutImage)(d, window, gc, i, 0, 0, 0, 0, w, h); (l.XFree)(i as _); (l.XFreeGC)(d, gc); (l.XFlush)(d); }
}
