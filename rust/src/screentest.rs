//! The checks behind --screentest: the real overlay on the real screen, first with a scripted pointer, then with simulated mouse input.
use std::collections::HashSet;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::Instant;
#[cfg(not(target_os = "macos"))] use std::{thread::{ThreadId, sleep}, time::Duration};

use crate::follower::Mouse;
use crate::maths::*;
use crate::model::Model;
use crate::os::{self, Hands};
use crate::overlay::{Cat, Link, NOBODY, Test, Wish};
use crate::pose::{Act, Act::*};
use crate::selftest::Log;

type Seen = Arc<Mutex<HashSet<Act>>>;
fn cat(m: &Model, test: Test) -> Cat { Cat::new(Link { now: m.shared(), wishes: Default::default(), seen: NOBODY.into(), test: Some(test).into(), changed: Box::new(|| {}) }) }

pub fn screen(dir: &str) -> i32 {
    let dir = Path::new(dir); std::fs::create_dir_all(dir).unwrap(); let mut l = Log::new(); let hand = Hands::new(); let shot = |n: &str| _ = hand.screen().save_png(dir.join(n)); hand.go(hand.w / 2, hand.h / 2); let k = if cfg!(target_os = "macos") { 2.0 } else { 1.0 }; let (cx, cy) = (hand.w as f64 / 2.0 / k, -hand.h as f64 / 2.0 / k);
    let seen: Seen = Default::default(); let frames = Arc::new(AtomicU32::new(0)); let over = Arc::new(AtomicBool::new(false)); let errors = crate::model::folder().join("errors.txt"); let failed = || std::fs::read_to_string(&errors).unwrap_or_default();
    let mut model = Model::new(); model.set.sounds = false; model.select("voltpaw");
    let (s, end) = (seen.clone(), over.clone()); let script = Box::new(move |t: f64| {
        let has = |a| s.lock().unwrap().contains(&a); let mut m = Mouse { p: p2(cx, cy), ..Default::default() };
        if t < 1.5 { m.p = p2(cx + 300.0 * (t * 3.0).cos(), cy + 160.0 * (t * 3.0).sin()); } else if t < 3.0 { m.left_clicks = (t > 2.2 && !has(LeftPaw)) as u32; } else if t < 4.0 { m.scroll = 5.0; }
        else if t < 5.5 { m.volume = (t > 4.4 && !has(Meow)).then_some(0.8); } else if t < 7.0 { m.p = p2(cx + 160.0 * (t * 25.0).sin(), cy); } else if t > 10.0 { end.store(true, Relaxed); return None; }
        Some(m)
    });
    let (s, n, to, mut next) = (seen.clone(), frames.clone(), dir.to_path_buf(), 0.0); let watch = Box::new(move |t: f64, p: &dyn Fn() -> tiny_skia::Pixmap, f: &crate::follower::Follower| { n.fetch_add(1, Relaxed); s.lock().unwrap().insert(f.anim.act); if t > next { next = t + 0.5; _ = p().save_png(to.join(format!("frame{:02}.png", (t * 2.0) as u32 + 1))); } });
    let w = Instant::now(); let mut c = cat(&model, Test { script: Some(script), watch }); c.start(); c.pause(1.2); shot("trail.png"); c.pause(3.6); shot("screen.png"); while !over.load(Relaxed) && w.elapsed().as_secs() < 30 { c.pause(0.1); } let n = frames.load(Relaxed); c.stop();
    l.check("the cat runs on screen", n > 50 && over.load(Relaxed) && failed().is_empty(), format!("{n} frames in {:.1} s", w.elapsed().as_secs_f64())); for a in [Run, LeftPaw, Roll, Meow, Fall] { l.check(format!("shows {}", a.label()), seen.lock().unwrap().contains(&a), ""); }

    // Real input, sent through the system itself
    model.set.size = 40.0; model.select("marmalade"); let arrow = hand.pointer(); seen.lock().unwrap().clear(); let eyes = || { let s = seen.clone(); Test { script: None, watch: Box::new(move |_, _, f| { s.lock().unwrap().insert(f.anim.act); }) } }; let saw = |a| seen.lock().unwrap().contains(&a);
    let mut c = cat(&model, eyes()); c.start(); c.pause(1.5); l.check("the arrow turns into a dot", hand.pointer() != arrow && hand.dotted(), "");
    for i in 0..40 { hand.go((hand.w as f64 * (0.3 + i as f64 * 0.01)) as i32, hand.h / 2); c.pause(0.015); } c.pause(0.9); let at = hand.at(); l.check("simulated mouse moves the pointer", (at.0 as f64 - 0.69 * hand.w as f64).abs() < 5.0, at.0); l.check("follows the real pointer", saw(Run) || saw(Walk), "");
    let q = c.link.seen(); l.check("stands at the real pointer", (q.feet.x - at.0 as f64 / q.scale).hypot(q.feet.y + at.1 as f64 / q.scale) < 45.0, format!("{:?} pointer {at:?}", q.feet)); shot("live.png");
    for (b, n, a) in [(1, "left", LeftPaw), (3, "right", RightPaw), (2, "middle", BothPaws)] { hand.press(b, true); c.pause(0.06); hand.press(b, false); c.pause(0.7); l.check(format!("hears a {n} click"), saw(a), ""); }
    for _ in 0..6 { hand.scroll(); c.pause(0.06); } c.pause(0.3); l.check("hears scrolling", saw(Roll), "");
    c.pause(0.9); for _ in 0..6 { hand.key(); c.pause(0.08); } c.pause(0.4); l.check("steps aside while typing", c.link.seen().hidden, ""); for i in 1..=5 { hand.go(at.0 - i, at.1); c.pause(0.1); } l.check("and comes back", !c.link.seen().hidden && hand.dotted(), "");
    c.link.wish(Wish::TossYarn); c.pause(0.5); l.check("throws the yarn", c.link.seen().yarn, ""); shot("yarn.png"); c.link.wish(Wish::ToggleYarn); c.pause(0.3); l.check("puts the yarn away", !c.link.seen().yarn, "");
    hand.go(200, 300); c.pause(0.3); hand.press(1, true); c.pause(0.1); c.link.wish(Wish::TakeYarn); c.pause(0.2); for i in 0..20 { hand.go(200 + i * 10, 300); c.pause(0.015); } c.pause(0.1); let held = c.link.seen(); hand.press(1, false); l.check("the yarn can be carried", held.yarn && (held.ball.x - 390.0).abs() < 30.0 * held.scale, format!("{:?}", held.ball)); c.link.wish(Wish::ToggleYarn);
    for (side, way) in [("up", -1), ("down", 1)] {
        hand.go(600, 400 - way * 150); c.pause(0.9); hand.press(1, true); c.pause(0.1); c.link.wish(Wish::TakeYarn); c.pause(0.2); for i in 0..40 { hand.go(600, 400 - way * 150 + way * i * 6); c.pause(0.015); }
        l.check(if way < 0 { "the cat hides the yarn on the way up" } else { "the yarn is in front on the way down" }, c.link.seen().behind == (way < 0), ""); shot(&format!("yarn-{side}.png")); hand.press(1, false); c.pause(0.1); c.link.wish(Wish::ToggleYarn); c.pause(0.2);
    }
    model.set.hide_pointer = false; model.touch(); c.pause(0.9); hand.go(500, 500); c.pause(0.9); shot("arrow.png"); if !cfg!(target_os = "linux") { l.check("shows the arrow when asked", hand.pointer() == arrow, ""); } model.set.hide_pointer = true; model.touch(); c.pause(0.5); c.stop();

    // Turned off and on while the graphics driver hangs: the old cat must be gone before the new one draws.
    #[cfg(not(target_os = "macos"))] {
        let who: Arc<Mutex<HashSet<ThreadId>>> = Default::default(); let mut h = cat(&model, Test { script: None, watch: Box::new(|_, _, _| sleep(Duration::from_millis(4500))) }); h.start(); h.pause(0.7); h.stop();
        let w = who.clone(); *h.link.test.lock().unwrap() = Some(Test { script: None, watch: Box::new(move |_, _, _| { w.lock().unwrap().insert(std::thread::current().id()); }) });
        h.start(); h.pause(2.5); let n = who.lock().unwrap().len(); l.check("one cat at a time", n == 1, n); h.stop();
    }

    // What it costs, resting and running
    let mut c = cat(&model, eyes()); c.start(); c.pause(0.5); let mut cost = |secs: f64, go: bool| { let (t, was) = (Instant::now(), os::cpu_time()); while t.elapsed().as_secs_f64() < secs { if go { let a = t.elapsed().as_secs_f64() * 3.0; hand.go(((cx + 300.0 * a.cos()) * k) as i32, ((-cy + 160.0 * a.sin()) * k) as i32); } c.pause(0.016); } (os::cpu_time() - was) / t.elapsed().as_secs_f64() * 100.0 };
    let run = cost(4.0, true); cost(2.0, false); let rest = cost(4.0, false); l.check("costs little", rest < 100.0, format!("running {run:.1}% of one core, resting {rest:.1}%, memory {} MB", os::memory())); c.stop(); c.pause(0.2);
    if !cfg!(target_os = "linux") { l.check("gives the arrow back", hand.pointer() == arrow, ""); } l.check("no errors", failed().is_empty(), failed());
    print!("{}", l.text); l.end(&dir.join("screen.txt").to_string_lossy())
}
