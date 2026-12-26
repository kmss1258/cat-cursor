//! Presses everything in the real window with the real pointer, and checks that the live cat answers.
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use egui::Id;

use crate::app::{App, Door, Say};
use crate::os::{self, Hands};
use crate::overlay::{Link, Wish};
use crate::pose::{Act, Act::*};
use crate::selftest::Log;
use crate::style::{BUILTINS, Rgb, Style};

fn nap(ms: u64) { std::thread::sleep(Duration::from_millis(ms)); }
/// The test has a thread of its own, so the program can go on; this asks it for something.
fn ask<R: Send + 'static>(d: &Door, f: impl FnOnce(&mut App) -> R + Send + 'static) -> R {
    let (to, from) = std::sync::mpsc::channel(); _ = d.send_event(Say::Ask(Box::new(move |a| _ = to.send(f(a))))); from.recv_timeout(Duration::from_secs(20)).expect("the program does not answer")
}
struct Test<'a> { door: Door, hand: Hands, dir: &'a Path, link: Arc<Link> }
impl Test<'_> {
    fn go(&self, x: f32, y: f32) { let p = ask(&self.door, move |a| a.win.as_ref().map_or((0, 0), |w| w.spot(x, y))); self.hand.go(p.0, p.1); }
    fn click(&self, x: f32, y: f32, b: u32) { self.go(x, y); nap(60); self.hand.press(b, true); nap(60); self.hand.press(b, false); nap(60); }
    fn drag(&self, (x, y): (f32, f32), (tx, ty): (f32, f32)) { self.go(x, y); nap(60); self.hand.press(1, true); nap(30); for i in 1..=12 { let k = i as f32 / 12.0; self.go(x + (tx - x) * k, y + (ty - y) * k); nap(16); } nap(60); self.hand.press(1, false); nap(100); }
    fn shot(&self, n: &str) { nap(700); _ = self.hand.screen().save_png(self.dir.join(format!("ui-{n}.png"))); }
    fn select(&self, id: &'static str) { ask(&self.door, move |a| a.model.select(id)); }
    fn saw(&self, a: Act, ms: u64) -> bool { let t = Instant::now(); while t.elapsed().as_millis() < ms as u128 { if self.link.seen().doing == a { return true; } nap(5); } false }
}
pub fn window(door: Door, dir: &str) {
    let dir = Path::new(dir); std::fs::create_dir_all(dir).unwrap(); nap(1500); let link = ask(&door, |a| { a.model.set.sounds = false; a.model.select("midnight"); a.cat.link.clone() }); let t = Test { door: door.clone(), hand: Hands::new(), dir, link }; let mut l = Log::new(); let d = &door;
    let current = || ask(d, |a| a.model.current().clone()); let errors = || std::fs::read_to_string(crate::model::folder().join("errors.txt")).unwrap_or_default();
    for (i, x) in [(1, 635.0), (2, 730.0), (3, 820.0), (0, 540.0)] { t.click(x, 28.0, 1); nap(700); let now = ask(d, |a| a.tab); l.check(format!("tab {i} opens"), now == i, now); t.shot(&format!("tab{i}")); }
    t.click(797.0, 780.0, 1); nap(300); let s = current(); l.check("next cat", s.id == "marmalade", &s.id); t.select("midnight");
    for (n, x, y, act) in [("left", 224.0, 680.0, LeftPaw), ("right", 367.0, 680.0, RightPaw), ("middle", 511.0, 680.0, BothPaws), ("load", 797.0, 680.0, Loading), ("scroll", 80.0, 780.0, Roll), ("volume", 224.0, 780.0, Meow), ("gently", 367.0, 780.0, Purr), ("hard", 511.0, 780.0, Fall), ("rest", 654.0, 780.0, Sleep)] {
        t.click(x, y, 1); let ok = t.saw(act, 5000); if matches!(n, "load" | "hard" | "volume") { t.shot(n); } l.check(format!("{n} shows {}", act.label()), ok, ""); nap(if n == "load" { 3500 } else { 2200 }); t.go(300.0 + x / 10.0, 300.0); nap(700);
    }
    t.drag((834.0, 87.0), (234.0, 207.0)); t.click(234.0, 207.0, 1); nap(40); t.click(234.0, 207.0, 1); nap(400); let at = ask(d, |a| a.win.as_ref().map(|w| (w.desk.panes.len(), w.desk.docs[0].x))); l.check("a file opens", at.is_some_and(|p| p.0 == 1 && (p.1 - 234.0).abs() < 3.0), format!("{at:?}"));
    t.click(234.0, 207.0, 3); t.shot("menu"); t.click(20.0, 600.0, 1); nap(300); ask(d, |a| if let Some(w) = &mut a.win { w.desk.open(0, true); w.desk.pick(0); w.desk.renaming = Some((0, "meow.txt".into())); }); t.shot("desk"); ask(d, |a| if let Some(w) = &mut a.win { w.desk.done(); });
    t.drag((650.0, 480.0), (500.0, 200.0)); nap(300); l.check("the yarn goes out", t.link.seen().yarn, ""); t.shot("yarn"); t.link.wish(Wish::ToggleYarn);
    t.click(635.0, 28.0, 1); nap(400); t.click(650.0, 410.0, 1); t.shot("frames"); t.click(730.0, 28.0, 1); nap(300); t.click(685.0, 804.0, 1); t.click(360.0, 620.0, 1); t.click(271.0, 749.0, 1); nap(700); t.click(413.0, 694.0, 1); t.shot("bones"); t.drag((420.0, 747.0), (700.0, 747.0)); t.shot("slider");
    t.click(820.0, 28.0, 1); nap(400); t.select("voltpaw"); t.click(150.0, 460.0, 1); t.shot("hero"); t.select("fibi"); t.shot("chibi"); t.select("frog"); t.shot("emoji");
    let pet = Style::surprise(); let id = pet.id.clone(); ask(d, move |a| { a.model.select("fox"); a.model.edit(|x| x.fur = Rgb(0x3366FF)); a.model.edit(|x| x.name = "Blue".into()); a.model.add(pet); }); t.shot("own"); let own = ask(d, |a| (a.model.custom.len(), a.model.custom[0].name.clone(), a.model.current().id.clone())); l.check("own styles appear", own == (2, "Blue".into(), id), format!("{own:?}"));
    t.select("fox"); nap(300); t.click(780.0, 160.0, 1); nap(200); for _ in 0..3 { t.hand.key(); nap(150); } let focus = ask(d, |a| a.win.as_ref().is_some_and(|w| w.ctx.memory(|m| m.has_focus(Id::unique(("write", "Name")))))); let s = current(); l.check("typing a name keeps going", s.name.matches('a').count() >= 3 && focus, format!("{} {focus}", s.name));
    ask(d, |a| if let Some(w) = &mut a.win { w.side(1); }); t.shot("cursor"); for s in BUILTINS.iter() { t.select(&s.id); nap(30); } nap(500);
    for i in 0..4 { ask(d, move |a| { a.tab = i; if let Some(w) = &mut a.win { w.go(i); } }); t.go(5.0, 860.0); nap(2500); let (c, w) = (os::cpu_time(), Instant::now()); nap(3000); l.check(format!("cost of tab {i}"), true, format!("{:.0}% of one core, {} MB", (os::cpu_time() - c) / w.elapsed().as_secs_f64() * 100.0, os::memory())); }
    ask(d, |a| a.close()); nap(800); l.check("closes", ask(d, |a| a.win.is_none()), format!("{} MB", os::memory())); _ = d.send_event(Say::Open(None)); nap(500); l.check("opens again after closing", ask(d, |a| a.win.is_some()), "");
    _ = d.send_event(Say::Flip); nap(500); let off = t.link.seen(); _ = d.send_event(Say::Flip); nap(800); l.check("turns off and on", errors().is_empty() && off.feet.x == 0.0 && t.link.seen().feet.x != 0.0, errors());
    print!("{}", l.text); let code = l.end(&dir.join("window.txt").to_string_lossy()); CODE.store(code, std::sync::atomic::Ordering::Relaxed); _ = d.send_event(Say::Quit);
}
pub static CODE: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(1);
