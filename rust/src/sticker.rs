//! "Picture" characters: an emoji or the user's own image with a sticker edge.
use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};

use tiny_skia::{BlendMode, FillRule, FilterQuality, GradientStop, LinearGradient, Mask, Path, Pixmap, PixmapPaint, Point, RadialGradient, Shader, SpreadMode, SweepGradient, Transform};
use ttf_parser::{Face, GlyphId, RasterImageFormat, RgbaColor, colr};

use crate::draw::{Canvas, color, grey, oval, paint, put, resize};
use crate::fonts;
use crate::maths::*;
use crate::pose::{Act::*, Cel, HIT};
use crate::style::{Rgb, Style};

const N: u32 = 360;
/// The sticker at full size, and at a half, a quarter and an eighth of it.
type Sizes = [Pixmap; 4];
static KEPT: Mutex<Vec<(String, Arc<Sizes>)>> = Mutex::new(Vec::new());

fn sizes(s: &Style) -> Arc<Sizes> {
    let key = format!("{}|{:?}|{}|{}", s.emoji, s.image_file, s.outline.0, s.outline_width);
    let mut kept = KEPT.lock().unwrap();
    if let Some(k) = kept.iter().find(|k| k.0 == key) { return k.1.clone(); }
    if kept.len() >= 6 { kept.remove(0); }
    let full = make(s); let small = [2, 4, 8].map(|n| resize(&full, N / n, N / n)); let [a, b, c] = small;
    let all = Arc::new([full, a, b, c]); kept.push((key, all.clone())); all
}
/// Reads a picture file. Too large ones are refused by the decoder.
pub fn open(path: &std::path::Path) -> Option<Pixmap> {
    let i = image::ImageReader::open(path).ok()?.with_guessed_format().ok()?.decode().ok()?; pixmap(i)
}
fn pixmap(i: image::DynamicImage) -> Option<Pixmap> {
    let i = i.into_rgba8(); let mut p = Pixmap::new(i.width(), i.height())?;
    for (o, c) in p.pixels_mut().iter_mut().zip(i.pixels()) { *o = tiny_skia::ColorU8::from_rgba(c[0], c[1], c[2], c[3]).premultiply(); }
    Some(p)
}
fn make(s: &Style) -> Pixmap {
    let mut art = Pixmap::new(N, N).unwrap();
    // No picture: it was removed or is damaged.
    let own = s.image_file.as_ref().and_then(|f| open(&crate::model::folder().join(std::path::Path::new(f).file_name()?)));
    if let Some(p) = &own {
        let k = (300.0 / p.width() as f32).min(300.0 / p.height() as f32); let q = resize(p, ((p.width() as f32 * k) as u32).max(1), ((p.height() as f32 * k) as u32).max(1));
        put(&mut art, &q, 180 - q.width() as i32 / 2, 330 - q.height() as i32);
    } else { emoji(&mut art, if s.emoji.is_empty() { "\u{1F43E}" } else { &s.emoji }); }
    let mut edge = art.clone(); let [r, g, b] = s.outline.bytes();
    for c in edge.pixels_mut() { *c = tiny_skia::ColorU8::from_rgba(r, g, b, c.alpha()).premultiply(); }
    let mut out = Pixmap::new(N, N).unwrap(); let w = 10.0 * s.outline_width;
    if w > 0.0 { for i in 0..32 { let q = i as f32 / 32.0 * TAU; put(&mut out, &edge, (cos(q) * w).round() as i32, (sin(q) * w).round() as i32); } }
    put(&mut out, &art, 0, 0); out
}

/// Colour emoji for the text boxes: the letters of a font have only one colour.
pub fn rasterizer() -> egui::GlyphRasterizer {
    egui::GlyphRasterizer::new("cat-cursor emoji", |q| {
        if !egui::has_emoji_presentation(q.cluster) { return None; } let (wide, n) = (q.font_size_px * 1.2, (q.font_size_px * 1.44).ceil().max(1.0) as u32); let mut p = Pixmap::new(N, N)?; emoji(&mut p, q.cluster); let p = resize(&p, n, n);
        let pixels = p.pixels().iter().map(|c| egui::Color32::from_rgba_premultiplied(c.red(), c.green(), c.blue(), c.alpha())).collect(); let image = egui::ColorImage::new([n as usize; 2], pixels);
        Some(egui::RasterizedGlyph { bitmap: egui::GlyphBitmap { image, offset_px: egui::vec2((wide - n as f32) / 2.0, -q.font_size_px * 0.36 - n as f32 / 2.0), is_color: true }, advance_px: wide })
    }).with_priority(egui::FontPriority::Highest)
}
/// Centred in the picture. Families and flags are several characters that the font joins into one drawing.
fn emoji(to: &mut Pixmap, s: &str) {
    let face = |f: fonts::Found| Some((rustybuzz::Face::from_slice(f.0, f.1)?, Face::parse(f.0, f.1).ok()?));
    let has = |f: &fonts::Found| Face::parse(f.0, f.1).is_ok_and(|x| s.chars().next().is_some_and(|c| x.glyph_index(c).is_some()));
    let Some((shaper, f)) = fonts::emoji().filter(has).or_else(|| fonts::covering(s.chars().next()?, 700)).or(Some((fonts::BOLD, 0))).and_then(face) else { return };
    let mut b = rustybuzz::UnicodeBuffer::new(); b.push_str(s); b.guess_segment_properties();
    let shaped = rustybuzz::shape(&shaper, &[], b); let k = 230.0 / f.units_per_em() as f32; let glyphs = shaped.glyph_infos().len().min(12) as u32;
    // Drawn on a strip that is large enough for all of it, then cut to what is there.
    let mut art = Pixmap::new(400 * glyphs.max(1) + 100, 500).unwrap(); let mut x = 60.0;
    for (i, p) in shaped.glyph_infos().iter().zip(shaped.glyph_positions()).take(glyphs as usize) {
        let id = GlyphId(i.glyph_id as u16); let at = Transform::from_row(k, 0.0, 0.0, -k, x, 340.0);
        if let Some((r, p)) = f.glyph_raster_image(id, 160).filter(|r| r.format == RasterImageFormat::PNG).and_then(|r| Some((r, pixmap(image::load_from_memory(r.data).ok()?)?))) {
            let z = 230.0 / r.pixels_per_em as f32;
            art.draw_pixmap(0, 0, p.as_ref(), &PixmapPaint { quality: FilterQuality::Bicubic, ..Default::default() }, Transform::from_row(z, 0.0, 0.0, z, x + r.x as f32 * z, 340.0 - (r.y as f32 + r.height as f32) * z), None);
        } else {
            let mut c = Colour { f: &f, art: vec![(art, BlendMode::SourceOver)], at: vec![at], path: None, clips: vec![] };
            if f.is_color_glyph(id) { f.paint_color_glyph(id, 0, RgbaColor::new(0, 0, 0, 255), &mut c); }
            art = c.art.swap_remove(0).0;
            if !f.is_color_glyph(id) { if let Some(p) = fonts::glyph(&f, id, at) { art.fill_path(&p, &paint(grey(0.0, 1.0)), FillRule::Winding, Transform::identity(), None); } }
        }
        x += p.x_advance as f32 * k;
    }
    let (w, mut b) = (art.width() as usize, [usize::MAX, usize::MAX, 0, 0]);
    for (i, _) in art.pixels().iter().enumerate().filter(|p| p.1.alpha() > 8) { let (x, y) = (i % w, i / w); b = [b[0].min(x), b[1].min(y), b[2].max(x + 1), b[3].max(y + 1)]; }
    if b[2] == 0 { return; }
    let (bw, bh) = ((b[2] - b[0]) as f32, (b[3] - b[1]) as f32); let z = 1.15f32.min(300.0 / bw).min(300.0 / bh);
    to.draw_pixmap(0, 0, art.as_ref(), &PixmapPaint { quality: FilterQuality::Bicubic, ..Default::default() }, Transform::from_row(z, 0.0, 0.0, z, 180.0 - (b[0] as f32 + bw / 2.0) * z, 180.0 - (b[1] as f32 + bh / 2.0) * z), None);
}
/// Draws the layers of a colour font (Windows). A clip is remembered as its shape and what lies outside the ones before it.
struct Colour<'a, 'f> { f: &'f Face<'a>, art: Vec<(Pixmap, BlendMode)>, at: Vec<Transform>, path: Option<Path>, clips: Vec<(Option<Path>, Option<Mask>)> }
impl Colour<'_, '_> {
    fn now(&self) -> Transform { *self.at.last().unwrap() }
    fn stops(it: impl Iterator<Item = colr::ColorStop>) -> Vec<GradientStop> { let mut v: Vec<_> = it.map(|s| (s.stop_offset, s.color)).collect(); v.sort_by(|a, b| a.0.total_cmp(&b.0)); v.into_iter().map(|(o, c)| GradientStop::new(clamp01(o), tint(c))).collect() }
}
fn tint(c: RgbaColor) -> tiny_skia::Color { tiny_skia::Color::from_rgba8(c.red, c.green, c.blue, c.alpha) }
impl<'a> colr::Painter<'a> for Colour<'a, '_> {
    fn outline_glyph(&mut self, id: GlyphId) { self.path = fonts::glyph(self.f, id, self.now()); }
    fn paint(&mut self, p: colr::Paint<'a>) {
        let t = self.now(); let point = Point::from_xy;
        let spread = |e| match e { colr::GradientExtend::Pad => SpreadMode::Pad, colr::GradientExtend::Repeat => SpreadMode::Repeat, colr::GradientExtend::Reflect => SpreadMode::Reflect };
        let shader = match p {
            colr::Paint::Solid(c) => Some(Shader::SolidColor(tint(c))),
            colr::Paint::LinearGradient(g) => {     // the third point turns the lines of equal colour
                let (d, q) = ((g.x1 - g.x0, g.y1 - g.y0), (g.y2 - g.y0, g.x0 - g.x2)); let l = (q.0 * q.0 + q.1 * q.1).max(1e-6); let k = (d.0 * q.0 + d.1 * q.1) / l;
                LinearGradient::new(point(g.x0, g.y0), point(g.x0 + q.0 * k, g.y0 + q.1 * k), Self::stops(g.stops(0, self.f.variation_coordinates())), spread(g.extend), t)
            }
            colr::Paint::RadialGradient(g) => RadialGradient::new(point(g.x0, g.y0), g.r0, point(g.x1, g.y1), g.r1, Self::stops(g.stops(0, self.f.variation_coordinates())), spread(g.extend), t),
            colr::Paint::SweepGradient(g) => SweepGradient::new(point(g.center_x, g.center_y), g.start_angle * 180.0, g.end_angle * 180.0, Self::stops(g.stops(0, self.f.variation_coordinates())), spread(g.extend), t),
        };
        let (path, mask) = match self.clips.last() { Some((Some(p), m)) => (Some(p), m.as_ref()), Some((None, m)) => (self.path.as_ref(), m.as_ref()), None => (self.path.as_ref(), None) };
        if let (Some(shader), Some(path)) = (shader, path) { self.art.last_mut().unwrap().0.fill_path(path, &tiny_skia::Paint { shader, anti_alias: true, ..Default::default() }, FillRule::Winding, Transform::identity(), mask); }
    }
    fn push_clip(&mut self) {
        let mask = match self.clips.last() {
            Some((Some(p), m)) => { let mut q = m.clone(); match &mut q { Some(q) => q.intersect_path(p, FillRule::Winding, true, Transform::identity()), None => { let a = &self.art[0].0; let mut n = Mask::new(a.width(), a.height()).unwrap(); n.fill_path(p, FillRule::Winding, true, Transform::identity()); q = Some(n); } } q }
            Some((None, m)) => m.clone(), None => None };
        self.clips.push((self.path.clone(), mask));
    }
    fn push_clip_box(&mut self, _: colr::ClipBox) { let m = self.clips.last().and_then(|c| c.1.clone()); self.clips.push((None, m)); }     // only tells how large the drawing is
    fn pop_clip(&mut self) { self.clips.pop(); }
    fn push_layer(&mut self, m: colr::CompositeMode) {
        use colr::CompositeMode as C;
        let mode = match m { C::Clear => BlendMode::Clear, C::Source => BlendMode::Source, C::Destination => BlendMode::Destination, C::DestinationOver => BlendMode::DestinationOver, C::SourceIn => BlendMode::SourceIn, C::DestinationIn => BlendMode::DestinationIn, C::SourceOut => BlendMode::SourceOut,
            C::DestinationOut => BlendMode::DestinationOut, C::SourceAtop => BlendMode::SourceAtop, C::DestinationAtop => BlendMode::DestinationAtop, C::Xor => BlendMode::Xor, C::Plus => BlendMode::Plus, C::Screen => BlendMode::Screen, C::Overlay => BlendMode::Overlay, C::Multiply => BlendMode::Multiply, C::SoftLight => BlendMode::SoftLight, _ => BlendMode::SourceOver };
        let a = &self.art[0].0; self.art.push((Pixmap::new(a.width(), a.height()).unwrap(), mode));
    }
    fn pop_layer(&mut self) { if self.art.len() > 1 { let (p, blend_mode) = self.art.pop().unwrap(); self.art.last_mut().unwrap().0.draw_pixmap(0, 0, p.as_ref(), &PixmapPaint { blend_mode, ..Default::default() }, Transform::identity(), None); } }
    fn push_transform(&mut self, t: ttf_parser::Transform) { let n = self.now().pre_concat(Transform::from_row(t.a, t.b, t.c, t.d, t.e, t.f)); self.at.push(n); }
    fn pop_transform(&mut self) { self.at.pop(); }
}

/// The sticker alone, in a square.
pub fn image(s: &Style, px: u32) -> Pixmap { resize(&sizes(s)[0], px, px) }
/// Into the canvas' own units.
pub fn put_in(g: &mut Canvas, s: &Style, x: f32, y: f32, side: f32) {
    let all = sizes(s); let t = g.at; let px = side * (t.sx * t.sx + t.ky * t.ky).sqrt();
    let p = all.iter().rev().find(|p| p.width() as f32 >= px).unwrap_or(&all[0]); let k = side / p.width() as f32;
    g.to.draw_pixmap(0, 0, p.as_ref(), &PixmapPaint { quality: FilterQuality::Bilinear, ..Default::default() }, t.pre_translate(x, y + side).pre_scale(k, -k), None);
}
pub fn draw(g: &mut Canvas, a: &Cel, heading: f32, s: &Style) {
    let (t, time, w, left) = (a.t, a.time, a.phase * TAU, if cos(heading) <= 0.0 { 1.0 } else { -1.0 }); let (mut x, mut y, mut rot, mut sx, mut sy) = (0.0, 0.0, 0.0, 1.0, 1.0);
    match a.act {
        Walk | Drag => { y = sin(w).abs() * 9.0; rot = sin(w) * 0.12; sy = 1.0 + sin(w * 2.0) * 0.05; sx = 2.0 - sy; }
        Run => { y = sin(w).abs() * 16.0; rot = left * 0.2 + sin(w) * 0.08; sy = 1.0 + sin(w).abs() * 0.1; sx = 2.0 - sy; }
        LeftPaw | RightPaw | BothPaws => { let k = if t < HIT { -0.5 * sin(t / HIT * PI) } else { (1.0 - (t - HIT) / 0.3).max(0.0) }; sy = 1.0 - 0.25 * k; sx = 1.0 + 0.2 * k; rot = left * 0.18 * k; }     // up, then down
        Fall => { rot = if t < 0.8 { t / 0.8 * 4.0 * PI } else { PI * 0.5 * left * clamp01((2.6 - t) * 3.0) }; y = if t < 0.8 { 8.0 } else { 0.0 }; }
        Purr => { rot = sin(time * 12.0) * 0.12; x = sin(time * 40.0) * 0.8; }
        Roll => rot = a.roll_angle * left,
        Sleep | Lie => { let k = (t * 2.0).min(1.0); sy = 1.0 - 0.28 * k + sin(time * 1.6) * 0.03; sx = 1.0 + 0.14 * k; }
        Meow => { sy = 1.0 + sin(t.min(1.0) * PI) * 0.14; sx = 2.0 - sy; }
        Stretch | Wake => { sx = 1.0 + sin(t.min(1.0) * PI) * 0.22; sy = 2.0 - sx; }
        Loading => rot = sin(time * 3.0) * 0.15,
        _ => { sy = 1.0 + sin(time * 2.4) * 0.025; sx = 2.0 - sy; }
    }
    const D: f32 = 78.0; let spin = matches!(a.act, Roll | Fall); let foot = if spin { 0.5 } else if s.image_file.is_none() { 0.2 } else { 0.08 };
    g.fill(&oval(122.0 - 28.0 * sx, 50.0, 60.0 * sx, 16.0), color(Rgb(0), 0.13));
    put_in(&mut g.moved(120.0 + x, 58.0 + y + if spin { D * 0.42 } else { 0.0 }, rot, sx, sy), s, -D / 2.0, -D * foot, D);
}
