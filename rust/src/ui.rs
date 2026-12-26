//! Colours, letters, pictures and controls that every screen uses. Everything is laid out for 880 x 880 and stretched to the real window.
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use egui::epaint::{Mesh, PaintCallback, RectShape};
use egui::text::{LayoutJob, TextFormat, TextWrapping};
use egui::{Align, Align2, Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Galley, Id, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, TextureId, Ui, Vec2, WidgetInfo, Role, pos2, vec2};
use tiny_skia::Pixmap;

use crate::draw::Canvas;
use crate::effects::Say;
use crate::fonts::{self, BOLD, MEDIUM};
use crate::gpu::Gpu;
use crate::pose::{Act, Animator};
use crate::rig::{CANVAS_H, CANVAS_W};
use crate::shader::{Shot, shot};
use crate::still::{self, With};
use crate::style::{Animal, Style};

pub const SIDE: f32 = 880.0;
pub const fn hex(c: u32) -> Color32 { Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8) }
pub const GOLD: Color32 = hex(0xE5B437);
pub const PAGE: Color32 = hex(0xE9E9E8);
pub const CARD: Color32 = hex(0xF5F5F3);
pub const INK: Color32 = hex(0x555553);
pub const RAIL: Color32 = hex(0xDCDCDA);
pub const BLACK: Color32 = Color32::BLACK;
pub const WHITE: Color32 = Color32::WHITE;
pub const CLEAR: Color32 = Color32::TRANSPARENT;
pub const fn black(a: f32) -> Color32 { Color32::from_black_alpha((a * 255.0) as u8) }

/// Regular, medium and bold, told apart by their usual numbers.
pub fn font(size: f32, weight: u32) -> FontId { FontId::new(size, match weight { 700 => FontFamily::Name("bold".into()), 400 => FontFamily::Name("regular".into()), _ => FontFamily::Proportional }) }
/// Our letters, and the system's for everything ours cannot write.
#[derive(Default)]
pub struct Letters { asked: HashSet<char>, more: Vec<fonts::Found> }
impl Letters {
    pub fn new(ctx: &Context) -> Letters { let l = Letters::default(); l.set(ctx); ctx.add_glyph_rasterizer(crate::sticker::rasterizer()); l }
    pub fn learn<'a>(&mut self, ctx: &Context, texts: impl Iterator<Item = &'a str>) {
        let n = self.more.len();
        for c in texts.filter(|t| !t.is_ascii()).flat_map(str::chars).filter(|c| !c.is_ascii()) {
            if !self.asked.insert(c) || egui::has_emoji_presentation(c.encode_utf8(&mut [0; 4])) { continue; } let has = |f: &fonts::Found| ttf_parser::Face::parse(f.0, f.1).is_ok_and(|f| f.glyph_index(c).is_some());
            if has(&(MEDIUM, 0)) || self.more.iter().any(has) { continue; } if let Some(f) = fonts::covering(c, 500) { self.more.push(f); }
        }
        if self.more.len() != n { self.set(ctx); }
    }
    fn set(&self, ctx: &Context) {
        let mut f = FontDefinitions::empty(); let own = [("regular", include_bytes!("../assets/Figtree-Regular.ttf").as_slice()), ("medium", MEDIUM), ("bold", BOLD)];
        for (n, d) in own { f.font_data.insert(n.into(), Arc::new(FontData::from_static(d))); }
        let more: Vec<String> = self.more.iter().enumerate().map(|(i, (d, n))| { let k = format!("system {i}"); f.font_data.insert(k.clone(), Arc::new(FontData { index: *n, ..FontData::from_static(d) })); k }).collect();
        for (k, n) in [(FontFamily::Name("regular".into()), "regular"), (FontFamily::Proportional, "medium"), (FontFamily::Monospace, "medium"), (FontFamily::Name("bold".into()), "bold")] { f.families.insert(k, std::iter::once(n.to_string()).chain(more.iter().cloned()).collect()); }
        ctx.set_fonts(f);
    }
}
pub fn dress(ctx: &Context) {
    ctx.options_mut(|o| { o.zoom_with_keyboard = false; o.input_options.max_double_click_delay = 0.5; o.theme_preference = egui::ThemePreference::Light; });       // half a second between two clicks, like the systems
    ctx.style_mut_of(egui::Theme::Light, |s| {
        for (t, n) in [(egui::TextStyle::Body, 12.5), (egui::TextStyle::Button, 12.5), (egui::TextStyle::Small, 11.0), (egui::TextStyle::Heading, 16.5)] { s.text_styles.insert(t, font(n, 500)); }
        s.spacing.item_spacing = vec2(8.0, 9.0); s.spacing.button_padding = vec2(9.0, 5.0); s.spacing.menu_margin = 6.into(); s.spacing.interact_size = vec2(20.0, 26.0); s.spacing.scroll.floating_width = 3.0; s.spacing.scroll.bar_width = 6.0;
        s.interaction.selectable_labels = false; s.interaction.tooltip_delay = 0.6; s.always_scroll_the_only_direction = true; s.animation_time = 0.08;
        let v = &mut s.visuals; v.override_text_color = Some(BLACK); v.panel_fill = PAGE; v.window_fill = CARD; v.extreme_bg_color = WHITE; v.window_stroke = Stroke::new(0.7, black(0.14)); v.window_corner_radius = 8.into(); v.menu_corner_radius = 8.into(); v.popup_shadow.color = black(0.16);
        v.selection.bg_fill = hex(0xF0D48A); v.selection.stroke = Stroke::new(1.5, GOLD); v.disabled_alpha = 0.45; v.text_cursor.stroke = Stroke::new(1.2, BLACK);
        for (w, fill, edge) in [(&mut v.widgets.noninteractive, CARD, 0.12), (&mut v.widgets.inactive, WHITE, 0.3), (&mut v.widgets.hovered, WHITE, 0.55), (&mut v.widgets.active, RAIL, 0.55), (&mut v.widgets.open, WHITE, 0.55)] {
            w.bg_fill = fill; w.weak_bg_fill = fill; w.bg_stroke = Stroke::new(0.8, black(edge)); w.fg_stroke = Stroke::new(1.2, BLACK); w.corner_radius = 5.into(); w.expansion = 0.0;
        }
    });
}

/// The graphics card knows our pictures by odd numbers and egui's by even ones.
pub fn card(id: u64) -> u64 { id * 2 + 1 }
/// Which picture of a character it is. A place keeps its old picture until the new one is there.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Place { Move(Act, u16, u16), Next, Portrait(u64), Logo, Ball }
struct Pic { style: Arc<Style>, scale: f32, size: Vec2, id: u64, used: u64 }
/// Pictures and moving characters on their way to the graphics card.
pub struct Art { pics: HashMap<Place, Pic>, want: Vec<(Place, Arc<Style>, f32)>, fresh: Vec<(u64, Pixmap)>, next: u64, pass: u64,
    /// Seconds since the picture before, for whatever moves.
    pub dt: f32,
    /// Seconds until the next picture is needed.
    pub pace: f64 }
/// What the drawing loop has to do for a cat in the middle of everything else.
pub struct Live(pub Shot);
impl Default for Art { fn default() -> Art { Art { pics: HashMap::new(), want: vec![], fresh: vec![], next: 100, pass: 0, dt: 0.0, pace: f64::INFINITY } } }
impl Art {
    pub fn begin(&mut self) { self.pace = f64::INFINITY; self.pass += 1; self.want.clear(); self.fresh.clear(); }
    pub fn again(&mut self, secs: f64) { self.pace = self.pace.min(secs); }
    /// Before the window is drawn.
    pub fn upload(&mut self, gpu: &mut Gpu) { for (id, p) in self.fresh.drain(..) { gpu.texture(card(id), p.width() as i32, p.height() as i32, None, p.data()); } }
    /// After it: a few of the missing pictures, so that the window never waits for them.
    pub fn work(&mut self, gpu: &mut Gpu) {
        let t = std::time::Instant::now(); let mut done = 0; let want = std::mem::take(&mut self.want); let n = want.len();
        for (place, style, k) in want {
            let p = match place {
                Place::Move(a, n, _) => still::clip_frame(gpu, &style, a, n as f64, k), Place::Next => still::clip_frame(gpu, &style, Act::Idle, 0.0, k), Place::Logo => still::logo(gpu, &style, k as u32),
                Place::Portrait(_) => { let [x, y, s] = if style.animal == Animal::Picture { [52.0, 40.0, 136.0] } else { [52.0, 38.0, 142.0] }; still::image(gpu, &style, Act::Idle, 0.0, -2.2, k * 142.0 / s, &With { cut: [x, y, s, s], ..Default::default() }) }
                Place::Ball => { let n = (64.0 * k).ceil(); let mut p = Pixmap::new(n as u32, n as u32).unwrap(); crate::overlay::ball(&mut Canvas::new(&mut p, k, 0.0, 0.0), 0.0); p }
            };
            let id = self.pics.get(&place).map_or_else(|| { self.next += 1; self.next }, |p| p.id); gpu.texture(card(id), p.width() as i32, p.height() as i32, None, p.data());
            self.pics.insert(place, Pic { style, scale: k, size: vec2(p.width() as f32, p.height() as f32), id, used: self.pass }); done += 1; if t.elapsed().as_millis() > 10 { break; }
        }
        if done > 0 { self.again(0.0); } else if n > 0 { self.again(0.1); }
        if self.pics.len() > 160 { let now = self.pass; self.pics.retain(|_, p| p.used == now || { gpu.drop_texture(card(p.id)); false }); }
    }
    fn picture(&mut self, place: Place, s: &Arc<Style>, k: f32) -> Option<(TextureId, Vec2)> {
        let pic = self.pics.get_mut(&place); if pic.as_ref().is_none_or(|p| p.scale != k || !Arc::ptr_eq(&p.style, s) && *p.style != **s) && !self.want.iter().any(|w| w.0 == place) { let at = if place == Place::Logo { 0 } else { self.want.len() }; self.want.insert(at, (place, s.clone(), k)); }
        pic.map(|p| { p.used = self.pass; (TextureId::User(p.id), p.size / p.scale) })
    }
}

/// How a button looks: its height, the room beside the letters, their size, and its colour off, under the pointer and on.
#[derive(Clone, Copy)]
pub struct Look { pub high: f32, pub pad: f32, pub size: f32, pub off: Color32, pub over: Color32, pub on: Color32 }
pub const BIG: Look = Look { high: 50.0, pad: 20.0, size: 16.5, off: CARD, over: WHITE, on: GOLD };
pub const SMALL: Look = Look { high: 28.0, pad: 12.0, size: 12.0, ..BIG };
pub const TAB: Look = Look { high: 32.0, pad: 12.5, size: 13.0, off: CLEAR, over: black(0.05), on: CARD };

/// Places things by a point of the design: their centre, or their left (0) or right (1) edge.
pub struct Board<'a> { pub ui: &'a mut Ui, pub art: &'a mut Art, pub zero: Pos2 }
impl Board<'_> {
    pub fn at(&self, x: f32, y: f32) -> Pos2 { self.zero + vec2(x, y) }
    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> Rect { Rect::from_center_size(self.at(x, y), vec2(w, h)) }
    pub fn paint(&self) -> &Painter { self.ui.painter() }
    pub fn fill(&self, x: f32, y: f32, w: f32, h: f32, r: f32, c: Color32) { self.paint().rect_filled(self.rect(x, y, w, h), CornerRadius::same(r as u8), c); }
    pub fn oval(&self, x: f32, y: f32, w: f32, h: f32, c: Color32) { self.paint().add(Shape::ellipse_filled(self.at(x, y), vec2(w / 2.0, h / 2.0), c)); }
    pub fn wide(&self, t: &str, size: f32, weight: u32) -> f32 { self.paint().layout_no_wrap(t.into(), font(size, weight), BLACK).size().x }
    pub fn text(&self, x: f32, y: f32, anchor: f32, t: &str, size: f32, weight: u32, c: Color32) { let g = self.paint().layout_no_wrap(t.into(), font(size, weight), c); let at = self.at(x, y) - vec2(g.size().x * anchor, g.size().y / 2.0); self.paint().galley(at, g, c); }

    /// Where a character stands when its feet are on (x, y).
    pub fn feet(&self, x: f32, y: f32, s: f32) -> Rect { self.rect(x, y - 52.0 * s, CANVAS_W * s, CANVAS_H * s) }
    /// A still picture: made twice as large and laid on whole pixels, so that every pixel is the average of four.
    pub fn picture(&mut self, r: Rect, place: Place, s: &Arc<Style>, k: f32) {
        if !self.ui.is_rect_visible(r) { return; } let ppp = self.ui.pixels_per_point(); let k = 2.0 * k * if place == Place::Logo { 1.0 } else { ppp };
        if let Some((id, size)) = self.art.picture(place, s, k) { let r = Rect::from_min_size(((r.min.to_vec2() * ppp).round() / ppp).to_pos2(), size * k / (2.0 * ppp)); self.paint().image(id, r, Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), WHITE); }
    }
    pub fn moment(&mut self, x: f32, y: f32, s: f32, style: &Arc<Style>, a: Act, n: usize) { self.picture(self.feet(x, y, s), Place::Move(a, n as u16, (s * 100.0) as u16), style, s); }
    /// A moving character, drawn straight into the window. `behind` paints on the picture that goes under it.
    pub fn live(&mut self, r: Rect, a: &Animator, s: &Style, bones: bool, behind: Option<impl FnOnce(&mut Pixmap, f32)>) {
        let ppp = self.ui.pixels_per_point(); let (min, max) = ((r.min.to_vec2() * ppp).round(), (r.max.to_vec2() * ppp).round()); let area = [min.x as i32, min.y as i32, (max.x - min.x) as i32, (max.y - min.y) as i32]; let scale = area[2] as f32 / CANVAS_W;
        if area[2] < 4 { return; } let page = || Pixmap::new(area[2] as u32, area[3] as u32).unwrap();
        let mut f = still::frame(&a.cel, s, a.heading + a.spin(), 1.0, bones); let prims = std::mem::take(&mut f.prims);
        if let Some(b) = behind { let mut p = page(); b(&mut p, scale); self.flat(1, r, p); }
        if s.animal != Animal::Picture { if let Some(q) = shot(crate::rig::Frame { prims, u: f.u, ..Default::default() }, area, scale, 0.0, 0.0, 1.0) { self.paint().add(Shape::Callback(PaintCallback { rect: r, callback: Arc::new(Live(q)) })); } }
        if still::has_extras(&a.cel, s, bones) { let mut p = page(); still::extras(&mut Canvas::new(&mut p, scale, 0.0, 0.0), &a.cel, &f, s, Say { heading: a.heading, loudness: a.loudness }, bones); self.flat(2, r, p); }
    }
    fn flat(&mut self, id: u64, r: Rect, p: Pixmap) { self.art.fresh.push((id, p)); self.paint().image(TextureId::User(id), r, Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), WHITE); }

    /// A rounded button; `draw` gets its middle.
    pub fn button(&mut self, r: Rect, id: Id, name: &str, k: &Look, on: bool, enabled: bool, draw: impl FnOnce(&Painter, Pos2)) -> Response {
        let q = self.ui.interact(r, id, if enabled { Sense::click() } else { Sense::hover() }); q.widget_info(|| WidgetInfo::selected(Role::Button, enabled, on, name)); let (down, over) = (q.is_pointer_button_down_on() && enabled, q.hovered() && enabled); let round = CornerRadius::same((r.height() / 2.0).min(120.0) as u8);
        let mut p = self.paint().clone(); if !enabled { p.multiply_opacity(0.45); }
        let c = if down && k.over != CLEAR { if on && k.on == GOLD { GOLD.gamma_multiply(0.8) } else { RAIL } } else if on { k.on } else if over { k.over } else { k.off }; p.rect_filled(r, round, c); if q.has_focus() { p.rect_stroke(r, round, Stroke::new(2.0, BLACK), StrokeKind::Inside); }
        draw(&p, r.center()); q
    }
    pub fn pill_width(&self, t: &str, k: &Look, on: bool) -> f32 { self.wide(t, k.size, if on { 700 } else { 500 }) + 2.0 * k.pad }
    pub fn pill_in(&mut self, r: Rect, t: &str, k: &Look, on: bool, enabled: bool) -> Response {
        self.button(r, Id::unique(("pill", t)), t, k, on, enabled, |p, m| { p.text(m, Align2::CENTER_CENTER, t, font(k.size, if on { 700 } else { 500 }), BLACK); })
    }
    /// As wide as its words. Returns where it ended, for the next one beside it.
    pub fn pill(&mut self, x: f32, y: f32, anchor: f32, t: &str, k: &Look, on: bool, enabled: bool) -> (Response, f32) {
        let w = self.pill_width(t, k, on); let r = self.rect(x + w * (0.5 - anchor), y, w, k.high); (self.pill_in(r, t, k, on, enabled), w)
    }
    /// Tabs on a rail, right-aligned at x or centred on it. Returns the one that was pressed.
    pub fn tabs(&mut self, x: f32, y: f32, anchor: f32, names: &[&str], k: &Look, now: usize) -> Option<usize> {
        let w: Vec<f32> = names.iter().enumerate().map(|(i, t)| self.pill_width(t, k, i == now)).collect(); let all: f32 = w.iter().sum::<f32>() + 5.0; let mut at = x - all * anchor; self.fill(at + all / 2.0, y, all, k.high + 5.0, k.high / 2.0 + 2.5, RAIL); at += 2.5; let mut hit = None;
        for (i, t) in names.iter().enumerate() { let r = self.rect(at + w[i] / 2.0, y, w[i], k.high); if self.pill_in(r, t, k, i == now, true).clicked() { hit = Some(i); } at += w[i]; }
        hit
    }
}

/// Small drawings made of lines, in units of the design around a middle.
pub fn strokes(p: &Painter, m: Pos2, l: &[&[(f32, f32)]], w: f32) { for l in l { p.add(Shape::line(l.iter().map(|q| m + vec2(q.0, q.1)).collect(), Stroke::new(w, BLACK))); for q in [l[0], l[l.len() - 1]] { p.circle_filled(m + vec2(q.0, q.1), w / 2.0, BLACK); } } }
pub fn shape(p: &Painter, m: Pos2, l: &[(f32, f32)], c: Color32) { p.add(Shape::convex_polygon(l.iter().map(|q| m + vec2(q.0, q.1)).collect(), c, Stroke::NONE)); }
/// Letters that wrap, at most this many lines.
pub fn wrapped(p: &Painter, t: &str, f: FontId, c: Color32, wide: f32, rows: usize, halign: Align) -> Arc<Galley> {
    p.layout_job(LayoutJob { halign, wrap: TextWrapping { max_width: wide, max_rows: rows, ..Default::default() }, ..LayoutJob::single_section(t.into(), TextFormat::simple(f, c)) })
}

/// A slider for 0..1. The thin one is gold up to its handle. Returns the new place while it is moved.
pub fn slider(ui: &mut Ui, r: Rect, id: Id, name: &str, v: f32, step: f32, thin: bool, enabled: bool) -> Option<f32> {
    let q = ui.interact(r, id, if enabled { Sense::click_and_drag() } else { Sense::hover() }).on_hover_cursor(if thin { egui::CursorIcon::Default } else { egui::CursorIcon::PointingHand }); q.widget_info(|| WidgetInfo::slider(enabled, v as f64, name)); let k = if thin { 10.0 } else { 13.0 }; let (m, long) = (r.center().y, r.width() - 2.0 * k); let mut to = None;
    if enabled && q.is_pointer_button_down_on() { if let Some(p) = q.interact_pointer_pos() { to = Some(((p.x - r.left() - k) / long).clamp(0.0, 1.0)); } if ui.input(|i| i.pointer.primary_pressed()) { q.request_focus(); } }
    if q.has_focus() { ui.memory_mut(|m| m.set_focus_lock_filter(id, egui::EventFilter { horizontal_arrows: true, ..Default::default() })); let n = ui.input(|i| i.num_presses(egui::Key::ArrowRight) as f32 - i.num_presses(egui::Key::ArrowLeft) as f32); if n != 0.0 { to = Some((v + n * step).clamp(0.0, 1.0)); } }
    let x = r.left() + k + long * to.unwrap_or(v); let p = ui.painter(); let line = |a: f32, b: f32, h: f32, c| { p.rect_filled(Rect::from_min_max(pos2(a, m - h / 2.0), pos2(b, m + h / 2.0)), CornerRadius::same((h / 2.0) as u8), c); }; let c = if enabled { GOLD } else { hex(0xBDBDBB) };
    if thin { line(r.left(), r.right(), 2.0, hex(if enabled { 0x8A8A88 } else { 0xC8C8C6 })); line(r.left(), x, 2.0, c); p.circle_filled(pos2(x, m), if q.hovered() && enabled { 10.0 } else { 9.0 }, c); } else { line(r.left(), r.right(), 6.5, hex(0xCFCFCE)); p.circle_filled(pos2(x, m), 13.0, CARD); p.circle_filled(pos2(x, m), 9.5, BLACK); }
    if q.has_focus() && ui.input(|i| i.pointer.latest_pos().is_none_or(|p| !r.contains(p))) { ui.painter().circle_stroke(pos2(x, m), k + 1.0, Stroke::new(1.5, BLACK)); }
    to.filter(|t| *t != v)
}
/// The switch that turns the cat on and off.
pub fn switch(ui: &mut Ui, r: Rect, name: &str, on: bool) -> bool {
    let q = ui.interact(r, Id::unique(("switch", name)), Sense::click()); q.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, on, name)); let p = ui.painter(); let b = Rect::from_min_size(pos2(r.left(), r.center().y - 10.0), vec2(40.0, 20.0));
    p.rect_filled(b, 10, if on { GOLD } else { hex(0xBDBDBB) }); p.circle_filled(pos2(if on { b.right() - 10.0 } else { b.left() + 10.0 }, b.center().y), 6.0, WHITE); if q.has_focus() { p.rect_stroke(b.expand(2.0), 12, Stroke::new(1.5, BLACK), StrokeKind::Inside); }
    p.text(pos2(b.right() + 12.0, b.center().y), Align2::LEFT_CENTER, if on { "On" } else { "Off" }, font(13.0, 500), BLACK); q.clicked()
}
pub fn check(ui: &mut Ui, name: &str, on: &mut bool, enabled: bool) {
    let (r, q) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), if enabled { Sense::click() } else { Sense::hover() }); q.widget_info(|| WidgetInfo::selected(Role::CheckBox, enabled, *on, name)); if q.clicked() { *on = !*on; }
    let mut p = ui.painter().clone(); if !enabled { p.multiply_opacity(0.45); } let b = Rect::from_min_size(r.min + vec2(0.0, 2.0), vec2(20.0, 20.0)); let edge = if q.has_focus() { Stroke::new(2.0, BLACK) } else { Stroke::new(1.0, black(0.55)) };
    if *on { p.rect_filled(b, 3, GOLD); strokes_in(&p, b.center(), &[(-4.5, 0.2), (-1.3, 3.4), (4.8, -3.2)], WHITE); if q.has_focus() { p.rect_stroke(b, 3, edge, StrokeKind::Inside); } } else { p.rect(b, 3, if q.hovered() { WHITE } else { CLEAR }, edge, StrokeKind::Inside); }
    p.text(b.right_center() + vec2(8.0, 0.0), Align2::LEFT_CENTER, name, font(12.5, 500), BLACK);
}
fn strokes_in(p: &Painter, m: Pos2, l: &[(f32, f32)], c: Color32) { p.add(Shape::line(l.iter().map(|q| m + vec2(q.0, q.1)).collect(), Stroke::new(1.6, c))); }
/// A slice of an oval, from the top and clockwise.
pub fn slice(p: &Painter, m: Pos2, r: Vec2, part: f32, c: Color32) {
    let mut s = Mesh::default(); let n = (part * 64.0).ceil() as u32; s.colored_vertex(m, c); for i in 0..=n { let a = part * i as f32 / n.max(1) as f32 * std::f32::consts::TAU; s.colored_vertex(m + vec2(r.x * a.sin(), -r.y * a.cos()), c); if i > 0 { s.add_triangle(0, i, i + 1); } } p.add(s);
}
/// A line of a menu. True when it was chosen.
pub fn item(ui: &mut Ui, t: &str, enabled: bool) -> bool {
    let (r, q) = ui.allocate_exact_size(vec2(200.0, 26.0), if enabled { Sense::click() } else { Sense::hover() }); q.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, t)); if enabled && (q.hovered() || q.has_focus()) { ui.painter().rect_filled(r, 5, black(0.07)); }
    let mut p = ui.painter().clone(); if !enabled { p.multiply_opacity(0.4); } p.text(r.left_center() + vec2(8.0, 0.0), Align2::LEFT_CENTER, t, font(13.0, 500), BLACK); q.clicked()
}
/// Moves something that is held, at most to these edges.
pub fn drag(ui: &Ui, q: &Response, x: &mut f32, y: &mut f32, lo: (f32, f32), hi: (f32, f32)) {
    let Some(p) = q.interact_pointer_pos() else { return }; if q.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_pressed()) { ui.data_mut(|d| d.insert_temp(q.id, p - pos2(*x, *y))); }
    if q.dragged_by(egui::PointerButton::Primary) { if let Some(from) = ui.data(|d| d.get_temp::<Vec2>(q.id)) { let to = p - from; (*x, *y) = (to.x.clamp(lo.0, hi.0), to.y.clamp(lo.1, hi.1)); } }
}
pub fn rounded(r: Rect, k: f32, fill: Color32, edge: Stroke) -> RectShape { RectShape::new(r, CornerRadius::same(k as u8), fill, edge, StrokeKind::Inside) }
