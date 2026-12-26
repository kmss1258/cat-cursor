//! Letters as shapes. Our own font is inside the program; anything it cannot write comes from the system.
use std::path::PathBuf;
use std::sync::Mutex;

use tiny_skia::{Path, PathBuilder, Transform};
use ttf_parser::{Face, GlyphId, OutlineBuilder};

pub const BOLD: &[u8] = include_bytes!("../assets/Figtree-Bold.ttf");
pub const MEDIUM: &[u8] = include_bytes!("../assets/Figtree-Medium.ttf");

/// A font file of the system, read in place.
pub type Found = (&'static [u8], u32);
fn open(p: &std::path::Path) -> Option<&'static [u8]> {
    // Kept until the program ends: these are the system's own fonts, and only the pages that are used take memory.
    static OPEN: Mutex<Vec<(PathBuf, &'static [u8])>> = Mutex::new(Vec::new());
    let mut open = OPEN.lock().unwrap();
    if let Some(x) = open.iter().find(|x| x.0 == p) { return Some(x.1); }
    let map = unsafe { memmap2::Mmap::map(&std::fs::File::open(p).ok()?).ok()? };
    let data: &'static [u8] = Box::leak(Box::new(map)); open.push((p.into(), data)); Some(data)
}
#[cfg(target_os = "linux")]
fn candidates(want: &str) -> Vec<PathBuf> {
    let out = std::process::Command::new("fc-match").args(["-s", "-f", "%{file}\n", want]).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
    out.lines().take(6).map(Into::into).collect()
}
#[cfg(target_os = "linux")]
fn comic() -> Vec<PathBuf> { ["/usr/share/fonts/truetype/msttcorefonts/Comic_Sans_MS_Bold.ttf", "/usr/share/fonts/truetype/msttcorefonts/comicbd.ttf"].map(Into::into).into() }
#[cfg(windows)]
fn dir(l: &[&str]) -> Vec<PathBuf> { let d = PathBuf::from(std::env::var_os("SystemRoot").unwrap_or("C:\\Windows".into())).join("Fonts"); l.iter().map(|n| d.join(n)).collect() }
#[cfg(windows)]
fn comic() -> Vec<PathBuf> { dir(&["comicbd.ttf", "segoeprb.ttf"]) }
#[cfg(target_os = "macos")]
fn comic() -> Vec<PathBuf> { vec!["/System/Library/Fonts/Supplemental/Comic Sans MS Bold.ttf".into()] }

pub fn emoji() -> Option<Found> {
    #[cfg(target_os = "linux")] let l = candidates("emoji:lang=und-zsye");
    #[cfg(windows)] let l = dir(&["seguiemj.ttf"]);
    #[cfg(target_os = "macos")] let l = vec![PathBuf::from("/System/Library/Fonts/Apple Color Emoji.ttc")];
    l.iter().find_map(|p| open(p)).map(|d| (d, 0))
}
/// A system font that has this letter, and comes nearest to this weight.
pub fn covering(c: char, weight: u16) -> Option<Found> {
    #[cfg(target_os = "linux")] let l = candidates(&format!(":weight={}:charset={:x}", if weight > 600 { 200 } else { 80 }, c as u32));
    #[cfg(windows)] let l = dir(&["malgunbd.ttf", "malgun.ttf", "YuGothB.ttc", "meiryob.ttc", "msyhbd.ttc", "msjhbd.ttc", "LeelaUIb.ttf", "NirmalaB.ttf", "Nirmala.ttc", "segoeuib.ttf", "arialbd.ttf", "seguisym.ttf"]); #[cfg(windows)] let l = if weight > 600 { l } else { [dir(&["malgun.ttf", "YuGothM.ttc", "meiryo.ttc", "msyh.ttc", "msjh.ttc", "LeelawUI.ttf", "segoeui.ttf"]), l].concat() };
    #[cfg(target_os = "macos")] let l: Vec<PathBuf> = ["AppleSDGothicNeo.ttc", "ヒラギノ角ゴシック W6.ttc", "Hiragino Sans GB.ttc", "Supplemental/Arial Unicode.ttf", "Thonburi.ttc", "GeezaPro.ttc", "Apple Symbols.ttf"].iter().map(|n| PathBuf::from("/System/Library/Fonts").join(n)).collect();
    for p in l {
        let Some(d) = open(&p) else { continue };
        // Collections hold one font per weight; the one nearest to this one is wanted.
        let best = (0..ttf_parser::fonts_in_collection(d).unwrap_or(1)).filter_map(|i| Some((i, Face::parse(d, i).ok()?))).filter(|(_, f)| f.glyph_index(c).is_some()).min_by_key(|(_, f)| f.weight().to_number().abs_diff(weight));
        if let Some((i, _)) = best { return Some((d, i)); }
    }
    None
}

pub struct Pen(pub PathBuilder, pub Transform);
impl Pen { fn at(&self, x: f32, y: f32) -> (f32, f32) { let mut p = tiny_skia::Point::from_xy(x, y); self.1.map_point(&mut p); (p.x, p.y) } }
impl OutlineBuilder for Pen {
    fn move_to(&mut self, x: f32, y: f32) { let p = self.at(x, y); self.0.move_to(p.0, p.1); }
    fn line_to(&mut self, x: f32, y: f32) { let p = self.at(x, y); self.0.line_to(p.0, p.1); }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) { let (p, q) = (self.at(a, b), self.at(x, y)); self.0.quad_to(p.0, p.1, q.0, q.1); }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) { let (p, q, r) = (self.at(a, b), self.at(c, d), self.at(x, y)); self.0.cubic_to(p.0, p.1, q.0, q.1, r.0, r.1); }
    fn close(&mut self) { self.0.close(); }
}
/// One glyph, y up.
pub fn glyph(f: &Face, id: GlyphId, t: Transform) -> Option<Path> { let mut p = Pen(PathBuilder::new(), t); f.outline_glyph(id, &mut p); p.0.finish() }

/// A word as one shape, y up, centred on 0, 0. The last few are kept, because the same word is drawn for a second at a time.
pub fn word(s: &str, size: f32) -> Option<Path> {
    static KEPT: Mutex<Vec<(String, u32, Option<Path>)>> = Mutex::new(Vec::new());
    let mut kept = KEPT.lock().unwrap();
    if let Some(k) = kept.iter().find(|k| k.0 == s && k.1 == size.to_bits()) { return k.2.clone(); }
    let p = write(s, size); if kept.len() > 4 { kept.remove(0); }
    kept.push((s.into(), size.to_bits(), p.clone())); p
}
fn write(s: &str, size: f32) -> Option<Path> {
    let (own, i) = comic().iter().find_map(|p| open(p)).map_or((BOLD, 0), |d| (d, 0)); let mut face = Face::parse(own, i).ok()?;
    if let Some((d, i)) = s.chars().find(|&c| face.glyph_index(c).is_none()).and_then(|c| covering(c, 700)) { face = Face::parse(d, i).ok()?; }
    let k = size / face.units_per_em() as f32; let (mut b, mut x, mut before) = (PathBuilder::new(), 0.0, None);
    for g in s.chars().map(|c| face.glyph_index(c).unwrap_or_default()) {
        if let (Some(a), Some(t)) = (before, face.tables().kern) { x += t.subtables.into_iter().filter(|t| t.horizontal && !t.variable).find_map(|t| t.glyphs_kerning(a, g)).unwrap_or(0) as f32 * k; }
        if let Some(p) = glyph(&face, g, Transform::from_row(k, 0.0, 0.0, k, x, 0.0)) { b.push_path(&p); }
        x += face.glyph_hor_advance(g).unwrap_or(0) as f32 * k; before = Some(g);
    }
    let p = b.finish()?; let r = p.compute_tight_bounds()?;
    p.transform(Transform::from_translate(-(r.left() + r.right()) / 2.0, -(r.top() + r.bottom()) / 2.0))
}
