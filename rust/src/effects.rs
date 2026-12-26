//! Hand-drawn extras around the character: speech bubble, Zzz, hearts, stars, tap marks. Canvas units, y up.
use std::f32::consts::TAU;

use tiny_skia::{Color, Path, PathBuilder};

use crate::draw::*;
use crate::fonts;
use crate::maths::*;
use crate::pose::{Act::*, Cel, HIT};
use crate::rig::{CANVAS_H, CANVAS_W, Frame};
use crate::style::{Rgb, Style};

const WHITE: Rgb = Rgb(0xFAFAF7);
/// How loud a meow is, and which way the cat looks.
#[derive(Clone, Copy)]
pub struct Say { pub heading: f32, pub loudness: f32 }

/// Is there anything to draw at this moment?
pub fn active(c: &Cel) -> bool { match c.act { LeftPaw | RightPaw | BothPaws => c.t > HIT + 0.02 && c.t < HIT + 0.32, Sleep => c.t > 1.2, Meow | Purr => true, Fall => c.t > 0.8, _ => false } }

pub fn draw(g: &mut Canvas, a: &Cel, f: &Frame, s: &Style, say: Say) {
    let (t, hx, hy, top) = (a.t, f.head.x, f.head.y, f.ear_top.y);
    match a.act {
        LeftPaw | RightPaw | BothPaws => {
            let k = (t - HIT - 0.02) / 0.3; if k <= 0.0 || k >= 1.0 { return; }
            let way = (sin(say.heading) * 0.42).atan2(cos(say.heading));
            for i in -2..=2 {
                let q = way + i as f32 * 0.5; let r0 = 9.0 + 7.0 * k; let r1 = r0 + 7.0 * (1.0 - k * 0.6); let (ux, uy) = (cos(q), sin(q) * 0.75);
                let l = lines([(f.paw.x + ux * r0, f.paw.y + uy * r0), (f.paw.x + ux * r1, f.paw.y + uy * r1)], false);
                g.line(&l, color(WHITE, 0.8 * (1.0 - k)), 4.1); g.line(&l, grey(0.1, 1.0 - k), 1.7);
            }
        }
        Sleep if t > 1.2 => for i in 0..3 {
            let k = ((t - 1.2) / 2.7 + i as f32 / 3.0) % 1.0;
            text(g, "Z", hx + 12.0 + 17.0 * k + sin(k * 7.0) * 2.0, top + 2.0 + 36.0 * k, 9.0 + 9.0 * k, grey(0.15, (k * 6.0).min(1.0) * (1.0 - k)), true, 0.15);
        },
        Meow => {
            let pop = (t / 0.13).min(1.0); let fade = ((t - 0.88) / 0.22).max(0.0); let size = (0.62 + 0.5 * say.loudness) * if pop < 1.0 { pop * 1.12 } else { 1.0 } * (1.0 - fade * 0.35); let al = 1.0 - fade;
            if size <= 0.05 { return; }
            let left = if cos(say.heading) > 0.2 { 1.0 } else { -1.0 }; let w = (fonts::word(&s.word, 23.0).map_or(0.0, |p| p.bounds().width()) + 28.0).max(60.0); let half = w / 2.0 * size;
            let (x, y) = (clamp(hx + left * 26.0, half + 4.0, CANVAS_W - half - 4.0), (top + 24.0).min(CANVAS_H - 21.0));
            let mut g = g.moved(x, y, 0.0, size, size);
            for (dx, dy, r) in [(-left * 14.0, -24.0, 4.2), (-left * 18.0, -32.0, 2.6)] { bubble(&mut g, dx, dy, r, r * 0.85, 2.0, al); }
            let mut g = g.moved(0.0, 0.0, sin(t * 18.0) * 0.02 + 0.02, 1.0, 1.0);
            bubble(&mut g, 0.0, 0.0, w / 2.0, 17.0, 3.0, al);
            text(&mut g, &s.word, 0.0, 0.0, 23.0, grey(0.04, al), false, 0.03);
        }
        Purr => {
            for i in 0..4 {
                let k = t / 1.5 - i as f32 * 0.16; if k <= 0.0 || k >= 1.0 { continue; }
                heart(g, hx + if i % 2 == 0 { 1.0 } else { -1.0 } * (17 + i * 4) as f32 + sin(k * 8.0) * 2.0, top - 8.0 + 34.0 * k, 5.5 + (i % 3) as f32 * 1.6, s.accent, 1.0 - k * k);
            }
            for side in [-1.0, 1.0] { for i in 0..2 {
                let x = 120.0 + side * (if i == 0 { 46.0 } else { 51.0 } + sin(t * 45.0));
                let mut p = PathBuilder::new(); p.move_to(x, 82.0); p.quad_to(x + side * 5.0, 93.0, x, 104.0); g.line(&p.finish(), grey(0.45, if i == 0 { 0.75 } else { 0.35 }), 1.6);
            } }
        }
        Fall if t > 0.8 => {
            let fade = ((t - 0.8) * 5.0).min(1.0) * clamp01((2.6 - t) * 4.0);
            for i in 0..5 { let q = i as f32 / 5.0 * TAU + t * 4.0; star(g, hx + cos(q) * 23.0, hy + 27.0 + sin(q) * 7.0, 4.2 - sin(q), s.accent, fade); }
        }
        _ => {}
    }
}
/// The skeleton, joint by joint.
pub fn skeleton(g: &mut Canvas, f: &Frame) {
    for (b, c) in f.bones.iter().zip([0xE8536B, 0x4FB3E0, 0xE8536B, 0x4FB3E0, 0x9A6BE8, 0xE5B437, 0x62D08C, 0x62D08C].into_iter().cycle()) {
        let c = color(Rgb(c), 1.0); g.line(&lines(b.iter().map(|p| (p.x, p.y)), false), c, 1.3);
        for q in b { let dot = circle(q.x, q.y, 1.5); g.fill(&dot, Color::WHITE); g.line(&dot, c, 0.7); }
    }
}
fn bubble(g: &mut Canvas, x: f32, y: f32, rx: f32, ry: f32, w: f32, al: f32) {
    let p = oval(x - rx, y - ry, 2.0 * rx, 2.0 * ry); g.fill(&p, grey(1.0, al)); g.line(&p, grey(0.04, al), w);
    if rx > 15.0 { g.line(&oval(x - rx + 0.5, y - ry + 0.2, 2.0 * rx + 1.2, 2.0 * ry - 2.0), grey(0.04, al), w * 0.55); }
}
#[allow(clippy::too_many_arguments)]
fn text(g: &mut Canvas, s: &str, x: f32, y: f32, size: f32, c: Color, halo: bool, tilt: f32) {
    // Written once at one size and then stretched, so that growing letters do not fill the store of words.
    if c.alpha() <= 0.0 { return; } let p = fonts::word(s, 23.0); let k = size / 23.0; let mut g = g.moved(x, y, tilt, k, k);
    if halo { g.line(&p, color(WHITE, c.alpha() * 0.9), 4.6); }
    g.fill(&p, c);
}
fn shape(g: &mut Canvas, p: Option<Path>, c: Rgb, k: f32) { g.line(&p, color(WHITE, k), 2.4); g.fill(&p, color(c, k)); }
fn heart(g: &mut Canvas, x: f32, y: f32, r: f32, c: Rgb, k: f32) {
    let q = |a: f32, b: f32| (x + a * r, y + b * r); let mut p = PathBuilder::new(); let (m, n) = (q(0.0, -0.9), q(0.0, 0.5)); p.move_to(m.0, m.1);
    for (a, b, to) in [(q(-1.5, 0.1), q(-0.8, 1.25), n), (q(0.8, 1.25), q(1.5, 0.1), m)] { p.cubic_to(a.0, a.1, b.0, b.1, to.0, to.1); }
    p.close(); shape(g, p.finish(), c, k);
}
fn star(g: &mut Canvas, x: f32, y: f32, r: f32, c: Rgb, k: f32) { shape(g, lines((0..10).map(|i| { let q = i as f32 / 10.0 * TAU + PI / 2.0; let k = if i % 2 == 0 { r } else { r * 0.48 }; (x + cos(q) * k, y + sin(q) * k) }), true), c, k); }
