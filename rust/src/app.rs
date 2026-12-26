//! The program itself: its window, its icon in the corner of the screen, and everything that can ask it for something.
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use egui::epaint::Primitive;
use egui::{Context, Rect, TextureId, ViewportId, pos2, vec2};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition};
use winit::event::{StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::window::{Icon, Window, WindowId};

use crate::desk::Desk;
use crate::gpu::{Fail, Gpu, Surface};
use crate::model::Model;
use crate::overlay::{Cat, Link, NOBODY, Wish};
use crate::pose::Act;
use crate::screens::{self, Here, Mech, Play};
use crate::shader::{Area, Vertex};
use crate::studio::Studio;
use crate::style::Style;
use crate::tray::{Menu, Tray};
use crate::ui::{self, Art, BLACK, Board, CARD, GOLD, Letters, Live, PAGE, Place, SIDE};
use crate::{clip::Clip, os, still};

/// What other threads, the tray and the system can ask for.
pub enum Say { Look, Open(Option<usize>), Flip, Quit, Style(String), Yarn, Sounds, Pick, Picture(PathBuf), Ask(Box<dyn FnOnce(&mut App) + Send>), Access(accesskit_winit::Event) }
impl From<accesskit_winit::Event> for Say { fn from(e: accesskit_winit::Event) -> Say { Say::Access(e) } }
pub type Door = EventLoopProxy<Say>;

enum Page { Play(Play), Sprites(Option<Act>), Mech(Mech), Studio(Box<Studio>) }
pub struct Win { surface: Surface, gpu: Gpu, state: egui_winit::State, pub ctx: Context, letters: Letters, art: Art, page: Page, tab: usize, pub desk: Desk, icon: Option<Arc<Style>>, zoom: f32, last: Instant, next: Option<Instant>, gap: Duration, moving: bool, covered: bool, pub window: Window }     // the drawing has to go before the window
pub struct App { pub model: Model, pub cat: Cat, pub win: Option<Win>, pub tab: usize, door: Door, tray: Option<Tray>, menu: Menu, icon: Option<Arc<Style>>, on: bool, hidden: bool, test: Option<String> }

impl App {
    pub fn run(tab: usize, hidden: bool, test: Option<String>) -> Result<(), Fail> {
        let mut b = EventLoop::<Say>::with_user_event(); #[cfg(target_os = "macos")] os::shape(&mut b); let el = b.build()?; el.listen_device_events(winit::event_loop::DeviceEvents::Never); let door = el.create_proxy(); let model = Model::new(); let tell = |s: fn() -> Say| { let d = door.clone(); move || _ = d.send_event(s()) };
        let cat = Cat::new(Link { now: model.shared(), wishes: Default::default(), seen: NOBODY.into(), test: Default::default(), changed: Box::new(tell(|| Say::Look)) });
        os::hotkey(tell(|| Say::Flip)); if test.is_none() { crate::again::listen(tell(|| Say::Open(None)), tell(|| Say::Quit)); }
        let mut app = App { model, cat, win: None, tab, door, tray: None, menu: Menu::default(), icon: None, on: false, hidden, test }; el.run_app(&mut app)?; Ok(())
    }
    /// Everything that follows from the settings: the cat, the menu and the icons.
    fn sync(&mut self) {
        let on = self.model.set.enabled; if on != self.on { self.on = on; if on { self.cat.start(); } else { self.cat.stop(); } }
        let menu = Menu { on, yarn: self.cat.link.seen().yarn, sounds: self.model.set.sounds, styles: self.model.all().map(|s| (s.id.clone(), s.name.clone())).collect(), chosen: self.model.current().id.clone() };
        let style = self.model.current().clone(); let old = |i: &Option<Arc<Style>>| i.as_ref().is_none_or(|s| *s != style);
        if let Some(t) = &mut self.tray {
            if old(&self.icon) {
                // Only one connection to the graphics card at a time belongs to this thread.
                let p = match &mut self.win { Some(w) => Some(still::head(&mut w.gpu, &style, 64)), None => Gpu::offscreen().ok().map(|mut g| still::head(&mut g, &style, 64)) }; if let Some(p) = p { t.icon(&p); } self.icon = Some(style.clone());
            }
            if menu != self.menu { t.menu(&menu); self.menu = menu; }
        }
        if let Some(w) = &mut self.win { if old(&w.icon) { #[cfg(target_os = "macos")] os::dock(&still::app_icon(&mut w.gpu, &style, 512)); let p = still::app_icon(&mut w.gpu, &style, 128); w.window.set_window_icon(Icon::from_rgba(plain(&p), 128, 128).ok()); w.icon = Some(style); } }
    }
    pub fn open(&mut self, el: &ActiveEventLoop) {
        if self.win.is_none() { match Win::new(el, &self.door, self.tab) { Ok(w) => self.win = Some(w), Err(e) => { crate::note(&*e); crate::tell(format!("The window could not be opened: {e}")); return; } } self.sync(); self.draw(el); }
        let w = self.win.as_mut().unwrap(); w.go(self.tab); w.window.set_minimized(false); w.window.set_visible(true); w.window.focus_window(); w.ask(0.0);
    }
    pub fn close(&mut self) { if self.win.take().is_some() { Clip::forget(); self.model.save(); os::tidy(); } }
    fn draw(&mut self, el: &ActiveEventLoop) {
        let Some(w) = &mut self.win else { return }; if w.covered || w.window.is_minimized() == Some(true) { w.next = None; return; }
        let mut go = || w.draw(&mut self.model, &self.cat.link, &self.door, &mut self.tab); #[cfg(target_os = "macos")] let r = objc2::rc::autoreleasepool(|_| go()); #[cfg(not(target_os = "macos"))] let r = go();
        match r { Ok(true) => self.close(), Ok(false) => {} Err(e) => { crate::note(&*e); self.close(); crate::tell(format!("The window had to close: {e}")); } } _ = el; self.sync();
    }
    fn hear(&mut self, el: &ActiveEventLoop, s: Say) {
        match s {
            Say::Look => {} Say::Open(t) => { if let Some(t) = t { self.tab = t; } self.open(el); }
            Say::Flip => { self.model.set.enabled = !self.model.set.enabled; self.model.touch(); } Say::Quit => el.exit(),
            Say::Style(id) => { self.model.select(&id); self.menu = Menu::default(); }       // a menu may tick or untick by itself, so it is made anew
            Say::Yarn => self.cat.link.wish(Wish::ToggleYarn),
            Say::Sounds => { self.model.set.sounds = !self.model.set.sounds; self.model.touch(); self.model.sound(Act::Meow); }
            Say::Pick => { let d = self.door.clone(); os::pick(move |p| _ = d.send_event(Say::Picture(p))); } Say::Picture(p) => if let Err(e) = self.model.use_picture(&p) { crate::tell(e); },
            Say::Ask(f) => f(self),
            Say::Access(e) => if let Some(w) = &mut self.win { use accesskit_winit::WindowEvent::*; match e.window_event { InitialTreeRequested => w.ctx.enable_accesskit(), ActionRequested(q) => w.state.on_accesskit_action_request(q), AccessibilityDeactivated => w.ctx.disable_accesskit() } }
        }
        self.sync(); if let Some(w) = &mut self.win { w.ask(0.0); }
    }
}
impl ApplicationHandler<Say> for App {
    fn resumed(&mut self, _: &ActiveEventLoop) {}
    fn new_events(&mut self, el: &ActiveEventLoop, cause: StartCause) {
        if cause != StartCause::Init { return; }
        // The tray first, because a system without one still has the window.
        self.tray = Tray::new(self.door.clone()).map_err(|e| crate::note(&*e)).ok(); #[cfg(target_os = "macos")] { let d = self.door.clone(); self.hidden |= os::started(move || _ = d.send_event(Say::Open(None))); } self.sync(); if !self.hidden { self.open(el); }
        if let Some(dir) = self.test.take() { let d = self.door.clone(); _ = std::thread::Builder::new().name("test".into()).spawn(move || crate::uitest::window(d, &dir)); }
    }
    fn user_event(&mut self, el: &ActiveEventLoop, s: Say) { self.hear(el, s); }
    fn window_event(&mut self, el: &ActiveEventLoop, id: WindowId, e: WindowEvent) {
        let Some(w) = self.win.as_mut().filter(|w| w.window.id() == id) else { return };
        match e { WindowEvent::CloseRequested => { self.close(); return; } WindowEvent::RedrawRequested => { self.draw(el); return; } WindowEvent::Resized(_) => w.moving = false, WindowEvent::Occluded(c) => { w.covered = c; w.ask(0.0); } _ => {} }
        if w.state.on_window_event(&w.window, &e).repaint { w.ask(0.0); }
    }
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        let now = Instant::now(); if self.model.save_at().is_some_and(|t| t <= now) { self.model.save(); } if self.win.as_ref().is_some_and(|w| w.next.is_some_and(|t| t <= now)) { self.draw(el); }
        let next = [self.model.save_at(), self.win.as_ref().and_then(|w| w.next)].into_iter().flatten().min(); el.set_control_flow(next.map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
    }
    fn exiting(&mut self, _: &ActiveEventLoop) { self.win = None; self.cat.stop(); self.model.save(); self.tray = None; }
}
/// Colours that are not multiplied by their alpha, as icons want them.
pub fn plain(p: &tiny_skia::Pixmap) -> Vec<u8> { p.pixels().iter().flat_map(|c| { let c = c.demultiply(); [c.red(), c.green(), c.blue(), c.alpha()] }).collect() }

impl Win {
    fn new(el: &ActiveEventLoop, door: &Door, tab: usize) -> Result<Win, Fail> {
        let screen = el.primary_monitor().or_else(|| el.available_monitors().next()); let mut a = Window::default_attributes().with_title("Cat Cursor").with_min_inner_size(LogicalSize::new(600.0, 600.0)).with_visible(false); let mut side = SIDE as f64;
        if let Some(m) = &screen {
            let (k, z, p) = (m.scale_factor(), m.size(), m.position()); side = (z.width as f64 / k).min(z.height as f64 / k - 100.0).clamp(600.0, side); let px = side * k;
            a = a.with_position(PhysicalPosition::new(p.x + ((z.width as f64 - px) / 2.0) as i32, p.y + ((z.height as f64 - px) / 2.0) as i32));
        }
        let (window, gpu) = os::window(el, a.with_inner_size(LogicalSize::new(side, side)))?; let surface = gpu.surface(&window)?; let ctx = Context::default(); ui::dress(&ctx); let letters = Letters::new(&ctx);
        let mut state = egui_winit::State::new(ctx.clone(), ViewportId::ROOT, el, Some(window.scale_factor() as f32), None, Some(4096)); state.init_accesskit(el, &window, door.clone()); let now = Instant::now();
        Ok(Win { surface, gpu, state, ctx, letters, art: Art::default(), page: Win::page(tab), tab, desk: Desk::default(), icon: None, zoom: 0.0, last: now, next: Some(now), gap: Duration::from_millis(16), moving: false, covered: false, window })
    }
    fn page(tab: usize) -> Page { match tab { 1 => Page::Sprites(None), 2 => Page::Mech(Mech::new()), 3 => Page::Studio(Box::new(Studio::new())), _ => Page::Play(Play::new()) } }
    pub fn go(&mut self, tab: usize) { if tab != self.tab { self.tab = tab; self.page = Win::page(tab); self.moving = false; } }
    /// For the tests: the second side of the last screen.
    pub fn side(&mut self, n: usize) { if let Page::Studio(s) = &mut self.page { s.side = n; } }
    /// Draw again in this many seconds, but never more often than the screen can show it.
    fn ask(&mut self, secs: f64) { let t = (Instant::now() + Duration::from_secs_f64(secs.clamp(0.0, 3600.0))).max(self.last + self.gap); self.next = Some(self.next.map_or(t, |n| n.min(t))); }
    /// The point of the design on the real screen, in the half points of `mac.rs` on a Mac.
    pub fn spot(&self, x: f32, y: f32) -> (i32, i32) { let (z, p) = (self.window.inner_size(), self.window.inner_position().unwrap_or_default()); let k = z.width.min(z.height) as f32 / SIDE; let m = if cfg!(target_os = "macos") { 2.0 / self.window.scale_factor() as f32 } else { 1.0 }; (((p.x as f32 + z.width as f32 / 2.0 + (x - SIDE / 2.0) * k) * m) as i32, ((p.y as f32 + z.height as f32 / 2.0 + (y - SIDE / 2.0) * k) * m) as i32) }

    /// True when the window wants to close.
    fn draw(&mut self, model: &mut Model, link: &Link, door: &Door, tab: &mut usize) -> Result<bool, Fail> {
        let z = self.window.inner_size(); let (w, h) = (z.width as i32, z.height as i32); if w < 8 || h < 8 { self.next = None; return Ok(false); }
        let zoom = w.min(h) as f32 / SIDE / self.window.scale_factor() as f32; let fresh = zoom != self.zoom; if fresh { self.zoom = zoom; self.ctx.set_zoom_factor(zoom); }
        let start = Instant::now(); self.art.begin(); self.art.dt = if self.moving { (start - self.last).as_secs_f32().min(0.1) } else { 0.0 }; self.last = start; self.next = None;
        self.letters.learn(&self.ctx, model.all().flat_map(|s| [s.name.as_str(), &s.word, &s.emoji]).chain(self.desk.docs.iter().flat_map(|d| [d.name.as_str(), &d.text])).chain(self.desk.renaming.iter().map(|r| r.1.as_str())));
        let input = self.state.take_egui_input(&self.window); let (art, page, desk) = (&mut self.art, &mut self.page, &mut self.desk); let (mut go, mut close) = (None, false);
        let out = self.ctx.run_ui(input, |ui| {
            close |= ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::W)); let zero = ui.ctx().content_rect().center() - vec2(SIDE / 2.0, SIDE / 2.0); let mut b = Board { ui, art, zero }; let mut here = Here { model, link, desk, door };
            match page { Page::Play(p) => p.show(&mut b, &mut here), Page::Sprites(one) => screens::sprites(&mut b, &here, one), Page::Mech(m) => m.show(&mut b, &mut here), Page::Studio(s) => s.show(&mut b, &mut here) }
            let style = here.model.current().clone(); let px = (30.0 * b.ui.pixels_per_point()).ceil(); let left = if cfg!(target_os = "macos") { 82.0 / zoom - 20.0 } else { 0.0 }; let r = b.rect(35.0 + left, 28.5, 30.0, 30.0); b.picture(r, Place::Logo, &style, px); b.text(58.0 + left, 28.5, 0.0, "Cat cursor", 16.5, 700, BLACK);
            go = b.tabs(867.0, 28.5, 1.0, &["Playground", "Sprite sheet", "Mechanism", "Customize"], &ui::TAB, self.tab); if cfg!(target_os = "linux") && std::env::var_os("XDG_SESSION_TYPE").is_some_and(|s| s == "wayland") { wayland(&b); }
        });
        self.moving = self.art.pace.is_finite(); self.state.handle_platform_output(&self.window, out.platform_output); let mut delta = out.textures_delta; let id = |t: TextureId| match t { TextureId::Managed(n) => n * 2, TextureId::User(n) => ui::card(n) };
        // Everything goes to the graphics card in the order egui made it. Our own pictures have odd numbers there.
        for (t, l) in delta.set.drain() { for d in l { let egui::ImageData::Color(i) = &d.image; let p = d.pos.map(|p| (p[0] as i32, p[1] as i32)); self.gpu.texture(id(t), i.width() as i32, i.height() as i32, p, i.as_raw()); } }
        self.art.upload(&mut self.gpu); let k = out.pixels_per_point; let [r, g, b, _] = PAGE.to_array().map(|c| c as f32 / 255.0); self.gpu.begin(&mut self.surface, w, h, [r, g, b, 1.0])?;
        let area = |r: Rect| -> Area { let (l, t) = ((r.min.x * k).round() as i32, (r.min.y * k).round() as i32); crate::shader::overlap([l, t, (r.max.x * k).round() as i32 - l, (r.max.y * k).round() as i32 - t], [0, 0, w, h]) };
        for p in self.ctx.tessellate(out.shapes, k) {
            let c = area(p.clip_rect); if c[2] <= 0 || c[3] <= 0 { continue; }
            match p.primitive {
                Primitive::Mesh(m) => { let v: Vec<Vertex> = m.vertices.iter().map(|v| Vertex { at: [v.pos.x * k, v.pos.y * k], uv: [v.uv.x, v.uv.y], color: v.color.to_array() }).collect(); self.gpu.mesh(&v, &m.indices, id(m.texture_id), c); }
                Primitive::Callback(b) => if let Some(l) = b.callback.downcast_ref::<Live>() { self.gpu.cat(&l.0, Some(c)); }, #[allow(unreachable_patterns)] _ => {}
            }
        }
        self.gpu.end(&self.surface)?; for t in delta.free.drain() { self.gpu.drop_texture(id(t)); } self.art.work(&mut self.gpu);
        // Without a graphics card the processor draws; it must not spend all its time on that.
        if self.gpu.soft { self.gpu.wait(); self.gap = (start.elapsed() * 3).clamp(Duration::from_millis(16), Duration::from_millis(250)); }
        let pace = self.art.pace.min(out.viewport_output.get(&ViewportId::ROOT).map_or(f64::INFINITY, |v| v.repaint_delay.as_secs_f64())); if fresh { self.ask(0.0); } else if pace < 3600.0 { let t = start + Duration::from_secs_f64(pace); self.next = Some(t.max(start + self.gap)); }
        if let Some(t) = go { *tab = t; self.go(t); self.ask(0.0); } Ok(close)
    }
}
fn wayland(b: &Board) {
    let g = ui::wrapped(b.paint(), "This is a Wayland session, where programs may not see the pointer outside their own windows, so the cat will often stand still. For the full cat, sign out and choose “Ubuntu on Xorg” with the gear on the sign-in screen, if your version has it.", ui::font(12.0, 500), BLACK, 800.0, 4, egui::Align::LEFT);
    let r = b.rect(440.0, 82.0, 828.0, g.size().y + 18.0); b.paint().rect_filled(r, 10, GOLD); b.paint().galley(r.min + vec2(14.0, 9.0), g, CARD); _ = pos2(0.0, 0.0);
}
