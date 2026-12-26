//! The playground, the sprite sheet and the mechanism.
use std::sync::Arc;

use egui::text::{CCursor, CCursorRange};
use egui::{Align, Align2, CursorIcon, Id, Key, Painter, PointerButton, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, TextEdit, Ui, UiBuilder, pos2, vec2};

use crate::clip::{Clip, FACING, FINE, FLAT, QUIET, REEL};
use crate::desk::{Desk, TAGS};
use crate::maths::{PI, wrap_angle};
use crate::model::Model;
use crate::overlay::{LOAD_TIME, Link, Wish};
use crate::pose::{Act, Act::*, Animator};
use crate::style::{Animal, Style};
use crate::ui::*;

/// What a screen may read and change.
pub struct Here<'a> { pub model: &'a mut Model, pub link: &'a Link, pub desk: &'a mut Desk, pub door: &'a crate::app::Door }
const NONE: Option<fn(&mut tiny_skia::Pixmap, f32)> = None;

/// Plays one move frame by frame.
pub struct Player { act: Act, at: f64, playing: bool, bones: bool, speed: f64, heading: f32, anim: Animator }
impl Player {
    fn new(act: Act) -> Player { let mut anim = Animator::new(FACING, false); anim.loudness = QUIET; Player { act, at: 0.0, playing: true, bones: false, speed: 1.0, heading: FACING, anim } }
    fn set(&mut self, a: Act) { if self.act != a { self.act = a; self.at = 0.0; } }
    fn frame(&self) -> usize { (self.at + 0.001) as usize }
    fn show(&mut self, n: i32) { self.playing = false; self.at = n.rem_euclid(self.act.frames() as i32) as f64; }
    /// Draws the move where it is now, and asks for the next picture only when there is one.
    fn draw(&mut self, b: &mut Board, r: Rect, s: &Style) {
        let n = self.act.frames() as f64; let dt = b.art.dt as f64;
        if self.playing { let speed = self.speed * n / self.act.seconds() as f64; self.at = (self.at + dt * speed) % n; b.art.again((1.0 / speed / FINE as f64).max(1.0 / 60.0)); }
        self.anim.biped = s.is_chibi(); self.anim.heading = self.heading; self.anim.cel = *Clip::of(self.act, self.heading, s.is_chibi()).at(self.at); b.live(r, &self.anim, s, self.bones, NONE);
    }
}

const CELLS: [(&str, Act, usize); 11] = [("Move", Walk, 4), ("Left click", LeftPaw, 4), ("Right click", RightPaw, 4), ("Middle click", BothPaws, 5), ("Drag yarn", Drag, 3), ("Load", Loading, 3), ("Scroll", Roll, 1), ("Volume", Meow, 9), ("Shake gently", Purr, 1), ("Shake hard", Fall, 27), ("Rest", Sleep, 10)];
fn cell(a: Act) -> usize { match a { Idle | Walk | Run | Stretch | Wake => 0, Sit | Lie | Sleep => 10, _ => CELLS.iter().position(|c| c.1 == a).unwrap_or(0) } }
pub struct Play { player: Player, last: Option<Act>, since: f64 }
impl Play {
    pub fn new() -> Play { Play { player: Player::new(Walk), last: None, since: 0.0 } }
    pub fn show(&mut self, b: &mut Board, h: &mut Here) {
        let seen = h.link.seen(); let on = h.model.set.enabled; let now = on.then(|| cell(seen.doing)); let style = h.model.current().clone(); let clock = b.ui.input(|i| i.time);
        if self.last != Some(seen.doing) {
            self.last = Some(seen.doing); self.since = clock; self.player.set(if matches!(seen.doing, Idle | Run) { Walk } else { seen.doing }); self.player.heading = if seen.doing == Fall { FLAT } else { FACING };
        }
        let back = b.ui.interact(b.rect(440.0, 440.0, SIDE, SIDE), Id::unique("floor"), Sense::click()); if back.is_pointer_button_down_on() { h.desk.done(); }
        for i in 0..12 {
            let (x, y) = (80.0 + 143.6 * (i % 6) as f32, if i < 6 { 698.0 } else { 797.0 }); let mine = now == Some(i);
            if i < 11 {
                let (name, act, frame) = CELLS[i]; if b.button(b.rect(x, y - 18.0, 120.0, 92.0), Id::unique(name), name, &Look { off: CLEAR, over: CLEAR, on: CLEAR, ..BIG }, false, true, |_, _| {}).on_hover_text("Show what the cat does").clicked() { h.desk.done(); if act != Walk && on { h.link.wish(if act == Drag { Wish::TossYarn } else { Wish::Demo(act) }); } }
                if mine && i == 5 { let k = ((clock - self.since) / LOAD_TIME) as f32; b.oval(x, y - 3.0, 71.0, 24.0, if k < 1.0 { RAIL } else { GOLD }); if k < 1.0 { slice(b.paint(), b.at(x, y - 3.0), vec2(35.5, 12.0), k, GOLD); } } else if mine { b.oval(x, y - 3.0, 71.0, 24.0, GOLD); }
                if mine { self.player.draw(b, b.feet(x, y, 0.5), &style); } else { b.moment(x, y, 0.5, &style, act, frame); } b.text(x, y + 20.0, 0.5, name, 11.5, if mine { 700 } else { 500 }, if mine { BLACK } else { INK });
            } else {
                let next = style.next_cat(); if b.button(b.rect(x, y - 18.0, 120.0, 92.0), Id::unique("next"), "Next cat", &Look { off: CLEAR, over: CLEAR, on: CLEAR, ..BIG }, false, true, |_, _| {}).clicked() { h.model.select(&next.id); }
                b.picture(b.feet(x, y, 0.5), Place::Next, &Arc::new(next.clone()), 0.5); b.text(x, y + 20.0, 0.5, &next.name, 11.5, 500, INK);
            }
        }
        if !seen.yarn {      // the yarn while it is at home; picking it up hands it to the cat's own thread, so it can be thrown anywhere
            let r = b.rect(650.0, 480.0, 64.0, 64.0); let q = b.ui.interact(r, Id::unique("yarn"), Sense::click_and_drag()).on_hover_cursor(CursorIcon::PointingHand); b.picture(r, Place::Ball, &style, 1.0);
            if q.is_pointer_button_down_on() && b.ui.input(|i| i.pointer.primary_pressed()) { h.desk.done(); if on { h.link.wish(Wish::TakeYarn); } } q.on_hover_text("Drag the yarn. Right-click it on the desktop to put it back.");
        }
        if let Some(v) = seen.loud { volume(b, v); }
        for i in 0..h.desk.docs.len() { doc(b, h.desk, i); } for i in 0..h.desk.panes.len() { pane(b, h.desk, i); } h.desk.panes.retain(|p| !p.shut);
        if !on { if b.pill(440.0, 340.0, 0.5, "Turn the cat on", &BIG, true, true).0.clicked() { h.model.set.enabled = true; h.model.touch(); } }
        else if let Some(p) = b.ui.input(|i| i.pointer.latest_pos().filter(|_| i.pointer.has_pointer())).filter(|_| !b.ui.ctx().any_popup_open()) { badge(b, p + vec2(60.0, 62.0)); }
    }
}
fn volume(b: &mut Board, v: f32) {
    let r = b.rect(62.0, 367.0, 38.0, 280.0); let p = b.paint(); p.rect_filled(r, 19, CARD); let mut level = r; level.min.y = r.max.y - 280.0 * v; if v > 0.0 { p.with_clip_rect(level).rect_filled(r, 19, GOLD); }
    let m = pos2(r.center().x - 7.0, r.max.y - 25.0); shape(p, m, &[(0.0, 5.0), (3.0, 5.0), (7.5, 1.0), (7.5, 14.0), (3.0, 10.0), (0.0, 10.0)], BLACK);
    if v > 0.0 { let arc = |x: f32, h: f32| (0..=8).map(|i| { let t = i as f32 / 4.0 - 1.0; (x + 2.0 - 2.0 * t * t, 7.5 + h * t) }).collect::<Vec<_>>(); strokes(p, m, &[&arc(9.6, 2.6), &arc(12.0, 4.4)], 1.1); } else { strokes(p, m, &[&[(10.5, 5.5), (14.5, 9.5)], &[(14.5, 5.5), (10.5, 9.5)]], 1.4); }
}
/// The small mouse beside the pointer shows which button is down.
fn badge(b: &Board, m: Pos2) {
    let down = |k| b.ui.input(|i| i.pointer.button_down(k)); let p = b.ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Foreground, Id::unique("badge"))); let green = hex(0x3FD07A); let at = m - vec2(22.0, 23.5); let r = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(at + vec2(x, y), vec2(w, h)); let body = r(12.0, 10.0, 20.0, 27.0);
    p.rect_filled(r(0.0, 0.0, 44.0, 47.0), 20, hex(0x757575)); for (k, x) in [(PointerButton::Primary, 12.0), (PointerButton::Secondary, 22.0)] { if down(k) { p.with_clip_rect(r(x, 10.0, 10.0, 13.0)).rect_filled(body, 9, green); } }
    p.rect_stroke(body, 9, Stroke::new(2.0, WHITE), StrokeKind::Middle); p.rect(r(19.5, 13.0, 5.0, 8.5), 2, if down(PointerButton::Middle) { green } else { CLEAR }, Stroke::new(1.6, WHITE), StrokeKind::Middle); p.line_segment([at + vec2(22.0, 10.0), at + vec2(22.0, 13.0)], Stroke::new(1.6, WHITE));
}

/// A sheet of paper with a folded corner.
fn sheet(p: &Painter, at: Pos2) {
    const PAPER: [(f32, f32); 8] = [(0.0, 2.0), (2.0, 0.0), (29.0, 0.0), (40.0, 11.0), (40.0, 48.0), (38.0, 50.0), (2.0, 50.0), (0.0, 48.0)]; let k = 0.95; let to = |x: f32, y: f32| at + vec2(5.0 + x * k, 5.0 + y * k); let l = |d: f32| PAPER.iter().map(|q| to(q.0, q.1 + d)).collect::<Vec<_>>();
    p.add(Shape::convex_polygon(l(1.0), black(0.07), Stroke::new(1.9, black(0.05)))); p.add(Shape::convex_polygon(l(0.0), WHITE, Stroke::new(0.7, hex(0xD1D1D1)))); p.add(Shape::convex_polygon(vec![to(29.0, 0.0), to(40.0, 11.0), to(30.0, 11.0), to(29.0, 10.0)], hex(0xE6E6E6), Stroke::NONE));
    for (i, w) in [17.0, 25.0, 25.0, 20.0].iter().enumerate() { let y = 15.0 + i as f32 * 4.6; p.rect_filled(Rect::from_min_max(to(7.0, y), to(7.0 + w, y + 1.4)), 0, hex(0xCCCCCC)); } p.text(to(20.0, 41.0), Align2::CENTER_CENTER, "TXT", font(7.6, 500), hex(0x808080));
}
fn doc(b: &mut Board, desk: &mut Desk, i: usize) {
    let Some(d) = desk.docs.get(i).cloned() else { return }; let id = Id::unique(("doc", d.id)); let edit = desk.renaming.as_ref().is_some_and(|r| r.0 == d.id); let r = b.rect(d.x, d.y + 18.0, 80.0, 94.0);
    let q = b.ui.interact(r, id, Sense::click_and_drag()); q.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &d.name));
    if !edit {
        if q.is_pointer_button_down_on() && b.ui.input(|i| i.pointer.any_pressed()) { desk.pick(d.id); q.request_focus(); }
        if let Some(x) = desk.doc(d.id) { drag(b.ui, &q, &mut x.x, &mut x.y, (30.0, 85.0), (850.0, 840.0)); }
        if q.double_clicked() { desk.open(d.id, false); } if q.has_focus() { if b.ui.input(|i| i.key_pressed(Key::Enter)) { desk.open(d.id, false); } if b.ui.input(|i| i.key_pressed(Key::Delete)) { desk.trash(d.id); return; } }
        q.context_menu(|ui| menu(ui, desk, d.id));
    }
    let on = desk.picked == Some(d.id); let at = r.min; let p = b.ui.painter().clone(); if on { p.rect_filled(Rect::from_min_size(at + vec2(16.0, 0.0), vec2(48.0, 58.0)), 5, black(0.13)); } sheet(&p, at + vec2(16.0, 0.0));
    if edit {
        let e = Id::unique(("name", d.id)); let Some((_, name)) = &mut desk.renaming else { return }; let q = b.ui.put(Rect::from_center_size(at + vec2(40.0, 69.0), vec2(84.0, 20.0)), TextEdit::singleline(name).id(e).font(font(10.5, 500)).char_limit(40).align(Align2::CENTER_CENTER).margin(vec2(3.0, 2.0)));
        if b.ui.input(|i| i.key_pressed(Key::Escape)) { desk.done(); } else if q.lost_focus() { let n = name.trim().to_string(); desk.renaming = None; if let Some(x) = desk.doc(d.id).filter(|_| !n.is_empty()) { x.name = n; } } return;
    }
    let dot = if d.tag.is_some() { 10.0 } else { 0.0 }; let g = wrapped(&p, &d.name, font(10.5, 500), if on { WHITE } else { BLACK }, 66.0, 2, Align::Center); let m = at + vec2(40.0, if g.rows.len() > 1 { 74.0 } else { 67.0 }); let z = g.size(); let plate = Rect::from_center_size(m, vec2(z.x + 8.0 + dot, z.y + 2.0));
    if on { p.rect_filled(plate, 3, hex(0x1D63D1)); } if let Some(t) = d.tag { p.circle_filled(plate.left_center() + vec2(7.5, 0.0), 3.5, hex(TAGS[t].1)); } p.galley(pos2(plate.center().x + dot / 2.0, plate.top() + 1.0), g, BLACK);
}
fn menu(ui: &mut Ui, desk: &mut Desk, id: u32) {
    ui.spacing_mut().item_spacing.y = 0.0; ui.spacing_mut().button_padding.x = 8.0; ui.style_mut().text_styles.insert(egui::TextStyle::Button, font(13.0, 500)); let Some(d) = desk.doc(id).cloned() else { return }; let line = |ui: &mut Ui| { ui.add_space(3.0); ui.separator(); ui.add_space(3.0); };
    if item(ui, "Open", true) { desk.open(id, false); } ui.menu_button("Open With", |ui| { ui.spacing_mut().item_spacing.y = 0.0; if item(ui, "Text Editor (default)", true) { desk.open(id, false); } item(ui, "Other…", false); }); line(ui);
    if item(ui, "Move to Trash", true) { desk.trash(id); } line(ui); if item(ui, "Get Info", true) { desk.open(id, true); }
    if item(ui, "Rename", true) { let e = Id::unique(("name", id)); let mut s = TextEdit::load_state(ui.ctx(), e).unwrap_or_default(); s.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(0), CCursor::new(d.name.chars().count())))); s.store(ui.ctx(), e); ui.memory_mut(|m| m.request_focus(e)); desk.renaming = Some((id, d.name.clone())); }
    item(ui, &format!("Compress “{}”", d.name), false); if item(ui, "Duplicate", true) { desk.duplicate(id); } item(ui, "Make Alias", false); if item(ui, "Quick Look", true) { desk.open(id, false); } line(ui); if item(ui, "Copy", true) { ui.ctx().copy_text(d.text.clone()); } item(ui, "Share…", false); line(ui);
    ui.horizontal(|ui| { ui.spacing_mut().item_spacing.x = 0.0; ui.add_space(3.0); for (n, (name, c)) in TAGS.iter().enumerate() {
        let (r, q) = ui.allocate_exact_size(vec2(23.0, 22.0), Sense::click()); q.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, d.tag == Some(n), *name)); ui.painter().circle(r.center(), 6.5, hex(*c), if d.tag == Some(n) { Stroke::new(2.0, BLACK) } else { Stroke::NONE });
        if q.clicked() { if let Some(x) = desk.doc(id) { x.tag = if x.tag == Some(n) { None } else { Some(n) }; } }
    } });
    item(ui, "Tags…", false);
}
fn pane(b: &mut Board, desk: &mut Desk, i: usize) {
    let (doc, info, x, y) = { let p = &desk.panes[i]; (p.doc, p.info, p.x, p.y) }; let Some(d) = desk.doc(doc).cloned() else { return }; let id = Id::unique(("pane", doc, info)); let r = b.rect(x, y, if info { 245.0 } else { 257.0 }, if info { 122.0 } else { 168.0 });
    _ = b.ui.interact(r, id.with("body"), Sense::click()); let bar = Rect::from_min_size(r.min, vec2(r.width(), 22.0)); let held = b.ui.interact(bar, id.with("bar"), Sense::drag()); let p = &mut desk.panes[i]; drag(b.ui, &held, &mut p.x, &mut p.y, (20.0, 140.0), (860.0, 900.0));
    let shut = b.ui.interact(Rect::from_center_size(bar.min + vec2(13.0, 11.0), vec2(14.0, 14.0)), id.with("close"), Sense::click()); shut.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Close")); if shut.clicked() { p.shut = true; }
    let g = b.ui.painter().clone(); g.add(egui::epaint::Shadow { offset: [0, 9], blur: 24, spread: 0, color: black(0.22) }.as_shape(r, 7)); g.add(rounded(r, 7.0, if info { CARD } else { WHITE }, Stroke::NONE)); g.rect_filled(bar, egui::CornerRadius { nw: 7, ne: 7, sw: 0, se: 0 }, hex(0xF0F0F0)); g.hline(r.x_range(), bar.bottom(), Stroke::new(0.7, black(0.1)));
    for (n, c) in [0xF25056, 0xF6BE3F, 0x3DD04A].iter().enumerate() { g.circle_filled(bar.min + vec2(13.0 + 16.0 * n as f32, 11.0), 5.0, hex(*c)); } let t = wrapped(&g, &if info { format!("{} Info", d.name) } else { d.name.clone() }, font(10.0, 700), hex(0x404040), 150.0, 1, Align::LEFT); g.galley(bar.center() - t.size() / 2.0, t, BLACK);
    let inner = Rect::from_min_max(bar.left_bottom(), r.max);
    if info {
        let n = d.text.len(); let rows = [("Kind", "Plain Text Document".into()), ("Size", format!("{n} bytes ({} KB on disk)", n.div_ceil(4096).max(1) * 4)), ("Where", "Home · cat · Desktop".into()), ("Created", desk.born.clone()), ("Tags", d.tag.map_or("None", |t| TAGS[t].0).into())];
        for (n, (a, v)) in rows.into_iter().enumerate() { let at = inner.min + vec2(60.0, 16.0 + 15.6 * n as f32); g.text(at, Align2::RIGHT_CENTER, format!("{a}:"), font(9.3, 700), BLACK); g.text(at + vec2(5.0, 0.0), Align2::LEFT_CENTER, v, font(9.3, 500), BLACK); }
    } else {
        let mut ui = b.ui.new_child(UiBuilder::new().id_salt(id).max_rect(inner.shrink(1.0))); ui.shrink_clip_rect(inner); let mut t = d.text.clone();
        egui::ScrollArea::vertical().id_salt(id).show(&mut ui, |ui| if ui.add(TextEdit::multiline(&mut t).id(id.with("text")).frame(egui::Frame::NONE.inner_margin(egui::Margin::symmetric(8, 7))).font(font(10.5, 500)).desired_width(255.0).desired_rows(9)).changed() { if let Some(x) = desk.doc(doc) { x.text = t.clone(); } });
    }
    g.add(rounded(r, 7.0, CLEAR, Stroke::new(0.7, black(0.14))));
}

/// Every move at four moments, or one move at sixteen.
pub fn sprites(b: &mut Board, h: &Here, one: &mut Option<Act>) {
    let style = h.model.current().clone(); let clock = b.ui.input(|i| i.time); b.art.again(0.05); let part = |a: Act, n: usize| (clock / a.seconds() as f64 % 1.0 * n as f64) as usize;
    if let Some(a) = *one {
        b.text(18.0, 74.0, 0.0, a.label(), 16.5, 700, BLACK); if b.pill(867.0, 74.0, 1.0, "All animations", &Look { high: 38.0, pad: 15.2, size: 12.5, ..BIG }, false, true).0.clicked() { *one = None; }
        for n in 0..16 { let (x, y) = (118.0 + 213.0 * (n % 4) as f32, 260.0 + 191.0 * (n / 4) as f32); if part(a, 16) == n { b.oval(x, y - 6.0, 62.0 * 1.38, 21.0 * 1.38, GOLD); } b.moment(x, y, 0.86, &style, a, n * a.frames() / 16); }
        return;
    }
    for (i, &a) in REEL.iter().enumerate() {
        let (x, y) = (if i % 2 == 0 { 18.0 } else { 440.0 }, 59.0 + 101.5 * (i / 2) as f32); if b.button(b.rect(x + 211.0, y + 48.0, 422.0, 100.0), Id::unique(a.label()), a.label(), &Look { off: CLEAR, over: CLEAR, on: CLEAR, ..BIG }, false, true, |_, _| {}).hovered() { b.fill(x + 211.0, y + 48.0, 422.0, 100.0, 0.0, RAIL); }
        if b.ui.ctx().read_response(Id::unique(a.label())).is_some_and(|q| q.clicked()) { *one = Some(a); }
        let on = x + 47.0 + 106.0 * part(a, 4) as f32; b.oval(on, y + 77.0, 62.0 * 0.86, 21.0 * 0.86, GOLD);
    }
    for (i, &a) in REEL.iter().enumerate() { let (x, y) = (if i % 2 == 0 { 18.0 } else { 440.0 }, 59.0 + 101.5 * (i / 2) as f32); b.text(x + 11.0, y + 3.0, 0.0, a.label(), 11.5, 700, BLACK); for n in 0..4 { b.moment(x + 47.0 + 106.0 * n as f32, y + 81.0, 0.53, &style, a, n * a.frames() / 4 + a.frames() / 8); } }
}

pub struct Mech(Player);
impl Mech {
    pub fn new() -> Mech { Mech(Player::new(Walk)) }
    pub fn show(&mut self, b: &mut Board, h: &mut Here) {
        const ROWS: [&[Act]; 3] = [&[Idle, Walk, Run, Sit, Loading, Lie, Sleep], &[Wake, LeftPaw, RightPaw, BothPaws], &[Fall, Purr, Stretch, Meow, Roll]]; const GREY: egui::Color32 = hex(0xB8B8B8);
        const WAYS: [(i32, i32, &str); 8] = [(-1, -1, "Face away left"), (0, -1, "Face away"), (1, -1, "Face away right"), (-1, 0, "Face left"), (1, 0, "Face right"), (-1, 1, "Face front left"), (0, 1, "Face front"), (1, 1, "Face front right")];
        let p = &mut self.0; let style = h.model.current().clone(); let faces = |p: &Player, q: f32| wrap_angle(q - p.heading).abs() < 0.1; b.oval(440.0, 367.0, 337.0, 123.0, hex(0xDFDFDD));
        for i in 0..8 { let q = i as f32 * PI / 4.0; let on = faces(p, q); b.oval(440.0 + 151.7 * q.cos(), 367.0 - 56.5 * q.sin(), if on { 15.5 } else { 7.0 }, if on { 5.6 } else { 2.8 }, if on { GOLD } else { GREY }); }
        p.draw(b, b.feet(440.0, 367.0, 2.15), &style);
        for (n, row) in ROWS.iter().enumerate() {
            let w: Vec<f32> = row.iter().map(|a| b.pill_width(a.label(), &BIG, p.act == *a)).collect(); let more = (616.0 - w.iter().sum::<f32>() - 7.0 * (row.len() - 1) as f32) / row.len() as f32; let mut x = 132.0;
            for (a, w) in row.iter().zip(w) { let w = w + more; if b.pill_in(b.rect(x + w / 2.0, 502.1 + 58.4 * n as f32, w, 50.0), a.label(), &BIG, p.act == *a, true).clicked() { p.set(*a); p.playing = true; h.model.sound(*a); } x += w + 7.0; }
        }
        b.oval(214.0, 749.0, 9.5, 9.5, GREY);
        for (x, y, name) in WAYS {
            let q = (-y as f32).atan2(x as f32); let turn = (y as f32).atan2(x as f32); let to = move |a: f32, c: f32| (a * turn.cos() - c * turn.sin(), a * turn.sin() + c * turn.cos());
            if b.button(b.rect(214.0 + 57.0 * x as f32, 749.0 + 57.0 * y as f32, 50.0, 50.0), Id::unique(name), name, &BIG, faces(p, q), true, |g, m| strokes(g, m, &[&[to(-6.0, 0.0), to(6.0, 0.0)], &[to(1.0, -5.0), to(6.0, 0.0), to(1.0, 5.0)]], 2.0)).clicked() { p.heading = q; }
        }
        let r = |b: &Board, x: f32| b.rect(x, 693.5, 54.5, 50.0); let n = p.frame() as i32;
        if b.button(r(b, 351.0), Id::unique("back"), "Previous frame", &BIG, false, true, |g, m| strokes(g, m, &[&[(3.5, -7.0), (-3.5, 0.0), (3.5, 7.0)]], 2.3)).clicked() { p.show(n - 1); } if b.button(r(b, 474.5), Id::unique("on"), "Next frame", &BIG, false, true, |g, m| strokes(g, m, &[&[(-3.5, -7.0), (3.5, 0.0), (-3.5, 7.0)]], 2.3)).clicked() { p.show(n + 1); }
        let going = p.playing; if b.button(r(b, 413.0), Id::unique("play"), "Play or pause", &BIG, false, true, |g, m| if going { for x in [-6.0, 2.0] { g.rect_filled(Rect::from_min_size(m + vec2(x, -7.5), vec2(4.0, 15.0)), 0, BLACK); } } else { shape(g, m, &[(-6.5, -8.0), (6.5, 0.0), (-6.5, 8.0)], BLACK) }).clicked() { p.playing = !p.playing; }
        let all = p.act.frames(); b.text(517.0, 693.5, 0.0, &format!("Frame {} of {all}", p.frame() + 1), 16.5, 400, INK); let last = (all - 1).max(1) as f32;
        if let Some(v) = slider(b.ui, b.rect(536.0, 747.0, 424.0, 30.0), Id::unique("frame"), "Frame", p.frame() as f32 / last, 1.0 / last, false, true) { p.show((v * last).round() as i32); }
        let mut x = 324.0; for (v, t, w) in [(0.25, "0.25x", 75.0), (0.5, "0.5x", 65.0), (1.0, "1x", 49.0)] { if b.pill_in(b.rect(x + w / 2.0, 804.0, w, 50.0), t, &BIG, p.speed == v, true).clicked() { p.speed = v; } x += w + 7.0; }
        if b.pill(748.0, 804.0, 1.0, "Show bones", &Look { pad: 16.5, ..BIG }, p.bones, style.animal != Animal::Picture).0.clicked() { p.bones = !p.bones; }
    }
}
