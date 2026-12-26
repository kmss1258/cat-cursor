//! The cat on the screen. Runs on its own thread, so a busy window never makes it stutter; on a Mac, where only the main thread may own windows, the screen itself calls `tick`.
use std::f64::consts::TAU;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use tiny_skia::{FillRule, Mask, PathBuilder, Pixmap, Transform};

use crate::draw::{Canvas, circle, color, grey, oval, paint};
use crate::effects::Say;
use crate::follower::{Follower, Mouse};
use crate::gpu::{Fail, Gpu, Surface};
use crate::maths::*;
use crate::model::Now;
use crate::os::{Desktop, Layer};
use crate::pose::{Act, Act::*};
use crate::powers::{Deed, Painter, Powers, bounds};
use crate::rig::{CANVAS_H, CANVAS_W, ORIGIN_X, ORIGIN_Y};
use crate::shader::{Area, quad, shot};
use crate::style::{Animal, Rgb};
use crate::{sounds, still};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Arrow { Own, Dot, None }
/// What a system tells the cat. Real pixels, y pointing down.
#[derive(Clone, Copy, Default)]
pub struct Senses {
    pub x: i32, pub y: i32,
    pub left: bool, pub right: bool, pub other: bool,                       // currently held
    pub left_clicks: u32, pub right_clicks: u32, pub other_clicks: u32,     // new presses, counted until the next frame
    pub scroll: f64,                                                        // one notch is 6
    pub typed: bool,                                                        // there was input that was not the mouse. No key is ever read.
    pub busy: bool, pub menu: bool, pub away: bool,                         // a waiting pointer, an open menu, a full-screen game
    pub grabbed: bool, pub put_away: bool,                                  // what was done to the yarn
    pub stale: bool,                                                        // a window has to be painted again
}
impl Senses { fn forget(&mut self) { *self = Senses { left_clicks: 0, right_clicks: 0, other_clicks: 0, scroll: 0.0, typed: false, grabbed: false, put_away: false, stale: false, ..*self }; } }

#[derive(Clone, Copy, PartialEq)]
pub enum Wish { ToggleYarn, TossYarn, TakeYarn, Demo(Act) }
/// What the window and the tests can see of the live cat.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Status { pub doing: Act, pub yarn: bool, pub loud: Option<f32>, pub hidden: bool, pub behind: bool, pub scale: f64, pub feet: P2, pub ball: P2 }
pub const NOBODY: Status = Status { doing: Idle, yarn: false, loud: None, hidden: false, behind: false, scale: 1.0, feet: p2(0.0, 0.0), ball: p2(0.0, 0.0) };
/// Tests only: replaces the real mouse, and sees every finished frame.
pub struct Test { pub script: Option<Box<dyn FnMut(f64) -> Option<Mouse> + Send>>, pub watch: Box<dyn FnMut(f64, &dyn Fn() -> Pixmap, &Follower) + Send> }
/// Between the cat and everybody else.
pub struct Link { pub now: Arc<Mutex<Now>>, pub wishes: Mutex<Vec<Wish>>, pub seen: Mutex<Status>, pub test: Mutex<Option<Test>>, pub changed: Box<dyn Fn() + Send + Sync> }
impl Link {
    pub fn wish(&self, w: Wish) { self.wishes.lock().unwrap().push(w); }
    pub fn seen(&self) -> Status { *self.seen.lock().unwrap() }
}
/// How long to wait before the next frame.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Nap { Frame, Ms(u64), Over }
/// How long the "Load" demo waits.
pub const LOAD_TIME: f64 = 3.6;

/// A see-through window that always stays on top, and the way to draw in it.
struct Sheet { surface: Surface, layer: Layer }
impl Sheet {
    fn new(desk: &mut Desktop, gpu: &Gpu, clickable: bool) -> Result<Sheet, Fail> { let layer = desk.layer(clickable)?; Ok(Sheet { surface: gpu.surface(&layer)?, layer }) }
    /// A picture made by hand, as the window's whole content.
    fn picture(&mut self, desk: &Desktop, gpu: &mut Gpu, id: u64, p: &Pixmap, at: (i32, i32), size: (i32, i32), alpha: f32) -> Result<(), Fail> {
        self.layer.place(at.0, at.1, size.0, size.1); gpu.begin(&mut self.surface, size.0, size.1, [0.0; 4])?; picture(gpu, id, p, alpha, [0, 0, size.0, size.1]); self.finish(desk, gpu)
    }
    fn finish(&mut self, desk: &Desktop, gpu: &mut Gpu) -> Result<(), Fail> { if !desk.blends() { self.layer.cut(&gpu.read()); } gpu.end(&self.surface) }
}
fn picture(gpu: &mut Gpu, id: u64, p: &Pixmap, alpha: f32, clip: Area) {
    let (w, h) = (p.width() as i32, p.height() as i32); gpu.texture(id, w, h, None, p.data()); let (v, i) = quad(0.0, 0.0, w as f32, h as f32, alpha); gpu.mesh(&v, &i, id, clip);
}

pub struct Overlay {
    link: Arc<Link>, test: Option<Test>, follower: Follower, powers: Powers, brush: Painter, yarn: Yarn, paper: Option<Pixmap>,
    clock: Instant, before: f64, slow: f64, raise: f64, fade: f64, scripted: f64, loud_at: f64, busy_until: f64, extra_scroll: f64, scale: f64,
    typing: bool, lit: bool, blank: bool, room: (i32, i32), pointer: Option<Arrow>, volume: Option<f32>, said: Option<f32>, later: Vec<(f64, Act)>, told: Status,
    win: Sheet, trail: Sheet, gpu: Gpu, desk: Desktop,      // in the order they have to go
}
impl Overlay {
    pub fn open(link: Arc<Link>) -> Result<Overlay, Fail> {
        let (mut desk, gpu) = Desktop::open()?; desk.listen(true); let scale = desk.scale(); let test = link.test.lock().unwrap().take(); link.wishes.lock().unwrap().clear();
        let (trail, win) = (Sheet::new(&mut desk, &gpu, false)?, Sheet::new(&mut desk, &gpu, false)?); let mut follower = Follower::new(1.0); follower.jump(p2(desk.now.x as f64 / scale + 60.0, -desk.now.y as f64 / scale + 30.0)); desk.now.forget();
        Ok(Overlay { link, test, follower, powers: Powers::default(), brush: Painter::default(), yarn: Yarn::default(), paper: None, clock: Instant::now(), before: 0.0, slow: 1.0, raise: 0.0, fade: 1.0, scripted: 0.0, loud_at: 0.0, busy_until: 0.0, extra_scroll: 0.0, scale,
            typing: false, lit: false, blank: false, room: (0, 0), pointer: None, volume: desk.volume(), said: None, later: vec![], told: NOBODY, win, trail, gpu, desk })
    }
    fn grant(&mut self, w: Wish, now: f64) -> Result<(), Fail> {
        match w {
            Wish::ToggleYarn if self.yarn.present() => self.yarn.gone = true,
            Wish::ToggleYarn | Wish::TossYarn => { self.yarn.appear(&mut self.desk, &mut self.gpu, self.scale)?; self.yarn.toss(); self.stack(); }
            Wish::TakeYarn => { self.yarn.appear(&mut self.desk, &mut self.gpu, self.scale)?; self.yarn.grab(); self.stack(); }        // picked up from the playground: already in the hand
            Wish::Demo(a) => self.later.push((now + 0.6, a)),        // waits for the tap of the click that asked for it
        }
        Ok(())
    }
    /// Shows a reaction without doing the real thing.
    fn demo(&mut self, a: Act, now: f64) {
        match a { Loading => self.busy_until = now + LOAD_TIME, Sleep => self.follower.rest(), Meow => self.said = Some(self.volume.unwrap_or(0.6)), Roll => self.extra_scroll = 1.0, _ => self.follower.demo = Some(a) }
    }
    /// The trail lies behind the hero; the yarn in front of the cat or behind it.
    fn stack(&mut self) {
        let mut l: Vec<&Layer> = Vec::with_capacity(3); let yarn = self.yarn.win.as_ref().map(|w| &w.layer);
        if !self.yarn.behind { l.extend(yarn); } l.push(&self.win.layer); if self.yarn.behind { l.extend(yarn); } if self.lit { l.push(&self.trail.layer); }
        self.desk.stack(&l);
    }

    pub fn tick(&mut self) -> Result<Nap, Fail> {
        let now = self.clock.elapsed().as_secs_f64(); let dt = (now - self.before).clamp(0.001, 0.05); self.before = now; self.slow += dt; self.raise += dt;
        let Now { set, style } = self.link.now.lock().unwrap().clone(); let wishes = std::mem::take(&mut *self.link.wishes.lock().unwrap());
        for w in wishes { self.grant(w, now)?; }
        while let Some(i) = self.later.iter().position(|l| l.0 <= now) { let a = self.later.remove(i).1; self.demo(a, now); }
        let slow = self.slow > 0.2; self.desk.listen(slow);
        if slow {
            self.slow = 0.0; let (old, new) = (self.scale, self.desk.scale());
            if old != new { let p = self.follower.pos; self.follower.jump(p2(p.x * old / new, p.y * old / new)); self.scale = new; }      // moved to a screen with another zoom level
            let v = self.desk.volume(); if let (Some(a), Some(b)) = (v, self.volume) { if (a - b).abs() > 0.004 { self.said = v; } } self.volume = v;
        }
        let s = self.scale; let d = self.desk.now; let live = !self.test.as_ref().is_some_and(|t| t.script.is_some());
        let m = if let Some(f) = self.test.as_mut().and_then(|t| t.script.as_mut()) { self.scripted += dt; match f(self.scripted) { Some(m) => m, None => return Ok(Nap::Over) } } else {
            let mut m = Mouse { p: p2(d.x as f64 / s, -d.y as f64 / s), left: d.left, right: d.right, other: d.other, left_clicks: d.left_clicks, right_clicks: d.right_clicks, other_clicks: d.other_clicks, scroll: d.scroll, volume: self.said.take(), busy: d.busy || now < self.busy_until, small: d.menu };
            if self.extra_scroll > 0.0 { self.extra_scroll -= dt; m.scroll += 300.0 * dt; }
            if d.typed && set.hide_typing && self.follower.idle > 0.3 { self.typing = true; }
            m
        };
        self.desk.now.forget(); if d.grabbed { self.yarn.grab(); } if d.put_away { self.yarn.gone = true; }

        let k = set.size / 100.0; let f = &mut self.follower; f.size = k; f.allow_sleep = set.naps; f.anim.biped = style.is_chibi(); let was = f.pos; f.step(dt, &m); let (act, cue, pos, shrink, heading) = (f.anim.act, f.cue, f.pos, f.shrink, f.anim.heading);
        if let Some(a) = cue { if live && set.sounds { sounds::play(a, style.animal, set.volume); } }
        if f.idle < 0.05 { self.typing = false; }
        let mut loud = self.told.loud; if m.volume.is_some() { loud = m.volume; self.loud_at = now; } else if now - self.loud_at > 1.4 { loud = None; }
        let (idle, away) = (f.idle, d.away && live);

        // Asked again now and then, because the system reloads its pointers when the theme changes.
        let want = if !live || !set.hide_pointer || away { Arrow::Own } else if set.show_dot && !self.typing { Arrow::Dot } else { Arrow::None };
        let again = self.raise > 2.0; if self.pointer != Some(want) || again { self.pointer = Some(want); self.desk.point(want); } if again { self.raise = 0.0; self.stack(); }

        self.fade += (if self.typing || away { 0.0 } else { 1.0 } - self.fade) * (1.0 - (-10.0 * dt).exp()); let alpha = self.fade * set.opacity;
        // The window keeps its size while the cat shrinks, so nothing has to be set up again.
        let (whole, z) = (s * k, s * k * shrink); let (fx, fy) = (pos.x * s, -pos.y * s); let size = ((CANVAS_W as f64 * whole).ceil() as i32 + 1, (CANVAS_H as f64 * whole).ceil() as i32 + 1);
        let (l, bottom) = ((fx - ORIGIN_X as f64 * whole).floor() as i32, (fy + ORIGIN_Y as f64 * whole).ceil() as i32); let at = (l, bottom - size.1);
        if self.fade > 0.01 || !live {
            self.blank = false; let (ox, oy) = (((l as f64 - fx) / z) as f32 + ORIGIN_X, ((fy - bottom as f64) / z) as f32 + ORIGIN_Y); let anim = &self.follower.anim; let area = [0, 0, size.0, size.1];
            let mut fr = still::frame(&anim.cel, &style, anim.heading + anim.spin(), 1.0, false); let extra = still::has_extras(&anim.cel, &style, false); let prims = std::mem::take(&mut fr.prims);
            self.win.layer.place(at.0, at.1, size.0, size.1); self.gpu.begin(&mut self.win.surface, size.0, size.1, [0.0; 4])?;
            if style.animal != Animal::Picture { if let Some(q) = shot(crate::rig::Frame { prims, u: fr.u, ..Default::default() }, area, z as f32, ox, oy, alpha as f32) { self.gpu.cat(&q, None); } }
            if extra {
                let p = self.paper.take().filter(|p| (p.width() as i32, p.height() as i32) == size); let mut p = p.unwrap_or_else(|| Pixmap::new(size.0 as u32, size.1 as u32).unwrap()); p.fill(tiny_skia::Color::TRANSPARENT);
                still::extras(&mut Canvas::new(&mut p, z as f32, ox, oy), &anim.cel, &fr, &style, Say { heading: anim.heading, loudness: anim.loudness }, false); picture(&mut self.gpu, 1, &p, alpha as f32, area); self.paper = Some(p);
            } else if self.paper.take().is_some() { self.gpu.drop_texture(1); }
            if let Some(t) = &mut self.test { let gpu = &self.gpu; (t.watch)(self.scripted, &|| gpu.read(), &self.follower); }
            self.win.finish(&self.desk, &mut self.gpu)?;
        } else if !self.blank { self.blank = true; self.gpu.begin(&mut self.win.surface, self.room.0, self.room.1, [0.0; 4])?; self.win.finish(&self.desk, &mut self.gpu)?; }
        if self.room == (0, 0) { self.win.layer.show(true); self.stack(); } self.room = size;

        // The trail, in a window just large enough for it. It only grows while there is something to see.
        let (q, g) = (k * shrink, heading as f64);
        self.powers.step(dt, &style, Deed { feet: pos, k: q, act, cue, paw: p2(pos.x + g.cos() * 33.0 * q, pos.y + g.sin() * 33.0 * 0.42 * q), drift: p2(0.0, 0.0), quiet: alpha < 0.25 });
        let sparks = if self.powers.is_empty() { vec![] } else { self.powers.sparks(&style, q) }; let show = !sparks.is_empty();
        if show {
            let b = bounds(&sparks); let (tx, ty) = ((b[0] * s).floor() as i32, (-b[3] * s).floor() as i32); let fit = |v: f64| (v * s) as i32 / 128 * 128 + 256; let (w, h) = (fit(b[2] - b[0]).min(4096), fit(b[3] - b[1]).min(4096));
            let mut p = Pixmap::new(w as u32, h as u32).unwrap(); self.brush.draw(&mut p, &sparks, tx as f64 / s, -ty as f64 / s, s as f32);
            let (sw, sh) = if self.lit { self.trail.layer.size() } else { (0, 0) }; self.trail.picture(&self.desk, &mut self.gpu, 2, &p, (tx, ty), (w.max(sw), h.max(sh)), alpha as f32)?;
        }
        if show != self.lit { self.lit = show; self.trail.layer.show(show); if show { self.stack(); } else { self.gpu.drop_texture(2); } }

        self.yarn.step(dt, &d, s, &mut self.desk, &mut self.gpu)?; if self.yarn.sort((-self.yarn.y / s - pos.y) / q) { self.stack(); }
        let seen = Status { doing: act, yarn: self.yarn.present(), loud, hidden: self.typing, behind: self.yarn.behind, scale: s, feet: pos, ball: p2(self.yarn.x, self.yarn.y) }; *self.link.seen.lock().unwrap() = seen;
        let t = std::mem::replace(&mut self.told, seen); if (t.doing, t.yarn, t.loud) != (seen.doing, seen.yarn, seen.loud) { (self.link.changed)(); }

        // Napping costs next to nothing: drop the frame rate when little is happening.
        let (quiet, soft) = (idle > 1.5 && (pos.x - was.x).hypot(pos.y - was.y) < 0.05 && !self.yarn.moving() && !self.lit, self.gpu.soft);
        Ok(if !live { Nap::Ms(8) } else if act == Sleep && idle > 45.0 || self.fade < 0.01 { Nap::Ms(55) } else if quiet { Nap::Ms(if soft { 60 } else { 30 }) } else if soft { Nap::Ms(20) } else { Nap::Frame })
    }
    #[cfg(not(target_os = "macos"))]
    pub fn wait(&mut self, n: Nap) { match n { Nap::Frame => self.desk.next_frame(), Nap::Ms(n) => std::thread::sleep(std::time::Duration::from_millis(n)), Nap::Over => {} } }
}
impl Drop for Overlay {
    fn drop(&mut self) { self.yarn.win = None; self.desk.point(Arrow::Own); *self.link.seen.lock().unwrap() = Status { scale: self.scale, ..NOBODY }; (self.link.changed)(); }
}

/// A ball of yarn that lives on the screen. Drag it, throw it, or let the cat bump into it. Real pixels, y down.
#[derive(Default)]
struct Yarn { win: Option<Sheet>, x: f64, y: f64, vx: f64, vy: f64, spin: f64, lx: f64, ly: f64, s: f64, grabbed: bool, gone: bool, behind: bool }
const R: f64 = 17.0;
impl Yarn {
    fn present(&self) -> bool { self.win.is_some() }
    fn moving(&self) -> bool { self.present() && (self.grabbed || self.vx.hypot(self.vy) > 3.0) }
    fn appear(&mut self, desk: &mut Desktop, gpu: &mut Gpu, s: f64) -> Result<(), Fail> {
        let fresh = self.win.is_none(); let win = match self.win.take() { Some(w) => w, None => Sheet::new(desk, gpu, true)? }; let (x, y) = (desk.now.x as f64, desk.now.y as f64);
        *self = Yarn { win: Some(win), x, y, lx: x, ly: y, s, spin: self.spin, ..Default::default() }; self.paint(desk, gpu)?; if fresh { self.win.as_ref().unwrap().layer.show(true); self.paint(desk, gpu)?; } Ok(())
    }
    /// Farther up the screen than the cat's feet is farther away, so the cat hides it. True when that changed; the two limits keep it from flickering.
    fn sort(&mut self, up: f64) -> bool { let was = self.behind; self.behind = self.present() && up > if was { 2.0 } else { 5.0 }; was != self.behind }
    fn grab(&mut self) { self.grabbed = true; (self.vx, self.vy) = (0.0, 0.0); }
    fn toss(&mut self) { self.vx = random(380.0, 620.0) * if below(2) == 0 { 1.0 } else { -1.0 } * self.s; self.vy = random(-300.0, 300.0) * self.s; }

    fn step(&mut self, dt: f64, d: &Senses, s: f64, desk: &mut Desktop, gpu: &mut Gpu) -> Result<(), Fail> {
        if self.gone { self.win = None; gpu.drop_texture(3); (self.gone, self.grabbed) = (false, false); } if !self.present() { return Ok(()); }
        let (mx, my) = (d.x as f64, d.y as f64); let (px, py, r) = ((mx - self.lx) / dt, (my - self.ly) / dt, R * s); (self.lx, self.ly) = (mx, my); let (was, at) = (self.moving() || self.s != s, (self.x, self.y)); self.s = s;
        if self.grabbed {
            if d.left { self.vx += (px - self.vx) * 0.35; self.vy += (py - self.vy) * 0.35; self.spin += (mx - self.x) / r; (self.x, self.y) = (mx, my); }
            else { self.grabbed = false; let k = (1600.0 * s / self.vx.hypot(self.vy).max(1e-9)).min(1.0); self.vx *= k; self.vy *= k; }
        } else {
            let (ox, oy) = (self.x - mx, self.y - my); let (far, sp) = (ox.hypot(oy), px.hypot(py));
            if !d.left && far < r + 4.0 && sp > 420.0 * s { let (n, push) = (far.max(1.0), (700.0 * s).min(sp * 0.45)); self.vx = ox / n * push * 0.4 + px / sp * push; self.vy = oy / n * push * 0.4 + py / sp * push; }
            self.x += self.vx * dt; self.y += self.vy * dt; self.spin += self.vx * dt / r; let f = (-1.5 * dt).exp(); self.vx *= f; self.vy *= f;
            if self.vx.hypot(self.vy) < 3.0 { (self.vx, self.vy) = (0.0, 0.0); }
            if was || self.moving() {
                let [l, t, right, b] = desk.room(self.x as i32, self.y as i32).map(|v| v as f64);
                if self.x < l + r { self.x = l + r; self.vx = self.vx.abs() * 0.7; } if self.x > right - r { self.x = right - r; self.vx = -self.vx.abs() * 0.7; }
                if self.y < t + r { self.y = t + r; self.vy = self.vy.abs() * 0.7; } if self.y > b - r { self.y = b - r; self.vy = -self.vy.abs() * 0.7; }
            }
        }
        if was || d.stale || self.moving() || at != (self.x, self.y) { self.paint(desk, gpu)?; } Ok(())
    }
    fn paint(&mut self, desk: &Desktop, gpu: &mut Gpu) -> Result<(), Fail> {
        let n = (64.0 * self.s) as i32; let mut p = Pixmap::new(n as u32, n as u32).unwrap(); ball(&mut Canvas::new(&mut p, self.s as f32, 0.0, 0.0), self.spin);
        self.win.as_mut().unwrap().picture(desk, gpu, 3, &p, ((self.x - n as f64 / 2.0) as i32, (self.y - n as f64 / 2.0) as i32), (n, n), 1.0)
    }
}
/// The yarn in a square of 64.
pub fn ball(g: &mut Canvas, spin: f64) {
    const R: f32 = 16.0; const GOLD: Rgb = Rgb(0xE5B437); let mut tail = PathBuilder::new(); tail.move_to(38.0, 18.0); tail.cubic_to(48.0, 8.0, 52.0, 22.0, 61.0, 15.0); let tail = tail.finish();
    g.fill(&oval(20.0, 11.0, 34.0, 11.0), grey(0.0, 0.14)); g.line(&tail, grey(1.0, 1.0), 4.6); g.fill(&circle(32.0, 32.0, R + 1.8), grey(1.0, 1.0)); g.line(&tail, color(GOLD, 1.0), 2.0);
    let mut g = g.moved(32.0, 32.0, 0.0, 1.0, 1.0); let ball = circle(0.0, 0.0, R); g.fill(&ball, color(GOLD, 1.0));
    let mut mask = Mask::new(g.to.width(), g.to.height()).unwrap(); mask.fill_path(&ball.unwrap(), FillRule::Winding, true, g.at);
    for (turn, n) in [(0.5, 5), (-1.0, 4), (2.2, 4)] { for i in 0..n {
        let q = 3.0 + i as f32 * 3.2; let mut p = PathBuilder::new(); p.move_to(-R, q - 5.0); p.quad_to(0.0, q + 7.0, R * 0.7, q - 3.0);
        let at = g.at.pre_concat(Transform::from_rotate(((turn - spin) % TAU).to_degrees() as f32)); g.to.stroke_path(&p.finish().unwrap(), &paint(color(Rgb(0xB98A1E), 1.0)), &tiny_skia::Stroke { width: 1.1, line_cap: tiny_skia::LineCap::Round, ..Default::default() }, at, Some(&mask));
    } }
}
/// Marks the exact spot where you click. `n` pixels square.
#[cfg(not(target_os = "macos"))]
pub fn dot(n: u32, scale: f32) -> Pixmap {
    let mut p = Pixmap::new(n, n).unwrap(); let m = n as f32 / 2.0; let mut g = Canvas { to: &mut p, at: Transform::identity() }; g.fill(&circle(m, m, 4.5 * scale), grey(1.0, 1.0)); g.fill(&circle(m, m, 3.0 * scale), color(Rgb(0x404040), 1.0)); p
}

/// Turns the cat on and off.
#[cfg(not(target_os = "macos"))]
pub struct Cat { pub link: Arc<Link>, run: Arc<std::sync::atomic::AtomicBool>, last: Option<std::thread::JoinHandle<()>> }
#[cfg(not(target_os = "macos"))]
impl Cat {
    pub fn new(link: Link) -> Cat { Cat { link: Arc::new(link), run: Default::default(), last: None } }
    pub fn start(&mut self) {
        use std::sync::atomic::Ordering::Relaxed;
        if self.run.load(Relaxed) { return; }
        let run = Arc::new(std::sync::atomic::AtomicBool::new(true)); self.run = run.clone(); let (link, old) = (self.link.clone(), self.last.take());
        self.last = std::thread::Builder::new().name("cat".into()).spawn(move || {
            if let Some(o) = old { _ = o.join(); }      // one that is slow to end is waited for, never joined by a second
            let mut failed = None::<Instant>;
            while run.load(Relaxed) {
                let go = || -> Result<(), Fail> { let mut o = Overlay::open(link.clone())?; while run.load(Relaxed) { let n = o.tick()?; if n == Nap::Over { run.store(false, Relaxed); } o.wait(n); } Ok(()) };
                let Err(e) = go() else { return }; crate::note(&*e);
                // The driver was updated or the screen went away: try again, but not for ever.
                if failed.is_some_and(|t| t.elapsed().as_secs() < 20) { crate::tell(format!("The cat had to stop: {e}")); return; } failed = Some(Instant::now()); std::thread::sleep(std::time::Duration::from_secs(1));
            }
        }).ok();
    }
    /// For the tests.
    pub fn pause(&mut self, secs: f64) { std::thread::sleep(std::time::Duration::from_secs_f64(secs)); }
    pub fn stop(&mut self) {
        self.run.store(false, std::sync::atomic::Ordering::Relaxed);
        for _ in 0..300 { if self.last.as_ref().is_none_or(|t| t.is_finished()) { return; } std::thread::sleep(std::time::Duration::from_millis(10)); }
    }
}
#[cfg(target_os = "macos")]
pub struct Cat { pub link: Arc<Link>, beat: Option<crate::os::Beat> }
#[cfg(target_os = "macos")]
impl Cat {
    pub fn new(link: Link) -> Cat { Cat { link: Arc::new(link), beat: None } }
    pub fn start(&mut self) {
        if self.beat.is_some() { return; } let sad = |e: Fail| { crate::note(&*e); crate::tell(format!("The cat had to stop: {e}")); };
        match Overlay::open(self.link.clone()) { Ok(mut o) => { let b = crate::os::Beat::new(&o.win.layer); b.call(move || o.tick().unwrap_or_else(|e| { sad(e); Nap::Over })); self.beat = Some(b); } Err(e) => sad(e) }
    }
    /// For the tests.
    pub fn pause(&mut self, secs: f64) { crate::os::pump(secs); }
    pub fn stop(&mut self) { self.beat = None; }
}
