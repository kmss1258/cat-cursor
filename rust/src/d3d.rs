//! Direct3D 11, which every Windows 10 and 11 has, straight into a window. DirectComposition puts the see-through ones on the screen.
use std::collections::HashMap;

use tiny_skia::Pixmap;
use windows::Win32::Foundation::{HMODULE, HWND, RECT};
use windows::Win32::Graphics::Direct3D::{D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP, D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST, Fxc::{D3DCOMPILE_OPTIMIZATION_LEVEL3, D3DCompile}, ID3DBlob};
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::DirectComposition::{DCompositionCreateDevice, IDCompositionDevice, IDCompositionTarget, IDCompositionVisual};
use windows::Win32::Graphics::Dxgi::{Common::*, *};
use windows::core::{Interface, PCSTR, s};

use crate::rig::MOST;
use crate::shader::{Area, HLSL, Shot, Vertex};

pub type Fail = Box<dyn std::error::Error + Send + Sync>;
/// Something with a window of its own.
pub trait Window { fn hwnd(&self) -> HWND; fn see_through(&self) -> bool { false } }

/// A window that can be drawn in.
pub struct Surface { swap: IDXGISwapChain1, _shown: Option<(IDCompositionTarget, IDCompositionVisual, IDCompositionDevice)>, w: i32, h: i32 }
type Target = (ID3D11Texture2D, ID3D11RenderTargetView);
pub struct Gpu { ctx: ID3D11DeviceContext, cat: (ID3D11VertexShader, ID3D11PixelShader), flat: (ID3D11VertexShader, ID3D11PixelShader, ID3D11InputLayout), blocks: [Option<ID3D11Buffer>; 2], size: ID3D11Buffer, corners: (Option<ID3D11Buffer>, usize), order: (Option<ID3D11Buffer>, usize), done: ID3D11Query,
    textures: HashMap<u64, (ID3D11Texture2D, Option<ID3D11ShaderResourceView>, i32, i32)>, to: Option<Target>, w: i32, h: i32, dev: ID3D11Device, pub name: String,
    /// There is no graphics card: the processor does the drawing.
    pub soft: bool }

const FLAT: &str = "cbuffer C0 : register(b0) { float2 size; }; Texture2D tex : register(t0); SamplerState near : register(s0); struct V { float4 at : SV_Position; float2 uv : TEXCOORD; float4 color : COLOR; };
V vs(float2 at : POSITION, float2 uv : TEXCOORD, float4 color : COLOR) { V v; v.at = float4(at.x / size.x * 2 - 1, 1 - at.y / size.y * 2, 0, 1); v.uv = uv; v.color = color; return v; }
float4 fs(V v) : SV_Target { return v.color * tex.Sample(near, v.uv); }";

/// Calls something that hands its result over through a pointer.
fn make<T>(f: impl FnOnce(*mut Option<T>) -> windows::core::Result<()>) -> Result<T, Fail> { let mut o = None; f(&mut o)?; o.ok_or_else(|| "Direct3D gave nothing back".into()) }
fn compile(src: &str, entry: PCSTR, kind: PCSTR) -> Result<ID3DBlob, Fail> {
    let (mut code, mut errors) = (None, None); let r = unsafe { D3DCompile(src.as_ptr() as _, src.len(), None, None, None, entry, kind, D3DCOMPILE_OPTIMIZATION_LEVEL3, 0, &mut code, Some(&mut errors)) };
    if let Err(e) = r { return Err(format!("the shader does not compile: {}", errors.map_or(e.to_string(), |b| String::from_utf8_lossy(bytes(&b)).into_owned())).into()); } code.ok_or_else(|| "the shader is empty".into())
}
fn bytes(b: &ID3DBlob) -> &[u8] { unsafe { std::slice::from_raw_parts(b.GetBufferPointer() as _, b.GetBufferSize()) } }

impl Gpu {
    pub fn offscreen() -> Result<Gpu, Fail> {
        unsafe {
            let start = |kind| -> windows::core::Result<(Option<ID3D11Device>, Option<ID3D11DeviceContext>)> { let (mut d, mut c) = (None, None); D3D11CreateDevice(None, kind, HMODULE::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, None, D3D11_SDK_VERSION, Some(&mut d), None, Some(&mut c))?; Ok((d, c)) };
            let (dev, ctx) = start(D3D_DRIVER_TYPE_HARDWARE).or_else(|_| start(D3D_DRIVER_TYPE_WARP))?; let (dev, ctx) = (dev.ok_or("no Direct3D 11")?, ctx.ok_or("no Direct3D 11")?);
            let about = dev.cast::<IDXGIDevice>()?.GetAdapter()?.GetDesc()?; let name = String::from_utf16_lossy(&about.Description); let soft = (about.VendorId, about.DeviceId) == (0x1414, 0x8C);       // Windows' own renderer
            let shaders = |src: &str| -> Result<(ID3DBlob, ID3D11VertexShader, ID3D11PixelShader), Fail> { let (v, f) = (compile(src, s!("vs"), s!("vs_4_0"))?, compile(src, s!("fs"), s!("ps_4_0"))?); let (a, b) = (make(|o| dev.CreateVertexShader(bytes(&v), None, Some(o)))?, make(|o| dev.CreatePixelShader(bytes(&f), None, Some(o)))?); Ok((v, a, b)) };
            let (_, cv, cf) = shaders(HLSL)?; let (code, v, f) = shaders(FLAT)?; let part = |name, format, at| D3D11_INPUT_ELEMENT_DESC { SemanticName: name, Format: format, AlignedByteOffset: at, InputSlotClass: D3D11_INPUT_PER_VERTEX_DATA, ..Default::default() };
            let layout = make(|o| dev.CreateInputLayout(&[part(s!("POSITION"), DXGI_FORMAT_R32G32_FLOAT, 0), part(s!("TEXCOORD"), DXGI_FORMAT_R32G32_FLOAT, 8), part(s!("COLOR"), DXGI_FORMAT_R8G8B8A8_UNORM, 16)], bytes(&code), Some(o)))?;
            let block = |n: usize| make(|o| dev.CreateBuffer(&D3D11_BUFFER_DESC { ByteWidth: n as u32, BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32, ..Default::default() }, None, Some(o)));
            let blend = make(|o| dev.CreateBlendState(&{ let mut b = D3D11_BLEND_DESC::default(); b.RenderTarget[0] = D3D11_RENDER_TARGET_BLEND_DESC { BlendEnable: true.into(), SrcBlend: D3D11_BLEND_ONE, DestBlend: D3D11_BLEND_INV_SRC_ALPHA, BlendOp: D3D11_BLEND_OP_ADD, SrcBlendAlpha: D3D11_BLEND_ONE, DestBlendAlpha: D3D11_BLEND_INV_SRC_ALPHA, BlendOpAlpha: D3D11_BLEND_OP_ADD, RenderTargetWriteMask: 15 }; b }, Some(o)))?;
            let raster = make(|o| dev.CreateRasterizerState(&D3D11_RASTERIZER_DESC { FillMode: D3D11_FILL_SOLID, CullMode: D3D11_CULL_NONE, ScissorEnable: true.into(), DepthClipEnable: true.into(), ..Default::default() }, Some(o)))?;
            let near = make(|o| dev.CreateSamplerState(&D3D11_SAMPLER_DESC { Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR, AddressU: D3D11_TEXTURE_ADDRESS_CLAMP, AddressV: D3D11_TEXTURE_ADDRESS_CLAMP, AddressW: D3D11_TEXTURE_ADDRESS_CLAMP, MaxLOD: f32::MAX, ComparisonFunc: D3D11_COMPARISON_NEVER, ..Default::default() }, Some(o)))?;
            let done = make(|o| dev.CreateQuery(&D3D11_QUERY_DESC { Query: D3D11_QUERY_EVENT, MiscFlags: 0 }, Some(o)))?;
            ctx.OMSetBlendState(&blend, None, u32::MAX); ctx.RSSetState(&raster); ctx.PSSetSamplers(0, Some(&[Some(near)])); ctx.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            Ok(Gpu { blocks: [Some(block(size_of::<crate::rig::Uniforms>())?), Some(block(MOST * size_of::<crate::rig::Prim>())?)], size: block(16)?, cat: (cv, cf), flat: (v, f, layout), corners: (None, 0), order: (None, 0), done, textures: HashMap::new(), to: None, w: 1, h: 1, ctx, dev, name: format!("Direct3D on {}", name.trim_end_matches('\0')), soft })
        }
    }
    pub fn surface(&self, window: &impl Window) -> Result<Surface, Fail> {
        unsafe {
            let card: IDXGIDevice = self.dev.cast()?; let shop: IDXGIFactory2 = card.GetAdapter()?.GetParent()?; let clear = window.see_through();
            let kind = DXGI_SWAP_CHAIN_DESC1 { Width: 1, Height: 1, Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: ONE, BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT, BufferCount: 2, Scaling: if clear { DXGI_SCALING_STRETCH } else { DXGI_SCALING_NONE }, SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL, AlphaMode: if clear { DXGI_ALPHA_MODE_PREMULTIPLIED } else { DXGI_ALPHA_MODE_IGNORE }, ..Default::default() };
            if !clear { let swap = shop.CreateSwapChainForHwnd(&self.dev, window.hwnd(), &kind, None, None)?; shop.MakeWindowAssociation(window.hwnd(), DXGI_MWA_NO_ALT_ENTER)?; return Ok(Surface { swap, _shown: None, w: 1, h: 1 }); }
            let d: IDCompositionDevice = DCompositionCreateDevice(&card)?; let swap = shop.CreateSwapChainForComposition(&self.dev, &kind, None)?; let (t, v) = (d.CreateTargetForHwnd(window.hwnd(), true)?, d.CreateVisual()?); v.SetContent(&swap)?; t.SetRoot(&v)?; d.Commit()?; Ok(Surface { swap, _shown: Some((t, v, d)), w: 1, h: 1 })
        }
    }

    /// Everything until `end` goes into this window.
    pub fn begin(&mut self, s: &mut Surface, w: i32, h: i32, clear: [f32; 4]) -> Result<(), Fail> {
        unsafe {
            self.to = None; if (s.w, s.h) != (w, h) { self.ctx.OMSetRenderTargets(None, None); s.swap.ResizeBuffers(0, w as u32, h as u32, DXGI_FORMAT_UNKNOWN, DXGI_SWAP_CHAIN_FLAG(0))?; (s.w, s.h) = (w, h); }
            let t = self.target(s.swap.GetBuffer(0)?)?; self.fresh(Some(t), w, h, Some(clear)); Ok(())
        }
    }
    fn target(&self, t: ID3D11Texture2D) -> Result<Target, Fail> { let v = make(|o| unsafe { self.dev.CreateRenderTargetView(&t, None, Some(o)) })?; Ok((t, v)) }
    fn fresh(&mut self, t: Option<Target>, w: i32, h: i32, clear: Option<[f32; 4]>) {
        (self.w, self.h) = (w, h); self.to = t; unsafe { let v = self.to.as_ref().map(|t| t.1.clone()); if let (Some(v), Some(c)) = (&v, clear) { self.ctx.ClearRenderTargetView(v, &c); } self.ctx.OMSetRenderTargets(Some(&[v]), None); }
    }
    pub fn end(&mut self, s: &Surface) -> Result<(), Fail> { self.to = None; unsafe { s.swap.Present(0, DXGI_PRESENT(0)).ok()?; } Ok(()) }       // the program keeps the time itself

    fn place(&self, v: Area, c: Area) { unsafe { self.ctx.RSSetViewports(Some(&[D3D11_VIEWPORT { TopLeftX: v[0] as f32, TopLeftY: v[1] as f32, Width: v[2] as f32, Height: v[3] as f32, MinDepth: 0.0, MaxDepth: 1.0 }])); self.ctx.RSSetScissorRects(Some(&[RECT { left: c[0], top: c[1], right: c[0] + c[2], bottom: c[1] + c[3] }])); } }
    pub fn cat(&mut self, s: &Shot, clip: Option<Area>) {
        let c = clip.map_or(s.area, |c| crate::shader::overlap(c, s.area)); self.place(s.area, c); let mut all = [crate::rig::Prim::default(); MOST]; all[..s.prims.len()].copy_from_slice(&s.prims);
        unsafe {
            let c = &self.ctx; c.UpdateSubresource(self.blocks[0].as_ref().unwrap(), 0, None, &s.u as *const _ as _, 0, 0); c.UpdateSubresource(self.blocks[1].as_ref().unwrap(), 0, None, all.as_ptr() as _, 0, 0);
            c.IASetInputLayout(None); c.VSSetShader(&self.cat.0, None); c.PSSetShader(&self.cat.1, None); c.PSSetConstantBuffers(0, Some(&self.blocks)); c.Draw(3, 0);
        }
    }
    pub fn mesh(&mut self, v: &[Vertex], i: &[u32], texture: u64, c: Area) {
        let Some((_, view, ..)) = self.textures.get(&texture) else { return }; let view = [view.clone()];
        if fill(&self.dev, &self.ctx, &mut self.corners, v, D3D11_BIND_VERTEX_BUFFER).is_err() || fill(&self.dev, &self.ctx, &mut self.order, i, D3D11_BIND_INDEX_BUFFER).is_err() { return; }       // the card is gone, as `end` will say
        self.place([0, 0, self.w, self.h], c); let x = &self.ctx;
        unsafe {
            x.UpdateSubresource(&self.size, 0, None, [self.w as f32, self.h as f32, 0.0, 0.0].as_ptr() as _, 0, 0); x.VSSetConstantBuffers(0, Some(&[Some(self.size.clone())])); x.VSSetShader(&self.flat.0, None); x.PSSetShader(&self.flat.1, None); x.PSSetShaderResources(0, Some(&view)); x.IASetInputLayout(&self.flat.2);
            x.IASetVertexBuffers(0, 1, Some(&self.corners.0), Some(&(size_of::<Vertex>() as u32)), Some(&0)); x.IASetIndexBuffer(self.order.0.as_ref(), DXGI_FORMAT_R32_UINT, 0); x.DrawIndexed(i.len() as u32, 0, 0);
        }
    }
    /// Stores a picture, or with `part` changes a piece of one that is there.
    pub fn texture(&mut self, id: u64, w: i32, h: i32, part: Option<(i32, i32)>, rgba: &[u8]) {
        let part = part.or(self.textures.get(&id).filter(|t| (t.2, t.3) == (w, h)).map(|_| (0, 0)));
        unsafe {
            if let (Some((x, y)), Some((t, ..))) = (part, self.textures.get(&id)) { self.ctx.UpdateSubresource(t, 0, Some(&D3D11_BOX { left: x as u32, top: y as u32, front: 0, right: (x + w) as u32, bottom: (y + h) as u32, back: 1 }), rgba.as_ptr() as _, w as u32 * 4, 0); return; }
            let first = D3D11_SUBRESOURCE_DATA { pSysMem: rgba.as_ptr() as _, SysMemPitch: w as u32 * 4, SysMemSlicePitch: 0 }; self.textures.remove(&id);
            let Ok(t) = make(|o| self.dev.CreateTexture2D(&sheet(w, h, DXGI_FORMAT_R8G8B8A8_UNORM, D3D11_BIND_SHADER_RESOURCE), Some(&first), Some(o))) else { return }; let v = make(|o| self.dev.CreateShaderResourceView(&t, None, Some(o))).ok(); self.textures.insert(id, (t, v, w, h));
        }
    }
    pub fn drop_texture(&mut self, id: u64) { self.textures.remove(&id); }

    /// What has been drawn since `begin`.
    pub fn read(&self) -> Pixmap {
        let mut p = Pixmap::new(self.w as u32, self.h as u32).unwrap(); let Some((from, _)) = &self.to else { return p }; let kind = D3D11_TEXTURE2D_DESC { Usage: D3D11_USAGE_STAGING, CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32, ..sheet(self.w, self.h, DXGI_FORMAT_B8G8R8A8_UNORM, D3D11_BIND_FLAG(0)) };
        unsafe {
            let Ok(t) = make(|o| self.dev.CreateTexture2D(&kind, None, Some(o))) else { return p }; self.ctx.CopyResource(&t, from); let mut m = D3D11_MAPPED_SUBRESOURCE::default(); if self.ctx.Map(&t, 0, D3D11_MAP_READ, 0, Some(&mut m)).is_err() { return p; }
            for (y, row) in p.data_mut().chunks_exact_mut(self.w as usize * 4).enumerate() { let from = std::slice::from_raw_parts((m.pData as *const u8).add(y * m.RowPitch as usize), row.len()); for (a, b) in row.chunks_exact_mut(4).zip(from.chunks_exact(4)) { a.copy_from_slice(&[b[2], b[1], b[0], b[3]]); } } self.ctx.Unmap(&t, 0);
        }
        p
    }
    /// One cat as a picture of its own.
    pub fn still(&mut self, s: Option<&Shot>, w: i32, h: i32) -> Pixmap {
        let empty = || Pixmap::new(w as u32, h as u32).unwrap(); let Some(s) = s else { return empty() };
        let Ok(t) = make(|o| unsafe { self.dev.CreateTexture2D(&sheet(w, h, DXGI_FORMAT_B8G8R8A8_UNORM, D3D11_BIND_RENDER_TARGET), None, Some(o)) }).and_then(|t| self.target(t)) else { return empty() };
        let was = (self.to.take(), self.w, self.h); self.fresh(Some(t), w, h, Some([0.0; 4])); self.cat(s, None); let p = self.read(); self.fresh(was.0, was.1, was.2, None); p
    }
    pub fn wait(&self) { unsafe { self.ctx.End(&self.done); while !self.finished() { std::thread::sleep(std::time::Duration::from_millis(1)); } } }
    unsafe fn finished(&self) -> bool { let mut on = windows::core::BOOL(0); unsafe { self.ctx.GetData(&self.done, Some(&mut on as *mut _ as _), 4, 0).is_err() || on.as_bool() } }
}
const ONE: DXGI_SAMPLE_DESC = DXGI_SAMPLE_DESC { Count: 1, Quality: 0 };
fn sheet(w: i32, h: i32, format: DXGI_FORMAT, bind: D3D11_BIND_FLAG) -> D3D11_TEXTURE2D_DESC { D3D11_TEXTURE2D_DESC { Width: w as u32, Height: h as u32, MipLevels: 1, ArraySize: 1, Format: format, SampleDesc: ONE, Usage: D3D11_USAGE_DEFAULT, BindFlags: bind.0 as u32, CPUAccessFlags: 0, MiscFlags: 0 } }
/// Puts a list where the card can read it, in a buffer that grows when it has to.
fn fill<T>(dev: &ID3D11Device, ctx: &ID3D11DeviceContext, b: &mut (Option<ID3D11Buffer>, usize), v: &[T], bind: D3D11_BIND_FLAG) -> Result<(), Fail> {
    let n = size_of_val(v); if n == 0 { return Err("nothing to draw".into()); }
    unsafe {
        if b.1 < n || b.0.is_none() { let room = n.next_power_of_two().max(4096); *b = (Some(make(|o| dev.CreateBuffer(&D3D11_BUFFER_DESC { ByteWidth: room as u32, Usage: D3D11_USAGE_DYNAMIC, BindFlags: bind.0 as u32, CPUAccessFlags: D3D11_CPU_ACCESS_WRITE.0 as u32, ..Default::default() }, None, Some(o)))?), room); }
        let r = b.0.as_ref().unwrap(); let mut m = D3D11_MAPPED_SUBRESOURCE::default(); ctx.Map(r, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut m))?; std::ptr::copy_nonoverlapping(v.as_ptr() as *const u8, m.pData as *mut u8, n); ctx.Unmap(r, 0);
    }
    Ok(())
}
