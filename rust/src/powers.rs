use std::collections::HashMap;

use tiny_skia::{FilterQuality, Pixmap, PixmapPaint, Transform};

use crate::maths::*;
use crate::pose::{Act, Act::*};
use crate::style::{Animal, Power, Rgb, Style};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Glow { Bolt, Flame, Flake, Star, Ring, Smoke, Rock, Core }
/// One glowing or solid thing: a line between two points with a radius at each end.
#[derive(Clone, Copy)]
pub struct Spark { pub a: P2, pub b: P2, pub ra: f64, pub rb: f64, pub turn: f64, pub color: V4, pub kind: Glow }

#[derive(Clone, Copy)]
struct Bit { p: P2, v: P2, age: f64, life: f64, r: f64, grow: f64, turn: f64, spin: f64, fall: f64, floor: f64, kind: Glow, color: V4 }
const BIT: Bit = Bit { p: p2(0.0, 0.0), v: p2(0.0, 0.0), age: 0.0, life: 1.0, r: 1.0, grow: 0.0, turn: 0.0, spin: 0.0, fall: 0.0, floor: f64::NEG_INFINITY, kind: Glow::Smoke, color: [0.0; 4] };
struct Arc { pts: Vec<P2>, age: f64, life: f64, w: f64, color: V4 }

/// What a hero leaves behind: lightning, flames, snow, stones, smoke or stars. Works in points, y up.
pub struct Powers { bits: Vec<Bit>, arcs: Vec<Arc>, trail: Vec<(P2, f64, bool)>, clock: f64, owed: f64, next_idle: f64, strand_at: f64, strands: [[f64; 64]; 4], kind: Power }
impl Default for Powers { fn default() -> Self { Powers { bits: vec![], arcs: vec![], trail: vec![], clock: 0.0, owed: 0.0, next_idle: 1.5, strand_at: -1.0, strands: [[0.0; 64]; 4], kind: Power::None } } }

/// What the hero is doing in this step.
pub struct Deed { pub feet: P2, pub k: f64, pub act: Act, pub cue: Option<Act>, pub paw: P2, pub drift: P2, pub quiet: bool }

fn c(rgb: Rgb, a: f32) -> V4 { let mut v = rgb.vec(); v[3] = a; v }
fn r(a: f64, b: f64) -> f64 { random(a, b) }
/// Evenly round a circle, a little untidy: (cos, sin, number).
fn around(count: f64, mut f: impl FnMut(f64, f64, usize)) { let n = count as usize; let off = r(0.0, 6.0); for i in 0..n { let g = off + i as f64 / n as f64 * std::f64::consts::TAU + r(-0.2, 0.2); f(g.cos(), g.sin(), i); } }

impl Powers {
    pub fn is_empty(&self) -> bool { self.bits.is_empty() && self.arcs.is_empty() && !self.trail.iter().any(|t| t.2) }
    pub fn clear(&mut self) { self.bits.clear(); self.arcs.clear(); self.trail.clear(); }

    /// `feet` is where the hero stands, `k` points per rig unit, `drift` moves everything (the preview runs on the spot).
    pub fn step(&mut self, dt: f64, s: &Style, d: Deed) {
        let Deed { feet, k, act, cue, paw, drift, quiet } = d;
        let power = if s.animal == Animal::Picture { Power::None } else { s.hero };
        if power != self.kind { self.clear(); self.kind = power; }
        self.clock += dt; let (main, second) = (c(s.accent, 1.0), c(s.accessory_color, 1.0));
        let slow = (-2.2 * dt).exp();
        for b in &mut self.bits {
            b.age += dt; b.v.y -= b.fall * k * dt; b.p.x += (b.v.x + drift.x) * dt; b.p.y += (b.v.y + drift.y) * dt;
            if b.fall > 0.0 && b.p.y < b.floor { b.p.y = b.floor; b.v.y *= -0.35; b.v.x *= 0.6; }
            b.v.x *= slow; if b.fall == 0.0 { b.v.y *= slow; }
            b.r += b.grow * k * dt; b.turn += b.spin * dt;
        }
        self.bits.retain(|b| b.age < b.life && b.r > 0.0);
        let shift = |p: &mut P2| { p.x += drift.x * dt; p.y += drift.y * dt; };
        for a in &mut self.arcs { a.age += dt; a.pts.iter_mut().for_each(shift); }
        self.arcs.retain(|a| a.age < a.life);
        self.trail.iter_mut().for_each(|t| shift(&mut t.0));
        let clock = self.clock; self.trail.retain(|t| clock - t.1 <= 0.34);
        if power == Power::None || quiet { return; }

        let last = self.trail.last().map_or(feet, |t| t.0); let (dx, dy) = (feet.x - last.x, feet.y - last.y); let dist = dx.hypot(dy); let speed = dist / dt.max(0.001) / k;
        let fast = act == Run || matches!(act, Drag | Walk) && speed > 170.0;
        self.trail.push((feet, clock, fast)); let body = p2(feet.x, feet.y + 30.0 * k);

        if fast && power != Power::Lightning && dist < 600.0 {
            self.owed += (dist / k / match power { Power::Fire => 3.2, Power::Shadow => 4.5, _ => 6.0 } + 0.25).min(16.0);
            while self.owed >= 1.0 {
                self.owed -= 1.0;
                let u = r(0.0, 1.0); let at = p2(last.x + dx * u + r(-9.0, 9.0) * k, last.y + dy * u + r(8.0, 48.0) * k);
                match power {
                    Power::Fire => self.flame(at, k, main, second, None),
                    Power::Ice => self.bits.push(if r(0.0, 1.0) < 0.55 { Bit { p: at, v: p2(r(-20.0, 20.0) * k, r(-25.0, 15.0) * k), life: r(0.6, 1.1), r: r(3.0, 6.5) * k, grow: -1.0, turn: r(0.0, 3.0), spin: r(-2.0, 2.0), kind: Glow::Flake, color: main, ..BIT } }
                        else { Bit { p: p2(at.x, feet.y + r(-2.0, 5.0) * k), life: 0.9, r: r(4.0, 8.0) * k, grow: -4.0, color: c(Rgb(0xEAF8FF), 0.55), ..BIT } }),
                    Power::Quake => if r(0.0, 1.0) < 0.35 { self.rock(p2(at.x, feet.y + 3.0 * k), k, p2(r(-60.0, 60.0) * k, r(60.0, 150.0) * k), feet.y + r(-6.0, 4.0) * k); }
                        else { self.bits.push(Bit { p: p2(at.x, feet.y + r(0.0, 6.0) * k), v: p2(r(-14.0, 14.0) * k, r(5.0, 24.0) * k), life: 0.55, r: r(4.0, 8.0) * k, grow: 12.0, color: c(Rgb(0xCBB79C), 0.5), ..BIT }); },
                    Power::Shadow => self.smoke(at, k, main, second, None),
                    Power::Stars => self.bits.push(Bit { p: at, v: p2(r(-18.0, 18.0) * k, r(-18.0, 18.0) * k), life: r(0.5, 1.0), r: r(6.0, 13.0) * k, grow: -7.0, turn: r(-0.4, 0.4), spin: r(-1.0, 1.0), kind: Glow::Star, color: if r(0.0, 1.0) < 0.65 { main } else { second }, ..BIT }),
                    _ => {}
                }
            }
        }
        // Lightning: the path just run, redrawn with new kinks many times a second.
        if power == Power::Lightning && clock - self.strand_at > 0.045 { self.strand_at = clock; self.strands.iter_mut().flatten().for_each(|x| *x = r(-1.0, 1.0)); }

        // Tapping lets the power out.
        match cue {
            Some(LeftPaw | RightPaw) => self.burst(paw, k, main, second, 1.0, feet.y),
            Some(BothPaws) => self.burst(paw, k, main, second, 1.5, feet.y),
            Some(Meow | Fall) => self.burst(body, k, main, second, 1.3, feet.y),
            _ => {}
        }

        // Standing still, a little of it leaks out now and then.
        if matches!(act, Idle | Sit) && clock > self.next_idle {
            self.next_idle = clock + r(0.35, 1.1); let side = if r(0.0, 1.0) < 0.5 { 1.0 } else { -1.0 }; let at = p2(body.x + side * r(16.0, 34.0) * k, body.y + r(-18.0, 26.0) * k);
            match power {
                Power::Lightning => self.bolt(at, p2(at.x + side * r(8.0, 20.0) * k, at.y + r(-20.0, 20.0) * k), k, 0.16, if r(0.0, 1.0) < 0.5 { main } else { second }, k),
                Power::Fire => self.flame(at, k * 0.7, main, second, None),
                Power::Ice => self.bits.push(Bit { p: p2(at.x, at.y + 26.0 * k), v: p2(r(-6.0, 6.0) * k, -22.0 * k), life: 1.6, r: 4.0 * k, grow: -1.5, spin: 1.0, kind: Glow::Flake, color: main, ..BIT }),
                Power::Shadow => self.smoke(p2(at.x, feet.y + 6.0 * k), k * 0.8, main, second, None),
                Power::Stars => self.bits.push(Bit { p: at, v: p2(0.0, 9.0 * k), life: 0.9, r: 9.0 * k, grow: -5.0, spin: 0.8, kind: Glow::Star, color: main, ..BIT }),
                _ => {}
            }
        }
    }

    fn flame(&mut self, p: P2, k: f64, a: V4, b: V4, v: Option<P2>) { self.bits.push(Bit { p, v: v.unwrap_or_else(|| p2(r(-14.0, 14.0) * k, r(28.0, 85.0) * k)), life: r(0.3, 0.62), r: r(9.0, 17.0) * k, grow: -20.0, kind: Glow::Flame, color: if r(0.0, 1.0) < 0.6 { a } else { b }, ..BIT }); }
    fn smoke(&mut self, p: P2, k: f64, a: V4, b: V4, v: Option<P2>) { let mut color = if r(0.0, 1.0) < 0.7 { b } else { a }; color[3] = 0.55; self.bits.push(Bit { p, v: v.unwrap_or_else(|| p2(r(-16.0, 16.0) * k, r(2.0, 26.0) * k)), life: r(0.5, 0.95), r: r(9.0, 16.0) * k, grow: 12.0, turn: r(0.0, 6.0), spin: r(-2.0, 2.0), color, ..BIT }); }
    fn rock(&mut self, p: P2, k: f64, v: P2, floor: f64) { self.bits.push(Bit { p, v, life: r(0.55, 0.9), r: r(4.0, 8.0) * k, grow: -1.0, turn: r(0.0, 6.0), spin: r(-9.0, 9.0), kind: Glow::Rock, color: c(Rgb(0x8B7B6B), 1.0), fall: 620.0, floor, ..BIT }); }
    fn bolt(&mut self, a: P2, b: P2, w: f64, life: f64, color: V4, k: f64) {
        const N: usize = 7; let (dx, dy) = (b.x - a.x, b.y - a.y); let l = dx.hypot(dy).max(1.0);
        self.arcs.push(Arc { age: 0.0, life, w, color, pts: (0..=N).map(|i| { let u = i as f64 / N as f64; let j = if i == 0 || i == N { 0.0 } else { r(-1.0, 1.0) * (9.0 * k).min(l * 0.2) }; p2(a.x + dx * u - dy / l * j, a.y + dy * u + dx / l * j) }).collect() });
    }
    fn burst(&mut self, p: P2, k: f64, a: V4, b: V4, big: f64, floor: f64) {
        match self.kind {
            Power::Lightning => {
                around(7.0 * big, |c, s, i| { let l = r(26.0, 52.0) * k * big; self.bolt(p, p2(p.x + c * l, p.y + s * l * 0.75), 1.5 * k, r(0.14, 0.3), if i % 2 == 0 { a } else { b }, k); });
                self.bits.push(Bit { p, life: 0.22, r: 6.0 * k, grow: 130.0 * big, kind: Glow::Ring, color: a, ..BIT });
            }
            Power::Fire => around(16.0 * big, |c, s, _| self.flame(p, k, a, b, Some(p2(c * r(50.0, 130.0) * k * big, s * r(30.0, 80.0) * k * big + 35.0 * k)))),
            Power::Ice => {
                around(8.0 * big, |c, s, _| { let l = r(16.0, 30.0) * k * big; self.arcs.push(Arc { pts: vec![p, p2(p.x + c * l, p.y + s * l * 0.7)], age: 0.0, life: 0.4, w: 2.6 * k, color: a }); });
                around(8.0 * big, |c, s, _| self.bits.push(Bit { p, v: p2(c * r(40.0, 110.0) * k, s * r(30.0, 80.0) * k + 20.0 * k), life: 0.75, r: r(4.0, 7.0) * k, grow: -3.0, spin: r(-4.0, 4.0), kind: Glow::Flake, color: a, ..BIT }));
            }
            Power::Quake => {
                for i in 0..2 { let q = i as f64; self.bits.push(Bit { p, life: 0.42 + q * 0.14, r: (4.0 - q * 2.0) * k + 1.0, grow: (120.0 - q * 35.0) * big, kind: Glow::Ring, color: if i == 0 { a } else { b }, ..BIT }); }
                around(9.0 * big, |c, _, _| self.rock(p, k, p2(c * r(50.0, 130.0) * k, r(110.0, 230.0) * k * big), floor + r(-10.0, 4.0) * k));
            }
            Power::Shadow => around(12.0 * big, |c, s, _| self.smoke(p, k, a, b, Some(p2(c * r(40.0, 100.0) * k * big, s * r(25.0, 60.0) * k * big)))),
            Power::Stars => around(12.0 * big, |c, s, i| self.bits.push(Bit { p, v: p2(c * r(60.0, 150.0) * k * big, s * r(50.0, 110.0) * k * big), life: r(0.45, 0.8), r: r(8.0, 15.0) * k, grow: -9.0, turn: r(-0.5, 0.5), spin: r(-2.0, 2.0), kind: Glow::Star, color: if i % 3 == 0 { b } else { a }, ..BIT })),
            Power::None => {}
        }
    }

    /// Everything to draw, furthest back first.
    pub fn sparks(&self, s: &Style, k: f64) -> Vec<Spark> {
        let (mut all, mut cores) = (Vec::new(), Vec::new());
        let mut seg = |a: P2, b: P2, ra: f64, rb: f64, color: V4, kind: Glow, turn: f64| {
            let q = Spark { a, b, ra, rb, color, kind, turn }; all.push(q);
            if kind == Glow::Bolt { cores.push(Spark { kind: Glow::Core, ..q }); }      // white middles go on last, so they never break at a kink
        };
        if self.kind == Power::Lightning && self.trail.len() > 2 {
            // Points along the path at even distances, so the kinks are the same size at every speed.
            let mut path: Vec<(P2, f64)> = vec![]; let (mut carry, gap) = (0.0, 13.0 * k);
            for w in self.trail.windows(2).rev() {
                let (b, (a, at, on)) = (w[0].0, w[1]); let l = (b.x - a.x).hypot(b.y - a.y); if !on || l <= 0.01 || l >= 900.0 { continue; }
                while carry <= l && path.len() < 62 { let u = carry / l; path.push((p2(a.x + (b.x - a.x) * u, a.y + (b.y - a.y) * u), self.clock - at)); carry += gap; }
                carry -= l;
            }
            let st = &self.strands;
            for (n, high) in [50.0, 34.0, 20.0, 8.0].into_iter().enumerate() {
                let at = |i: usize| { let o = (i as f64 / 3.0).min(1.0); p2(path[i].0.x + st[(n + 1) % 4][i] * 6.0 * k * o, path[i].0.y + (high + st[n][i] * 11.0 * o) * k) };
                for i in 0..path.len().saturating_sub(1) {
                    let (f, g, w) = ((1.0 - path[i].1 / 0.34).max(0.0), (1.0 - path[i + 1].1 / 0.34).max(0.0), if n == 1 { 3.0 } else { 2.0 }); if f <= 0.02 { break; }
                    let color = c(if n % 2 == 0 { s.accent } else { s.accessory_color }, (f * 1.6).min(1.0) as f32); seg(at(i), at(i + 1), w * k * f, w * k * g, color, Glow::Bolt, 0.0);
                    if i > 1 && st[(n + 2) % 4][i].abs() > 0.86 { let q = at(i); seg(q, p2(q.x + st[n][i + 1] * 18.0 * k, q.y + st[(n + 3) % 4][i] * 20.0 * k), 1.1 * k * f, 0.3 * k, color, Glow::Bolt, 0.0); }
                }
            }
        }
        for b in &self.bits { let mut q = b.color; q[3] *= ((1.0 - b.age / b.life) * if b.kind == Glow::Smoke { 1.2 } else { 2.2 }).min(1.0) as f32; seg(b.p, b.p, b.r, b.r, q, b.kind, b.turn); }
        for a in &self.arcs {
            let mut q = a.color; q[3] = ((1.0 - a.age / a.life) * 1.8).min(1.0) as f32; let n = (a.pts.len() - 1) as f64;
            for (i, w) in a.pts.windows(2).enumerate() { seg(w[0], w[1], a.w * (1.0 - i as f64 / n * 0.8), a.w * (1.0 - (i + 1) as f64 / n * 0.8), q, Glow::Bolt, 0.0); }
        }
        all.extend(cores); all
    }
}

/// Left, bottom, right, top of everything in the list.
pub fn bounds(l: &[Spark]) -> [f64; 4] {
    l.iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, s| {
        let e = s.ra.max(s.rb) * if s.kind == Glow::Bolt { 4.0 } else { 1.5 } + 3.0;
        [b[0].min(s.a.x.min(s.b.x) - e), b[1].min(s.a.y.min(s.b.y) - e), b[2].max(s.a.x.max(s.b.x) + e), b[3].max(s.a.y.max(s.b.y) + e)]
    })
}

const PAD: f32 = 1.5;
const N: usize = 64;
/// Draws sparks. Every shape is worked out once per colour and then only scaled and turned.
#[derive(Default)]
pub struct Painter { sprites: HashMap<(Glow, u32), Pixmap> }
impl Painter {
    /// `scale`: pixels per point; `x`, `y`: the point at the picture's top left corner.
    pub fn draw(&mut self, g: &mut Pixmap, l: &[Spark], x: f64, y: f64, scale: f32) {
        let flat = |p: P2| v2((p.x - x) as f32 * scale, (y - p.y) as f32 * scale);
        for s in l {
            let (a, alpha) = (flat(s.a), clamp01(s.color[3]));
            if matches!(s.kind, Glow::Bolt | Glow::Core) {
                let (b, w) = (flat(s.b), (s.ra + s.rb) as f32 / 2.0); let rgb = [s.color[0], s.color[1], s.color[2]];
                if s.kind == Glow::Core { rod(g, a, b, [1.0; 3], &[(w * 1.1 * scale, alpha)]); }
                else { rod(g, a, b, rgb, &[((w * 6.5 + 2.0) * scale, alpha * 0.07), ((w * 4.4 + 1.5) * scale, alpha * 0.11), ((w * 2.5 + 1.0) * scale, alpha)]); }
                continue;
            }
            let color = [s.color[0], s.color[1], s.color[2]].map(|v| (v * 255.0) as u8);
            if self.sprites.len() > 40 { self.sprites.clear(); }
            let i = self.sprites.entry((s.kind, Rgb::of(color).0)).or_insert_with(|| sprite(s.kind, s.color));
            let half = s.ra as f32 * PAD * scale; let z = 2.0 * half / N as f32;
            let t = Transform::from_translate(-(N as f32) / 2.0, -(N as f32) / 2.0).post_scale(z, z).post_rotate(-s.turn.to_degrees() as f32).post_translate(a.x, a.y);
            g.draw_pixmap(0, 0, i.as_ref(), &PixmapPaint { opacity: alpha, quality: FilterQuality::Bilinear, ..Default::default() }, t, None);
        }
    }
}
/// A round-ended line, straight into the picture: several widths and strengths of one colour at once.
fn rod(g: &mut Pixmap, a: V2, b: V2, rgb: [f32; 3], coats: &[(f32, f32)]) {
    let e = coats[0].0 / 2.0 + 1.0; let (w, h) = (g.width() as usize, g.height() as usize);
    let span = |p: f32, q: f32, n: usize| ((p.min(q) - e).max(0.0) as usize)..((p.max(q) + e).ceil().max(0.0) as usize).min(n);
    let (dx, dy) = (b.x - a.x, b.y - a.y); let l = (dx * dx + dy * dy).max(1e-6);
    let xs = span(a.x, b.x, w);
    let data = g.data_mut();
    for y in span(a.y, b.y, h) {
        for x in xs.clone() {
            let (px, py) = (x as f32 + 0.5 - a.x, y as f32 + 0.5 - a.y); let t = clamp01((px * dx + py * dy) / l); let d = (px - dx * t).hypot(py - dy * t);
            let q = &mut data[(y * w + x) * 4..][..4];
            for &(wide, alpha) in coats {
                let c = clamp01(wide / 2.0 + 0.5 - d) * alpha.min(1.0); if c <= 0.0 { break; }
                for i in 0..3 { q[i] = (rgb[i] * c * 255.0 + q[i] as f32 * (1.0 - c) + 0.5) as u8; }
                q[3] = (c * 255.0 + q[3] as f32 * (1.0 - c) + 0.5) as u8;
            }
        }
    }
}
fn sprite(k: Glow, c: V4) -> Pixmap {
    let mut p = Pixmap::new(N as u32, N as u32).unwrap();
    for (i, q) in p.data_mut().chunks_exact_mut(4).enumerate() {
        let at = |v: usize| ((v as f32 + 0.5) / N as f32 * 2.0 - 1.0) * PAD;
        let v = shade(k, v3(c[0], c[1], c[2]), at(i % N), -at(i / N));
        for (o, x) in q.iter_mut().zip(v) { *o = (x * 255.0) as u8; }
    }
    p
}
/// One point of a shape with radius 1. Premultiplied.
fn shade(kind: Glow, col: V3, x: f32, y: f32) -> V4 {
    const E: f32 = PAD * 2.0 / N as f32;
    let step = |a: f32, b: f32, v: f32| smooth((v - a) / (b - a)); let len = f32::hypot;
    let out = |v: V3, a: f32| v4(v * a, a); let white = v3(1.0, 1.0, 1.0);
    match kind {
        Glow::Flame => {    // a drop with a hot middle
            let d = len(x * (1.0 + y.max(0.0) * 0.55), y * if y > 0.0 { 0.78 } else { 1.0 }); out(col.mix(v3(1.0, 0.96, 0.72), step(0.62, 0.1, len(x, y + 0.22))), step(1.0, 0.72, d))
        }
        Glow::Flake => {    // six arms with a dark enough edge for white pages
            let s6 = PI / 3.0; let an = (frac(y.atan2(x) / s6 + 0.5) - 0.5).abs() * s6; let l = len(x, y); let (hx, hy) = (l * cos(an), l * sin(an)); let nx = hx - 0.52;
            let d = (hy - 0.09).max(hx - 1.0).min(((hy - nx).abs() - 0.09).max((nx - 0.26).max(-nx)));
            let (inside, rim) = (clamp01(0.5 - d / E), clamp01(0.5 - (d - 0.13) / E) * 0.85); out(col.mix(white, inside), inside.max(rim))
        }
        Glow::Star => {     // four points
            let d = x.abs().sqrt() + y.abs().sqrt() - 1.0; let k = clamp01(0.5 - d / (E * 1.5 + 0.02)).max(0.25 * (-(x * x + y * y) * 5.0).exp()); out(col.mix(white, step(-0.35, -0.75, d)), k)
        }
        Glow::Ring => out(col, clamp01(0.5 - ((len(x, y * 2.0) - 0.86).abs() - 0.09) / (E * 1.6)) * 0.9),
        Glow::Smoke => out(col, step(1.0, 0.55, (len(x - 0.25, y - 0.1) / 0.72).min(len(x + 0.32, y - 0.08) / 0.62).min(len(x, y + 0.28) / 0.66))),
        _ => {              // stone
            let (ax, ay) = (x.abs(), y.abs()); let d = ax.max(ay).max((ax + ay) * 0.72) - 0.8; let k = if y > 0.0 { 1.12 } else { 0.85 };
            out(v3(0.98, 0.97, 0.95).mix(v3((col.x * k).min(1.0), (col.y * k).min(1.0), (col.z * k).min(1.0)), clamp01(0.5 - (d + 0.16) / E)), clamp01(0.5 - d / E))
        }
    }
}
