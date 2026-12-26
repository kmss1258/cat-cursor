//! Customize: the big preview, the list of styles and their settings.
use std::sync::Arc;

use egui::containers::Popup;
use egui::{Align, ComboBox, CursorIcon, Id, Layout, Rect, ScrollArea, Sense, TextEdit, Ui, UiBuilder, pos2, vec2};

use crate::maths::{p2, wrap_angle};
use crate::pose::{Act, Act::*, Animator};
use crate::powers::{Deed, Painter, Powers};
use crate::screens::Here;
use crate::style::{Accessory, Animal, Pattern, Power, Rgb, Style, word};
use crate::ui::*;

const ACTS: [Act; 17] = [Idle, Walk, Run, Sit, Loading, Lie, Sleep, Wake, LeftPaw, RightPaw, BothPaws, Drag, Fall, Purr, Stretch, Meow, Roll];
pub struct Studio { anim: Animator, powers: Powers, brush: Painter, act: Act, cue: Option<Act>, bones: bool, pub side: usize, shown: String, strip: Option<f32>, login: bool, cards: Vec<Arc<Style>> }
impl Studio {
    pub fn new() -> Studio { Studio { anim: Animator::default(), powers: Powers::default(), brush: Painter::default(), act: Idle, cue: None, bones: false, side: 0, shown: String::new(), strip: None, login: crate::os::at_login(), cards: vec![] } }
    pub fn show(&mut self, b: &mut Board, h: &mut Here) {
        let style = h.model.current().clone(); let sticker = style.animal == Animal::Picture; if switch(b.ui, Rect::from_min_size(b.at(788.0, 62.0), vec2(72.0, 24.0)), "Cat cursor", h.model.set.enabled) { h.model.set.enabled = !h.model.set.enabled; h.model.touch(); }
        self.stage(b, &style); if b.pill(542.0, 408.0, 1.0, "Show bones", &SMALL, self.bones, !sticker).0.clicked() { self.bones = !self.bones; } b.text(440.0, 408.0, 1.0, "Drag to turn", 11.0, 500, INK);
        self.moves(b, h);
        if let Some(i) = b.tabs(710.0, 110.0, 0.5, &["Style", "Cursor"], &Look { high: 28.0, pad: 40.0, size: 12.5, ..TAB }, self.side) { self.side = i; }
        let r = b.rect(710.0, 393.0, 300.0, 520.0); b.paint().rect_filled(r, 14, CARD); let mut ui = b.ui.new_child(UiBuilder::new().id_salt(("form", self.side)).max_rect(r.shrink2(vec2(0.0, 6.0)))); ui.shrink_clip_rect(r.shrink2(vec2(0.0, 1.0)));
        ScrollArea::vertical().id_salt(self.side).auto_shrink(false).show(&mut ui, |ui| { egui::Frame::NONE.inner_margin(egui::Margin { left: 14, right: 14, top: 8, bottom: 14 }).show(ui, |ui| if self.side == 0 { looks(ui, h) } else { habits(ui, h, &mut self.login) }); });
        self.gallery(b, h);
    }
    /// The big preview. Drag it to turn the character.
    fn stage(&mut self, b: &mut Board, s: &Style) {
        b.oval(281.0, 333.0, 300.0, 126.0, black(0.055)); let r = b.rect(281.0, 239.0, 436.0, 400.0); let q = b.ui.interact(r, Id::unique("stage"), Sense::drag()).on_hover_and_drag_cursor(CursorIcon::ResizeHorizontal); let a = &mut self.anim;
        if q.dragged() { a.heading = wrap_angle(a.heading + q.drag_delta().x * 0.014); }
        let dt = b.art.dt.clamp(0.001, 0.05); b.art.again(1.0 / 60.0); a.biped = s.is_chibi(); a.gait = if self.act == Run { 2.7 } else { 1.5 }; if a.finished() { a.replay(self.act); } a.step(dt);
        // The preview runs on the spot, so its trail is carried backwards instead. In canvas units; drawing scales them.
        let (g, v) = (a.heading as f64, if a.act == Run { 420.0 } else { 0.0 }); self.powers.step(dt as f64, s, Deed { feet: p2(120.0, 58.0), k: 1.0, act: a.act, cue: self.cue.take(), paw: p2(120.0 + g.cos() * 33.0, 58.0 + g.sin() * 14.0), drift: p2(-g.cos() * v, -g.sin() * v * 0.42), quiet: false });
        let (l, brush) = (if self.powers.is_empty() { vec![] } else { self.powers.sparks(s, 1.0) }, &mut self.brush); b.live(r, &self.anim, s, self.bones, (!l.is_empty()).then_some(|p: &mut tiny_skia::Pixmap, k: f32| { let h = p.height() as f64 / k as f64; brush.draw(p, &l, 0.0, h, k) }));
    }
    /// Rows that wrap, each one centred.
    fn moves(&mut self, b: &mut Board, h: &Here) {
        let w = ACTS.map(|a| b.pill_width(a.label(), &SMALL, a == self.act)); let (mut i, mut y) = (0, 449.0);
        while i < ACTS.len() {
            let (mut n, mut x) = (i, 0.0); while n < ACTS.len() && (n == i || x + w[n] <= 522.0) { x += w[n] + 6.0; n += 1; } let mut at = 281.0 - (x - 6.0) / 2.0;
            for k in i..n { let a = ACTS[k]; if b.pill_in(b.rect(at + w[k] / 2.0, y, w[k], 28.0), a.label(), &SMALL, a == self.act, true).clicked() { self.act = a; self.cue = Some(a); self.anim.replay(a); h.model.sound(a); } at += w[k] + 6.0; } i = n; y += 34.0;
        }
    }
    fn gallery(&mut self, b: &mut Board, h: &mut Here) {
        b.text(20.0, 682.0, 0.0, "Styles", 13.0, 700, BLACK); let now = h.model.current().clone(); let mut x = 860.0;
        if !now.is_builtin() {
            let (q, w) = b.pill(x, 682.0, 1.0, "Delete", &SMALL, false, true); x -= w + 8.0;
            Popup::menu(&q).show(|ui| { ui.set_max_width(330.0); ui.add_space(4.0); ui.label(format!("Delete “{}”? You can't get it back.", now.name)); if ui.button("Delete style").clicked() { h.model.remove(&now.id); ui.close(); } ui.add_space(2.0); });
        }
        let (q, w) = b.pill(x, 682.0, 1.0, "Copy this style", &SMALL, false, true); if q.clicked() { h.model.duplicate(); } x -= w + 8.0; if b.pill(x, 682.0, 1.0, "Surprise me", &SMALL, false, true).0.clicked() { h.model.add(Style::surprise()); }
        // Shared copies, so a card only has to compare a pointer to know that its picture is still right.
        let now = h.model.current().clone(); let all: Vec<&Style> = h.model.custom.iter().rev().chain(crate::style::BUILTINS.iter()).collect(); self.cards.resize_with(all.len(), || now.clone()); for (c, s) in self.cards.iter_mut().zip(all) { if **c != *s { *c = Arc::new(s.clone()); } }
        if self.shown != now.id { self.shown = now.id.clone(); let i = self.cards.iter().position(|s| s.id == now.id).unwrap_or(0); self.strip = Some((20.0 + i as f32 * 94.0 + 43.0 - 440.0).max(0.0)); }
        let r = b.rect(440.0, 776.0, SIDE, 136.0); let mut ui = b.ui.new_child(UiBuilder::new().id_salt("strip").max_rect(r)); let mut area = ScrollArea::horizontal().id_salt("strip").auto_shrink(false); if let Some(x) = self.strip.take() { area = area.horizontal_scroll_offset(x); }
        let (cards, art) = (&self.cards, &mut *b.art); let mut hit = None;
        area.show(&mut ui, |ui| {
            let (all, _) = ui.allocate_exact_size(vec2(32.0 + 94.0 * cards.len() as f32, 126.0), Sense::hover()); let clip = ui.clip_rect(); let mut b = Board { zero: all.min, ui, art };
            for (i, s) in cards.iter().enumerate() {
                let c = b.rect(63.0 + 94.0 * i as f32, 50.0, 86.0, 100.0); if !clip.intersects(c) { continue; } let on = s.id == now.id; b.paint().rect_filled(c, 12, if on { hex(0xE7D299) } else { CARD });
                let key = { use std::hash::{Hash, Hasher}; let mut h = std::hash::DefaultHasher::new(); s.id.hash(&mut h); h.finish() }; b.picture(Rect::from_center_size(c.center_top() + vec2(0.0, 42.0), vec2(72.0, 72.0)), Place::Portrait(key), s, 72.0 / 142.0);
                let g = wrapped(b.paint(), &s.name, font(11.0, if on { 700 } else { 400 }), BLACK, 78.0, 1, Align::LEFT); b.paint().galley(pos2(c.center().x - g.size().x / 2.0, c.top() + 87.0 - g.size().y / 2.0), g, BLACK);
                if b.button(c, Id::unique(("style", key)), &s.name, &Look { off: CLEAR, over: black(0.04), on: CLEAR, ..BIG }, on, true, |_, _| {}).clicked() { hit = Some(s.id.clone()); }
            }
        });
        if let Some(id) = hit { h.model.select(&id); }
    }
}

fn title(ui: &mut Ui, t: &str) { ui.add_space(8.0); ui.label(egui::RichText::new(t).font(font(12.0, 700))); }
fn note(ui: &mut Ui, t: &str) { ui.label(egui::RichText::new(t).font(font(11.5, 500)).color(INK)); }
/// The name on the left; what `f` adds fills the rest, or stands at the right edge.
fn row<R>(ui: &mut Ui, t: &str, right: bool, f: impl FnOnce(&mut Ui) -> R) -> R {
    ui.allocate_ui_with_layout(vec2(ui.available_width(), 26.0), Layout::left_to_right(Align::Center), |ui| { ui.label(t); if right { ui.with_layout(Layout::right_to_left(Align::Center), f).inner } else { f(ui) } }).inner
}
fn colour(ui: &mut Ui, t: &str, c: &mut Rgb) { row(ui, t, true, |ui| { ui.spacing_mut().interact_size = vec2(56.0, 24.0); let mut v = c.bytes(); if ui.color_edit_button_srgb(&mut v).changed() { *c = Rgb::of(v); } }); }
fn slide(ui: &mut Ui, t: &str, left: f32, v: &mut f32, lo: f32, hi: f32, enabled: bool) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 25.0), Sense::hover()); ui.painter().text(r.left_center(), egui::Align2::LEFT_CENTER, t, font(12.5, 500), BLACK); let bar = Rect::from_min_max(pos2(r.left() + left, r.top()), r.max);
    if let Some(k) = slider(ui, bar, Id::unique(("slide", t)), t, (*v - lo) / (hi - lo), 0.02, true, enabled) { *v = lo + (hi - lo) * k; }
}
fn choose<T: Copy + PartialEq>(ui: &mut Ui, t: &str, all: &[T], label: fn(T) -> &'static str, v: &mut T) { row(ui, t, true, |ui| ComboBox::from_id_salt(t).width(160.0).height(330.0).selected_text(label(*v)).show_ui(ui, |ui| { ui.spacing_mut().item_spacing.y = 2.0; for &x in all { ui.selectable_value(v, x, label(x)); } })); }
fn write(ui: &mut Ui, t: &str, v: &mut String, most: usize) -> bool { row(ui, t, false, |ui| ui.add(TextEdit::singleline(v).id(Id::unique(("write", t))).char_limit(most).margin(vec2(8.0, 6.0)).desired_width(f32::INFINITY)).changed()) }

fn looks(ui: &mut Ui, h: &mut Here) {
    let old = h.model.current().clone(); let mut s = (*old).clone(); write(ui, "Name", &mut s.name, 40); if s.is_builtin() { note(ui, "Change anything to start your own copy."); }
    choose(ui, "Character", Animal::ALL, Animal::label, &mut s.animal);
    if s.animal != old.animal { if s.word == word(old.animal) { s.word = word(s.animal).into(); } if s.animal == Animal::Fox { s.fluff = 2.4; } else if old.animal == Animal::Fox { s.fluff = 1.0; } }
    if s.animal == Animal::Picture {
        if write(ui, "Emoji", &mut s.emoji, 40) { s.emoji = last_symbol(&s.emoji).into(); s.image_file = None; } note(ui, if cfg!(windows) { "Windows + . opens the emoji list." } else if cfg!(target_os = "macos") { "Control + Command + Space opens the emoji list." } else { "Ctrl + . opens the emoji list." });
        if ui.button("Use my own picture…").clicked() { _ = h.door.send_event(crate::app::Say::Pick); }
    } else if s.is_chibi() {
        title(ui, "Colours"); colour(ui, "Hair", &mut s.fur); colour(ui, "Dress", &mut s.fur2); colour(ui, "Sash", &mut s.accessory_color); colour(ui, "Skin", &mut s.inner); colour(ui, "Eyes", &mut s.eye); colour(ui, "Pupils", &mut s.pupil);
        title(ui, "Shape"); slide(ui, "Eye size", 94.0, &mut s.eye_size, 0.6, 1.4, true); slide(ui, "Body", 94.0, &mut s.chub, 0.8, 1.35, true); slide(ui, "Head", 94.0, &mut s.head, 0.8, 1.25, true); slide(ui, "Hat", 94.0, &mut s.ears, 0.5, 1.5, true); slide(ui, "Hair length", 94.0, &mut s.tail, 0.4, 1.3, true);
        title(ui, "Extras"); choose(ui, "Power", Power::ALL, Power::label, &mut s.hero);
    } else {
        title(ui, "Coat"); choose(ui, "Pattern", Pattern::ALL, Pattern::label, &mut s.pattern); colour(ui, "Main colour", &mut s.fur); if s.pattern != Pattern::Solid || s.animal == Animal::Bear { colour(ui, "Second colour", &mut s.fur2); } colour(ui, "Inside of ears", &mut s.inner);
        title(ui, "Face"); colour(ui, "Eyes", &mut s.eye); colour(ui, "Pupils", &mut s.pupil); slide(ui, "Eye size", 94.0, &mut s.eye_size, 0.6, 1.4, true); slide(ui, "Pupil size", 94.0, &mut s.pupil_size, 0.3, 0.95, true); if matches!(s.animal, Animal::Cat | Animal::Bunny | Animal::Bear) { check(ui, "Nose", &mut s.nose, true); }
        title(ui, "Shape"); slide(ui, "Body", 94.0, &mut s.chub, 0.8, 1.35, true); slide(ui, "Head", 94.0, &mut s.head, 0.8, 1.25, true); slide(ui, "Ears", 94.0, &mut s.ears, 0.5, 1.5, true); slide(ui, "Tail", 94.0, &mut s.tail, 0.4, 1.3, true); if !matches!(s.animal, Animal::Bunny | Animal::Bear) { slide(ui, "Tail fluff", 94.0, &mut s.fluff, 0.8, 3.0, true); }
        title(ui, "Extras"); choose(ui, "Wearing", Accessory::ALL, Accessory::label, &mut s.accessory); if s.accessory != Accessory::None || matches!(s.pattern, Pattern::Suit | Pattern::Hood) { colour(ui, "Its colour", &mut s.accessory_color); } choose(ui, "Power", Power::ALL, Power::label, &mut s.hero);
    }
    title(ui, "Sticker"); colour(ui, "Edge colour", &mut s.outline); slide(ui, "Edge width", 94.0, &mut s.outline_width, 0.0, 2.0, true); write(ui, "Says", &mut s.word, 10); colour(ui, if s.hero == Power::None { "Hearts and stars" } else { "Power colour" }, &mut s.accent);
    if s != *old { h.model.edit(|x| *x = s); }
}
/// The last thing in the field, so typing a second emoji replaces the first. Families and flags are several characters that belong together.
pub fn last_symbol(s: &str) -> &str {
    let join = |c: char| matches!(c, '\u{FE0E}' | '\u{FE0F}' | '\u{20E3}' | '\u{1F3FB}'..='\u{1F3FF}' | '\u{E0020}'..='\u{E007F}'); let flag = |c: char| ('\u{1F1E6}'..='\u{1F1FF}').contains(&c); let l: Vec<(usize, char)> = s.char_indices().collect(); let mut i = l.len();
    while i > 0 {
        i -= 1; let c = l[i].1; if i == 0 { break; } let before = l[i - 1].1;
        if join(c) || before == '\u{200D}' { continue; } if c == '\u{200D}' { continue; } if flag(c) && l[..i].iter().rev().take_while(|x| flag(x.1)).count() % 2 == 1 { i -= 1; } break;
    }
    l.get(i).map_or("", |x| &s[x.0..])
}

fn habits(ui: &mut Ui, h: &mut Here, login: &mut bool) {
    let old = h.model.set; let mut s = old; let line = |ui: &mut Ui| { ui.add_space(4.0); let r = ui.available_rect_before_wrap(); ui.painter().hline(r.x_range(), r.top(), egui::Stroke::new(1.0, black(0.1))); ui.add_space(5.0); };
    let (mut size, mut alpha, mut loud) = (s.size as f32, s.opacity as f32, s.volume as f32); slide(ui, "Size", 70.0, &mut size, 36.0, 150.0, true); slide(ui, "Opacity", 70.0, &mut alpha, 0.3, 1.0, true); line(ui);
    check(ui, "Hide the normal arrow", &mut s.hide_pointer, true); let can = s.hide_pointer; check(ui, "Show a dot where you click", &mut s.show_dot, can); check(ui, "Step aside while I type", &mut s.hide_typing, true); check(ui, "Nap when I'm away", &mut s.naps, true); line(ui);
    check(ui, "Sound effects", &mut s.sounds, true); slide(ui, "Volume", 70.0, &mut loud, 0.05, 1.0, s.sounds); line(ui); let was = *login; check(ui, "Open when I log in", login, true);
    if *login != was { if let Err(e) = crate::os::set_at_login(*login) { crate::tell(format!("That could not be changed: {e}")); *login = was; } } line(ui);
    title(ui, "What it reacts to"); note(ui, "Click: taps with a paw\nDrag: pulls with both paws\nScroll: rolls up\nVolume keys: talks\nGentle shake: purrs\nHard shake: gets dizzy\nA busy pointer: waits with you\nLeft alone: sits, then sleeps");
    note(ui, if cfg!(target_os = "macos") { "Control + Option + Command + C turns the cat on or off from anywhere." } else { "Ctrl + Alt + Shift + C turns the cat on or off from anywhere." });
    // A slider that was not moved must not round what is stored.
    if size != old.size as f32 { s.size = size as f64; } if alpha != old.opacity as f32 { s.opacity = alpha as f64; } if loud != old.volume as f32 { s.volume = loud as f64; }
    if s != old { h.model.set = s; h.model.touch(); if s.volume != old.volume || s.sounds != old.sounds { h.model.sound(Meow); } }
}
