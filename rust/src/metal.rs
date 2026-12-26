//! Metal, straight into a layer of a window.
use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::ffi::c_void;
use std::ptr::NonNull;
use std::rc::Rc;

use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_core_foundation::CGSize;
use objc2_core_graphics::{CGColorSpace, kCGColorSpaceSRGB};
use objc2_foundation::NSString;
use objc2_metal::*;
use objc2_quartz_core::{CAMetalDrawable, CAMetalLayer, CATransaction, kCAGravityTopLeft};
use tiny_skia::Pixmap;

use crate::rig::Prim;
use crate::shader::{Area, Shot, Vertex, msl, overlap};

pub type Fail = Box<dyn std::error::Error + Send + Sync>;
type P<T> = Retained<ProtocolObject<T>>;
/// Something with a layer to draw in.
pub trait Window { fn layer(&self) -> Retained<CAMetalLayer>; fn see_through(&self) -> bool { false } }
/// A layer glides to its new place unless it is told not to.
pub fn at_once<R>(f: impl FnOnce() -> R) -> R { CATransaction::begin(); CATransaction::setDisableActions(true); let r = f(); CATransaction::commit(); r }

/// A window that can be drawn in.
pub struct Surface { layer: Retained<CAMetalLayer>, clear: bool, w: i32, h: i32 }
impl Drop for Surface { fn drop(&mut self) { self.layer.removeFromSuperlayer(); } }
/// Made once: everything that draws belongs to the main thread.
struct Card { dev: P<dyn MTLDevice>, queue: P<dyn MTLCommandQueue>, cat: P<dyn MTLRenderPipelineState>, flat: P<dyn MTLRenderPipelineState>, near: P<dyn MTLSamplerState> }
thread_local! { static CARD: OnceCell<Rc<Card>> = const { OnceCell::new() }; }
/// The picture that is being drawn.
struct Pass { list: P<dyn MTLCommandBuffer>, pen: P<dyn MTLRenderCommandEncoder>, to: P<dyn MTLTexture>, shown: Option<P<dyn CAMetalDrawable>> }
pub struct Gpu { card: Rc<Card>, pass: RefCell<Option<Pass>>, last: Option<P<dyn MTLCommandBuffer>>, textures: HashMap<u64, (P<dyn MTLTexture>, i32, i32)>, w: i32, h: i32, pub name: String,
    /// Every Mac has a graphics card.
    pub soft: bool }

const GONE: &str = "the graphics card is gone";
fn start() -> Result<Card, Fail> {
    let dev = MTLCreateSystemDefaultDevice().ok_or("Metal is not available on this Mac")?; let queue = dev.newCommandQueue().ok_or(GONE)?; let lib = dev.newLibraryWithSource_options_error(&NSString::from_str(&msl()), None).map_err(|e| format!("the shader does not compile: {e}"))?;
    let program = |v: &str, f: &str| -> Result<_, Fail> {
        let d = MTLRenderPipelineDescriptor::new(); let get = |n| lib.newFunctionWithName(&NSString::from_str(n)); d.setVertexFunction(get(v).as_deref()); d.setFragmentFunction(get(f).as_deref());
        let c = unsafe { d.colorAttachments().objectAtIndexedSubscript(0) }; c.setPixelFormat(MTLPixelFormat::BGRA8Unorm); c.setBlendingEnabled(true);
        c.setSourceRGBBlendFactor(MTLBlendFactor::One); c.setSourceAlphaBlendFactor(MTLBlendFactor::One); c.setDestinationRGBBlendFactor(MTLBlendFactor::OneMinusSourceAlpha); c.setDestinationAlphaBlendFactor(MTLBlendFactor::OneMinusSourceAlpha);
        Ok(dev.newRenderPipelineStateWithDescriptor_error(&d).map_err(|e| format!("the shader does not work: {e}"))?)
    };
    let s = MTLSamplerDescriptor::new(); s.setMinFilter(MTLSamplerMinMagFilter::Linear); s.setMagFilter(MTLSamplerMinMagFilter::Linear); let near = dev.newSamplerStateWithDescriptor(&s).ok_or(GONE)?;
    Ok(Card { cat: program("cat_v", "cat_f")?, flat: program("flat_v", "flat_f")?, near, queue, dev })
}
fn sheet(w: i32, h: i32, f: MTLPixelFormat) -> Retained<MTLTextureDescriptor> { unsafe { MTLTextureDescriptor::texture2DDescriptorWithPixelFormat_width_height_mipmapped(f, w.max(1) as usize, h.max(1) as usize, false) } }
fn raw<T: ?Sized>(v: &T) -> NonNull<c_void> { NonNull::from(v).cast() }

impl Gpu {
    pub fn offscreen() -> Result<Gpu, Fail> {
        let card = CARD.with(|c| match c.get() { Some(c) => Ok::<_, Fail>(c.clone()), None => { let n = Rc::new(start()?); _ = c.set(n.clone()); Ok(n) } })?;
        Ok(Gpu { name: format!("Metal on {}", card.dev.name()), card, pass: None.into(), last: None, textures: HashMap::new(), w: 1, h: 1, soft: false })
    }
    pub fn surface(&self, window: &impl Window) -> Result<Surface, Fail> {
        let (l, clear) = (window.layer(), window.see_through()); l.setDevice(Some(&self.card.dev)); l.setPixelFormat(MTLPixelFormat::BGRA8Unorm); l.setOpaque(!clear); l.setColorspace(CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB })).as_deref());
        l.setFramebufferOnly(crate::model::OWN.is_none());       // the tests read it back
        if clear { l.setContentsGravity(unsafe { kCAGravityTopLeft }); } Ok(Surface { layer: l, clear, w: 0, h: 0 })
    }

    fn open(&self, to: P<dyn MTLTexture>, shown: Option<P<dyn CAMetalDrawable>>, clear: Option<[f32; 4]>) -> Option<Pass> {
        let list = self.card.queue.commandBuffer()?; let d = MTLRenderPassDescriptor::new(); let a = unsafe { d.colorAttachments().objectAtIndexedSubscript(0) }; a.setTexture(Some(&to)); a.setStoreAction(MTLStoreAction::Store);
        a.setLoadAction(if clear.is_some() { MTLLoadAction::Clear } else { MTLLoadAction::Load }); if let Some([red, green, blue, alpha]) = clear.map(|c| c.map(f64::from)) { a.setClearColor(MTLClearColor { red, green, blue, alpha }); }
        let pen = list.renderCommandEncoderWithDescriptor(&d)?; Some(Pass { list, pen, to, shown })
    }
    /// Everything until `end` goes into this window. While it cannot be seen there may be nothing to draw on; then nothing is drawn.
    pub fn begin(&mut self, s: &mut Surface, w: i32, h: i32, clear: [f32; 4]) -> Result<(), Fail> {
        self.drop_pass(); (self.w, self.h) = (w, h);
        if (s.w, s.h) != (w, h) {
            (s.w, s.h) = (w, h); at_once(|| { s.layer.setDrawableSize(CGSize::new(w as f64, h as f64)); if let Some(up) = s.layer.superlayer().filter(|_| !s.clear) { let b = up.bounds(); s.layer.setFrame(b); s.layer.setContentsScale(w as f64 / b.size.width.max(1.0)); } });
        }
        let p = s.layer.nextDrawable().and_then(|d| self.open(d.texture(), Some(d), Some(clear))); self.pass.replace(p); Ok(())
    }
    /// A list that was begun has to be ended, even when nobody wants it any more.
    fn drop_pass(&mut self) { if let Some(p) = self.pass.take() { p.pen.endEncoding(); } }
    pub fn end(&mut self, _: &Surface) -> Result<(), Fail> { if let Some(p) = self.pass.take() { p.pen.endEncoding(); if let Some(d) = &p.shown { p.list.presentDrawable(ProtocolObject::from_ref(&**d)); } p.list.commit(); self.last = Some(p.list); } Ok(()) }

    /// Where on the picture, and which part of that. False when none of it can be seen.
    fn place(&self, p: &Pass, v: Area, c: Area) -> bool {
        let c = overlap(c, [0, 0, self.w, self.h]); if c[2] == 0 || c[3] == 0 { return false; }
        p.pen.setViewport(MTLViewport { originX: v[0] as f64, originY: v[1] as f64, width: v[2] as f64, height: v[3] as f64, znear: 0.0, zfar: 1.0 }); p.pen.setScissorRect(MTLScissorRect { x: c[0] as usize, y: c[1] as usize, width: c[2] as usize, height: c[3] as usize }); true
    }
    fn buffer<T>(&self, v: &[T]) -> Option<P<dyn MTLBuffer>> { if v.is_empty() { return None; } unsafe { self.card.dev.newBufferWithBytes_length_options(raw(v), size_of_val(v), MTLResourceOptions::StorageModeShared) } }
    pub fn cat(&mut self, s: &Shot, clip: Option<Area>) {
        let pass = self.pass.borrow(); let Some(p) = &*pass else { return }; if !self.place(p, s.area, clip.map_or(s.area, |c| overlap(c, s.area))) { return; } let Some(b) = self.buffer::<Prim>(&s.prims) else { return };
        unsafe { p.pen.setRenderPipelineState(&self.card.cat); p.pen.setFragmentBytes_length_atIndex(raw(&s.u), size_of_val(&s.u), 0); p.pen.setFragmentBuffer_offset_atIndex(Some(&b), 0, 1); p.pen.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::Triangle, 0, 3); }
    }
    pub fn mesh(&mut self, v: &[Vertex], i: &[u32], texture: u64, c: Area) {
        let pass = self.pass.borrow(); let (Some(p), Some((t, ..))) = (&*pass, self.textures.get(&texture)) else { return }; if !self.place(p, [0, 0, self.w, self.h], c) { return; } let (Some(corners), Some(order)) = (self.buffer(v), self.buffer(i)) else { return }; let size = [self.w as f32, self.h as f32];
        unsafe {
            p.pen.setRenderPipelineState(&self.card.flat); p.pen.setVertexBuffer_offset_atIndex(Some(&corners), 0, 0); p.pen.setVertexBytes_length_atIndex(raw(&size), 8, 1); p.pen.setFragmentTexture_atIndex(Some(t), 0); p.pen.setFragmentSamplerState_atIndex(Some(&self.card.near), 0);
            p.pen.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset(MTLPrimitiveType::Triangle, i.len(), MTLIndexType::UInt32, &order, 0);
        }
    }
    /// Stores a picture, or with `part` changes a piece of one that is there. A whole picture is always a new one, as the card may still be drawing the old.
    pub fn texture(&mut self, id: u64, w: i32, h: i32, part: Option<(i32, i32)>, rgba: &[u8]) {
        let (x, y) = part.unwrap_or_default(); let old = part.and_then(|_| self.textures.get(&id)).map(|t| t.0.clone()); let Some(t) = old.or_else(|| self.card.dev.newTextureWithDescriptor(&sheet(w, h, MTLPixelFormat::RGBA8Unorm))) else { return };
        let r = MTLRegion { origin: MTLOrigin { x: x as usize, y: y as usize, z: 0 }, size: MTLSize { width: w as usize, height: h as usize, depth: 1 } }; if w > 0 && h > 0 { unsafe { t.replaceRegion_mipmapLevel_withBytes_bytesPerRow(r, 0, raw(rgba), w as usize * 4); } } if part.is_none() { self.textures.insert(id, (t, w, h)); }
    }
    pub fn drop_texture(&mut self, id: u64) { self.textures.remove(&id); }

    /// What has been drawn since `begin`.
    pub fn read(&self) -> Pixmap {
        let mut to = Pixmap::new(self.w as u32, self.h as u32).unwrap(); let Some(p) = self.pass.take() else { return to }; p.pen.endEncoding(); let (w, h) = (self.w as usize, self.h as usize);
        if let (Some(b), Some(e)) = (self.card.dev.newBufferWithLength_options(w * h * 4, MTLResourceOptions::StorageModeShared), p.list.blitCommandEncoder()) {
            unsafe { e.copyFromTexture_sourceSlice_sourceLevel_sourceOrigin_sourceSize_toBuffer_destinationOffset_destinationBytesPerRow_destinationBytesPerImage(&p.to, 0, 0, MTLOrigin { x: 0, y: 0, z: 0 }, MTLSize { width: w, height: h, depth: 1 }, &b, 0, w * 4, w * h * 4); }
            e.endEncoding(); p.list.commit(); p.list.waitUntilCompleted(); let from = unsafe { std::slice::from_raw_parts(b.contents().as_ptr() as *const u8, w * h * 4) };
            for (a, b) in to.data_mut().chunks_exact_mut(4).zip(from.chunks_exact(4)) { a.copy_from_slice(&[b[2], b[1], b[0], b[3]]); }
        }
        let next = self.open(p.to, p.shown, None); self.pass.replace(next); to
    }
    /// One cat as a picture of its own.
    pub fn still(&mut self, s: Option<&Shot>, w: i32, h: i32) -> Pixmap {
        let empty = || Pixmap::new(w as u32, h as u32).unwrap(); let Some(s) = s else { return empty() }; let d = sheet(w, h, MTLPixelFormat::BGRA8Unorm); d.setUsage(MTLTextureUsage::RenderTarget); d.setStorageMode(MTLStorageMode::Private);
        let Some(p) = self.card.dev.newTextureWithDescriptor(&d).and_then(|t| self.open(t, None, Some([0.0; 4]))) else { return empty() };
        let was = (self.pass.replace(Some(p)), self.w, self.h); (self.w, self.h) = (w, h); self.cat(s, None); let p = self.read(); self.drop_pass(); (self.w, self.h) = (was.1, was.2); self.pass.replace(was.0); p
    }
    pub fn wait(&self) { if let Some(l) = &self.last { l.waitUntilCompleted(); } }
}
impl Drop for Gpu { fn drop(&mut self) { self.drop_pass(); } }
