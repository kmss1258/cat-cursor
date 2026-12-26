//! Flat shapes on a picture, in the units of the cat's canvas (y up).
use tiny_skia::{Color, FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, Rect, Stroke, Transform};

use crate::maths::clamp01;
use crate::style::Rgb;

pub fn color(c: Rgb, alpha: f32) -> Color { let [r, g, b, _] = c.vec(); Color::from_rgba(r, g, b, clamp01(alpha)).unwrap() }
pub fn grey(w: f32, alpha: f32) -> Color { Color::from_rgba(w, w, w, clamp01(alpha)).unwrap() }
pub fn oval(x: f32, y: f32, w: f32, h: f32) -> Option<Path> { PathBuilder::from_oval(Rect::from_xywh(x, y, w, h)?) }
pub fn circle(x: f32, y: f32, r: f32) -> Option<Path> { PathBuilder::from_circle(x, y, r) }
pub fn lines(p: impl IntoIterator<Item = (f32, f32)>, close: bool) -> Option<Path> {
    let mut b = PathBuilder::new();
    for (x, y) in p { if b.is_empty() { b.move_to(x, y); } else { b.line_to(x, y); } }
    if close { b.close(); }
    b.finish()
}

pub struct Canvas<'a> { pub to: &'a mut Pixmap, pub at: Transform }
impl Canvas<'_> {
    /// (ox, oy) is the canvas point at the bottom left corner of the picture.
    pub fn new(to: &mut Pixmap, scale: f32, ox: f32, oy: f32) -> Canvas<'_> { let h = to.height() as f32; Canvas { at: Transform::from_row(scale, 0.0, 0.0, -scale, -ox * scale, h + oy * scale), to } }
    /// The same picture with its middle moved, then turned (counterclockwise) and stretched.
    pub fn moved(&mut self, x: f32, y: f32, turn: f32, sx: f32, sy: f32) -> Canvas<'_> { let at = self.at.pre_translate(x, y).pre_concat(Transform::from_rotate(turn.to_degrees())).pre_scale(sx, sy); Canvas { to: self.to, at } }
    pub fn fill(&mut self, p: &Option<Path>, c: Color) { if let Some(p) = p { self.to.fill_path(p, &paint(c), FillRule::Winding, self.at, None); } }
    pub fn line(&mut self, p: &Option<Path>, c: Color, width: f32) { if let Some(p) = p { self.to.stroke_path(p, &paint(c), &Stroke { width, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() }, self.at, None); } }
}
pub fn paint(c: Color) -> Paint<'static> { let mut p = Paint { anti_alias: true, ..Default::default() }; p.set_color(c); p }

/// Resized with every pixel counted, for pictures that get much smaller.
pub fn resize(p: &Pixmap, w: u32, h: u32) -> Pixmap {
    let i = image::RgbaImage::from_raw(p.width(), p.height(), p.data().to_vec()).unwrap(); let mut q = Pixmap::new(w, h).unwrap();
    q.data_mut().copy_from_slice(&image::imageops::resize(&i, w, h, image::imageops::FilterType::CatmullRom));
    for c in q.data_mut().chunks_exact_mut(4) { for i in 0..3 { c[i] = c[i].min(c[3]); } }     // the filter overshoots at hard edges
    q
}
pub fn put(to: &mut Pixmap, p: &Pixmap, x: i32, y: i32) { to.draw_pixmap(x, y, p.as_ref(), &Default::default(), Transform::identity(), None); }
