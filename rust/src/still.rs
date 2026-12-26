//! Pictures of one character: gallery, icons, test sheets.
use tiny_skia::{Pixmap, Transform};

use crate::clip::{Clip, FACING, FLAT, QUIET};
use crate::draw::{Canvas, color, put, resize};
use crate::effects::{self, Say};
use crate::follower::{Follower, Mouse};
use crate::gpu::Gpu;
use crate::maths::*;
use crate::pose::{Act, Act::*, Animator, Cel, Pose};
use crate::powers::{Deed, Painter, Powers};
use crate::rig::{self, CANVAS_H, CANVAS_W, Frame, ORIGIN_X, ORIGIN_Y, Scene};
use crate::shader::shot;
use crate::sticker;
use crate::style::{Animal, BUILTINS, Power, Rgb, Style};

/// The bones of a moment, ready for the shader. `spin` is what the move adds to the heading.
pub fn frame(c: &Cel, s: &Style, heading: f32, shadow: f32, bones: bool) -> Frame {
    rig::build(&c.pose, s, Scene { heading, eyes: c.eyes(), spinner: if c.act == Loading { frac(c.time * 1.1) } else { -1.0 }, time: c.time, shadow, wind: c.wind, bones })
}
/// What goes on top of the shader's picture, or instead of it.
pub fn extras(g: &mut Canvas, c: &Cel, f: &Frame, s: &Style, say: Say, bones: bool) {
    let sticker = s.animal == Animal::Picture; if sticker { sticker::draw(g, c, say.heading, s); }
    effects::draw(g, c, f, s, say); if bones && !sticker { effects::skeleton(g, f); }
}
pub fn has_extras(c: &Cel, s: &Style, bones: bool) -> bool { s.animal == Animal::Picture || bones || effects::active(c) }

/// Part of the canvas: left, bottom, width, height.
type Cut = [f32; 4];
const WHOLE: Cut = [0.0, 0.0, CANVAS_W, CANVAS_H];
/// How a picture differs from the plain one.
pub struct With { pub cut: Cut, pub shadow: f32, pub bones: bool, pub tweak: fn(&mut Pose) }
impl Default for With { fn default() -> With { With { cut: WHOLE, shadow: 1.0, bones: false, tweak: |_| {} } } }

pub fn live(gpu: &mut Gpu, a: &Animator, s: &Style, scale: f32, w: &With) -> Pixmap {
    let mut cel = a.cel; (w.tweak)(&mut cel.pose);
    let [x, y, cw, ch] = w.cut; let (pw, ph) = (((cw * scale) as i32).max(1), ((ch * scale) as i32).max(1)); let f = frame(&cel, s, a.heading + a.spin(), w.shadow, w.bones);
    let extra = has_extras(&cel, s, w.bones); let mut p = if s.animal == Animal::Picture { Pixmap::new(pw as u32, ph as u32).unwrap() } else {
        let f = Frame { prims: f.prims.clone(), u: f.u, ..Default::default() }; gpu.still(shot(f, [0, 0, pw, ph], scale, x, y, 1.0).as_ref(), pw, ph) };
    if extra { extras(&mut Canvas::new(&mut p, scale, x, y), &cel, &f, s, Say { heading: a.heading, loudness: a.loudness }, w.bones); }
    p
}
pub fn image(gpu: &mut Gpu, s: &Style, act: Act, t: f32, heading: f32, scale: f32, w: &With) -> Pixmap {
    let mut a = Animator::new(heading, s.is_chibi()); a.gait = match act { Walk => 1.6, Run => 2.6, _ => 1.3 };
    a.play(act); a.seek(t); paint(gpu, s, &a, scale, w)
}
/// One frame of a move, just as the window plays it.
pub fn clip_frame(gpu: &mut Gpu, s: &Style, act: Act, n: f64, scale: f32) -> Pixmap {
    let heading = if act == Fall { FLAT } else { FACING }; let mut a = Animator::new(heading, s.is_chibi()); a.loudness = QUIET; a.cel = *Clip::of(act, heading, s.is_chibi()).at(n); paint(gpu, s, &a, scale, &With::default())
}
fn paint(gpu: &mut Gpu, s: &Style, a: &Animator, scale: f32, w: &With) -> Pixmap {
    if s.animal != Animal::Picture { return live(gpu, a, s, scale, w); }
    let mut p = Pixmap::new(((w.cut[2] * scale) as u32).max(1), ((w.cut[3] * scale) as u32).max(1)).unwrap(); sticker::put_in(&mut Canvas::new(&mut p, scale, w.cut[0], w.cut[1]), s, 60.0, 46.0, 120.0); p
}

/// Just the head, for the icon in the corner of the screen.
pub fn head(gpu: &mut Gpu, s: &Style, px: u32) -> Pixmap {
    if s.animal == Animal::Picture { return sticker::image(s, px); }
    let (side, y) = match s.animal { Animal::Chibi => (92.0, 66.0), Animal::Bunny => (106.0, 92.0), _ => (78.0, 92.0) };
    let tweak = |p: &mut Pose| { p.head_pitch = 0.3; p.head_roll = 0.1; p.eye_open = 1.0; p.ear_back = 0.0; };
    image(gpu, s, Sit, 0.0, -1.75, px as f32 / side + 0.0001, &With { cut: [120.0 - side / 2.0, y, side, side], shadow: 0.0, tweak, ..Default::default() })
}
/// The mark in the window's header: the cat lying down, so there is a head and a tail.
pub fn logo(gpu: &mut Gpu, s: &Style, px: u32) -> Pixmap {
    if matches!(s.animal, Animal::Picture | Animal::Chibi) { return head(gpu, s, px); }
    let side = if s.animal == Animal::Bunny { 100.0 } else { 76.0 };
    image(gpu, s, Lie, 2.0, -1.95, px as f32 / side + 0.0001, &With { cut: [126.0 - side / 2.0, 49.0, side, side], shadow: 0.0, ..Default::default() })
}
pub fn app_icon(gpu: &mut Gpu, s: &Style, px: u32) -> Pixmap {
    use tiny_skia::*;
    let mut to = Pixmap::new(px, px).unwrap(); let m = px as f32 * 0.02; let w = px as f32 - 2.0 * m; let (r, k) = (w * 0.225, w * 0.225 * 0.5523);
    let mut b = PathBuilder::new(); let e = m + w; b.move_to(m + r, m);
    b.line_to(e - r, m); b.cubic_to(e - r + k, m, e, m + r - k, e, m + r); b.line_to(e, e - r); b.cubic_to(e, e - r + k, e - r + k, e, e - r, e);
    b.line_to(m + r, e); b.cubic_to(m + r - k, e, m, e - r + k, m, e - r); b.line_to(m, m + r); b.cubic_to(m, m + r - k, m + r - k, m, m + r, m); b.close(); let shape = b.finish().unwrap();
    let shader = LinearGradient::new(Point::from_xy(0.0, 0.0), Point::from_xy(0.0, px as f32), vec![GradientStop::new(0.0, color(Rgb(0xF3CB57), 1.0)), GradientStop::new(1.0, color(Rgb(0xDDA526), 1.0))], SpreadMode::Pad, Transform::identity()).unwrap();
    to.fill_path(&shape, &Paint { shader, anti_alias: true, ..Default::default() }, FillRule::Winding, Transform::identity(), None);
    let i = if s.animal == Animal::Picture { let n = (w * 0.78) as u32; let mut i = Pixmap::new(px, px).unwrap(); put(&mut i, &sticker::image(s, n), (px - n) as i32 / 2, (px - n) as i32 / 2); i } else {
        let (side, y) = match s.animal { Animal::Chibi => (104.0, 58.0), Animal::Bunny => (132.0, 80.0), _ => (95.0, 80.0) };
        let tweak = |x: &mut Pose| { x.head_roll = 0.1; x.head_pitch = 0.3; x.tail_side = 0.0; x.tail_up = 0.0; x.eye_open = 1.0; x.ear_back = 0.0; };
        image(gpu, s, Sit, 0.0, -1.85, px as f32 / side + 0.0001, &With { cut: [120.0 - side / 2.0, y, side, side], shadow: 0.0, tweak, ..Default::default() }) };
    let mut mask = Mask::new(px, px).unwrap(); mask.fill_path(&shape, FillRule::Winding, true, Transform::identity());
    to.draw_pixmap(0, 0, i.as_ref(), &PixmapPaint::default(), Transform::identity(), Some(&mask)); to
}

/// Writes an .ico with the usual sizes.
pub fn ico(gpu: &mut Gpu, s: &Style) -> Vec<u8> {
    let sizes = [16u32, 20, 24, 32, 40, 48, 64, 128, 256]; let parts = sizes.map(|n| resize(&app_icon(gpu, s, n * 4), n, n).encode_png().unwrap());
    let mut o = vec![0, 0, 1, 0, sizes.len() as u8, 0]; let mut at = 6 + 16 * sizes.len() as u32;
    for (n, p) in sizes.iter().zip(&parts) { o.extend([*n as u8, *n as u8, 0, 0, 1, 0, 32, 0]); o.extend((p.len() as u32).to_le_bytes()); o.extend(at.to_le_bytes()); at += p.len() as u32; }
    parts.iter().for_each(|p| o.extend(p)); o
}
/// Any picture on a plain background.
fn page(w: u32, h: u32, c: u32) -> Pixmap { let mut p = Pixmap::new(w, h).unwrap(); p.fill(color(Rgb(c), 1.0)); p }

/// A contact sheet of every move, every direction and every character.
pub fn sheet(gpu: &mut Gpu, first: Option<&str>, zoom: f32) -> Pixmap {
    let acts = [(Idle, [0.0, 0.6, 1.2, 1.7]), (Walk, [0.0, 0.15, 0.3, 0.45]), (Run, [0.0, 0.1, 0.2, 0.3]), (Sit, [0.0, 0.8, 1.6, 2.4]), (Loading, [0.0, 0.4, 0.9, 1.3]), (Sleep, [0.6, 1.5, 2.4, 3.3]),
        (LeftPaw, [0.03, 0.12, 0.2, 0.4]), (RightPaw, [0.03, 0.12, 0.2, 0.4]), (BothPaws, [0.03, 0.12, 0.2, 0.4]), (Fall, [0.2, 0.5, 1.4, 2.4]), (Purr, [0.2, 0.7, 1.0, 1.5]), (Stretch, [0.1, 0.3, 0.6, 1.0]),
        (Meow, [0.08, 0.3, 0.6, 1.0]), (Roll, [0.0, 0.3, 0.7, 1.0]), (Drag, [0.0, 0.2, 0.4, 0.6]), (Wake, [0.05, 0.3, 0.5, 0.8])];
    let (cw, ch) = ((200.0 * zoom) as u32, (184.0 * zoom) as u32); let mut all = BUILTINS.clone();
    if let Some(s) = first.and_then(Style::builtin) { all[0] = s.clone(); all[1] = s.clone(); }
    let mut out = page(cw * 8, ch * (10 + all.len().div_ceil(8) as u32), 0xE8E8E8);
    let mut cell = |p: Pixmap, col: usize, row: usize| put(&mut out, &resize(&p, cw, ch), (col as u32 * cw) as i32, (row as u32 * ch) as i32); let plain = With::default();
    for (n, (a, times)) in acts.iter().enumerate() { for (k, t) in times.iter().enumerate() { cell(image(gpu, &all[0], *a, *t, -2.3, zoom, &With { bones: n == 0 && k == 3, ..Default::default() }), n % 2 * 4 + k, n / 2); } }
    for k in 0..8 { for i in 0..2 { cell(image(gpu, &all[i], Walk, 0.2, k as f32 * PI / 4.0, zoom, &plain), k, 8 + i); } }
    for (k, s) in all.iter().enumerate() { cell(image(gpu, s, [Idle, Sit, Run][k / 9 % 3], 0.0, -2.3, zoom, &plain), k % 8, 10 + k / 8); }
    out
}

/// Test sheet: every hero running, tapping and turning, on light and dark.
pub fn heroes(gpu: &mut Gpu) -> Pixmap {
    const K: f64 = 0.9; const H: u32 = 260; let list: Vec<_> = BUILTINS.iter().filter(|s| s.hero != Power::None).collect(); let mut all = page(1560, H * list.len() as u32, 0xF4F4F2); let mut brush = Painter::default();
    for (n, s) in list.iter().enumerate() { for col in 0..3 {
        let mut f = Follower::new(K); let mut p = Powers::default(); f.jump(p2(if col == 1 { 230.0 } else { 60.0 }, 90.0));
        for i in 0..if col == 1 { 70 } else { 34 } {
            let t = i as f64; let m = Mouse { p: if col == 1 { p2(260.0, 90.0) } else { p2(60.0 + t * 12.5, 95.0 + 45.0 * (t * 0.12).sin()) }, left_clicks: (col == 1 && i == 60) as u32, ..Default::default() };
            f.step(1.0 / 60.0, &m); let h = f.anim.heading as f64; let d = Deed { feet: f.pos, k: K, act: f.anim.act, cue: f.cue, paw: p2(f.pos.x + h.cos() * 33.0 * K, f.pos.y + h.sin() * 14.0 * K), drift: p2(0.0, 0.0), quiet: false }; p.step(1.0 / 60.0, s, d);
        }
        let mut one = page(520, H, if col < 2 { 0xF4F4F2 } else { 0x23252B }); brush.draw(&mut one, &p.sparks(s, K), 0.0, H as f64, 1.0);
        let cat = live(gpu, &f.anim, s, K as f32, &With::default()); put(&mut one, &cat, (f.pos.x - ORIGIN_X as f64 * K) as i32, (H as f64 - (f.pos.y - ORIGIN_Y as f64 * K)) as i32 - cat.height() as i32);
        all.draw_pixmap(col * 520, n as i32 * H as i32, one.as_ref(), &Default::default(), Transform::identity(), None);
    } }
    all
}
