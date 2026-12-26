//! The checks behind --logictest. They use a scripted mouse, so the real pointer never moves.
use std::collections::HashSet;
use std::time::Instant;

use serde_json::Value;

use crate::clip::{Clip, FACING, FINE, REEL};
use crate::desk::Desk;
use crate::follower::{Follower, Mouse};
use crate::gpu::Gpu;
use crate::maths::*;
use crate::model::Model;
use crate::pose::{Act, Act::*, Animator, EyeMode, Pose};
use crate::powers::{Deed, Powers};
use crate::rig::{self, Scene};
use crate::style::{Accessory, Animal, BUILTINS, Pattern, Power, Rgb, Style};
use crate::{sounds, still};

pub struct Log { pub text: String, pub ok: bool }
impl Log {
    pub fn new() -> Log { Log { text: String::new(), ok: true } }
    pub fn check(&mut self, n: impl std::fmt::Display, b: bool, note: impl std::fmt::Display) { self.text += &format!("{} {n}  {note}\n", if b { "PASS" } else { "FAIL" }); self.ok &= b; }
    /// Prints it or puts it in a file; the answer is the program's exit code.
    pub fn end(self, path: &str) -> i32 { if path == "-" { print!("{}", self.text); } else if let Err(e) = std::fs::write(path, &self.text) { eprintln!("{path}: {e}"); return 1; } !self.ok as i32 }
}

fn at(x: f64, y: f64) -> Mouse { Mouse { p: p2(x, y), ..Default::default() } }
fn here() -> Mouse { at(500.0, 500.0) }
fn go(secs: f64, f: &mut Follower, mut g: impl FnMut(f64, usize) -> Mouse) -> HashSet<Act> { (0..(secs * 60.0) as usize).map(|i| { f.step(1.0 / 60.0, &g(i as f64 / 60.0, i)); f.anim.act }).collect() }
fn fresh() -> Follower { let mut f = Follower::new(0.72); f.jump(p2(500.0, 500.0)); go(1.5, &mut f, |_, _| here()); f }
fn cues(secs: f64, mut g: impl FnMut(f64, usize) -> Mouse) -> Vec<Act> { let mut f = fresh(); (0..(secs * 60.0) as usize).filter_map(|i| { f.step(1.0 / 60.0, &g(i as f64 / 60.0, i)); f.cue }).collect() }
fn far(f: &Follower, a: f32) -> f32 { wrap_angle(f.anim.heading - a).abs() }

/// How long one picture takes, and how much processor time that costs. Opens no window.
pub fn bench(gpu: &mut Gpu) {
    println!("{}", gpu.name);
    for name in ["marmalade", "voltpaw", "fibi"] { for scale in [0.45, 0.72, 1.4, 2.8] {
        let s = Style::builtin(name).unwrap(); let mut a = Animator::new(-2.3, s.is_chibi()); a.gait = 1.6; a.play(Walk);
        for _ in 0..10 { still::live(gpu, &a, s, scale, &Default::default()); }
        let (w, c) = (Instant::now(), crate::os::cpu_time()); let mut n = 0.0;
        while w.elapsed().as_millis() < 1200 { a.step(1.0 / 60.0); still::live(gpu, &a, s, scale, &Default::default()); n += 1.0; }
        println!("{name:<10} x{scale:.2}  {:.2} ms a picture, {:.2} ms of processor time", w.elapsed().as_secs_f64() * 1000.0 / n, (crate::os::cpu_time() - c) * 1000.0 / n);
    } }
}

pub fn logic(path: &str) -> i32 {
    let mut l = Log::new(); mouse(&mut l); files(&mut l); clips(&mut l); heroes(&mut l); l.end(path)
}
fn mouse(l: &mut Log) {
    let f = fresh(); l.check("settles to idle", f.anim.act == Idle, f.anim.act.label());
    let paw = rig::project_ground(cos(f.anim.heading) * 33.0, sin(f.anim.heading) * 33.0);
    l.check("paws rest on the pointer", (f.pos.x + paw.x as f64 * 0.72 - 500.0).hypot(f.pos.y + paw.y as f64 * 0.72 - 501.0) < 2.0, "");
    for (n, x, y) in [("right", 900.0, 500.0), ("left", 100.0, 500.0), ("up", 500.0, 900.0), ("down", 500.0, 100.0)] {
        let mut f = fresh(); let r = go(0.6, &mut f, |_, _| at(x, y)); l.check(format!("runs {n}"), r.contains(&Run), ""); l.check(format!("catches up {n}"), (f.pos.x - x).hypot(f.pos.y - y) < 45.0, f.gap);
    }
    for (n, a) in [("right", 0.0), ("left", PI), ("up", PI / 2.0), ("down", -PI / 2.0)] { for v in [60.0, 150.0, 400.0] {
        let mut f = fresh(); go(1.0, &mut f, |t, _| at(500.0 + (a as f64).cos() * v * t, 500.0 + (a as f64).sin() * v * t)); l.check(format!("faces {n} when going {n} at {v}"), far(&f, a) < 0.3, f.anim.heading);
    } }
    let mut f = fresh(); let mut worst = 0.0f32;
    for i in 0..1200 {
        let t = i as f64 / 60.0; let mut m = at(500.0 + 380.0 * (t * 3.1).sin() * (t * 1.7).cos(), 500.0 + 300.0 * (t * 2.3).sin()); m.left_clicks = (i % 47 == 0) as u32; m.scroll = if i % 200 < 30 { 6.0 } else { 0.0 };
        let p = &f.anim.pose; for x in [p.head, p.hip, p.chest, p.fl] { worst = if x.len().is_nan() { 999.0 } else { worst.max(x.len()) }; } f.step(1.0 / 60.0, &m);
    }
    l.check("body holds together", worst < 95.0, worst);
    let mut f = fresh(); for _ in 0..40 { f.step(0.5, &Mouse { left_clicks: 1, ..at(900.0, 500.0) }); } l.check("survives a slow computer", f.anim.pose.head.len() < 95.0, "");
    let mut f = fresh(); l.check("slow move walks", go(1.0, &mut f, |t, _| at(500.0 + 90.0 * t, 500.0)).contains(&Walk), "");
    fn does(secs: f64, a: Act, c: fn(usize, &mut Mouse)) -> bool { go(secs, &mut fresh(), |_, i| { let mut m = here(); c(i, &mut m); m }).contains(&a) }
    let left = |i, m: &mut Mouse| m.left_clicks = (i == 2) as u32; let middle = |i, m: &mut Mouse| m.other_clicks = (i == 2) as u32;
    l.check("left click", does(0.1, LeftPaw, left), ""); l.check("right click", does(0.1, RightPaw, |i, m| m.right_clicks = (i == 2) as u32), ""); l.check("middle click", does(0.1, BothPaws, middle), "");
    let mut f = fresh(); let way = f.anim.heading; let mut turned = false;
    for i in 0..36 { turned |= f.anim.spin() != 0.0; let mut m = here(); middle(i, &mut m); f.step(1.0 / 60.0, &m); } l.check("both paws keep facing the same way", !turned && far(&f, way) < 0.01, f.anim.heading);
    let mut f = fresh(); l.check("drag", go(0.5, &mut f, |t, i| Mouse { left: true, left_clicks: (i == 0) as u32, ..at(500.0 + 100.0 * t, 500.0) }).contains(&Drag), "");
    go(1.0, &mut f, |_, _| at(550.0, 500.0)); l.check("drag ends", f.anim.act == Idle, f.anim.act.label());
    let mut f = fresh(); let rolls = go(0.4, &mut f, |_, _| Mouse { scroll: 4.0, ..here() }).contains(&Roll); l.check("scroll rolls", rolls, ""); go(1.0, &mut f, |_, _| here()); l.check("roll ends", f.anim.act == Idle, f.anim.act.label());
    l.check("volume talks", does(0.1, Meow, |i, m| m.volume = (i == 1).then_some(0.5)), ""); l.check("busy waits", does(0.2, Loading, |_, m| m.busy = true), "");
    let shake = |wide: f64, times: f64| move |t: f64, _: usize| at(500.0 + wide * (t * times * std::f64::consts::TAU).sin(), 500.0);
    let s = go(1.6, &mut fresh(), shake(35.0, 3.0)); l.check("gentle shake purrs", s.contains(&Purr) && !s.contains(&Fall), ""); let s = go(1.6, &mut fresh(), shake(150.0, 4.0)); l.check("hard shake falls", s.contains(&Fall) && !s.contains(&Purr), "");
    let mut wakes = |f: &mut Follower| { let b = go(0.3, f, |_, _| at(530.0, 500.0)).contains(&Wake); l.check("wakes", b, ""); };
    let mut f = fresh(); let s = go(60.0, &mut f, |_, _| here()); let sleeps = s.contains(&Sit) && f.anim.act == Sleep; wakes(&mut f); let mut g = fresh(); g.rest(); let rests = go(5.0, &mut g, |_, _| here()).contains(&Sleep) && g.anim.act == Sleep; wakes(&mut g);
    l.check("sits, then sleeps", sleeps, ""); l.check("rests when asked", rests, "");
    let mut f = fresh(); l.check("lies down before sleeping", go(30.0, &mut f, |_, _| here()).contains(&Lie) && f.anim.act == Lie, f.anim.act.label());
    for a in [LeftPaw, RightPaw, BothPaws, Purr, Fall] { let mut f = fresh(); f.demo = Some(a); l.check(format!("shows {}", a.label()), go(0.1, &mut f, |_, _| here()) == HashSet::from([a]), ""); }
    let mut f = fresh(); f.allow_sleep = false; l.check("no nap when off", !go(60.0, &mut f, |_, _| here()).contains(&Sleep), "");
    l.check("one sound per click", cues(1.0, |_, i| { let mut m = here(); left(i, &mut m); m }) == [LeftPaw], ""); l.check("one sound per scroll", cues(1.0, |_, _| Mouse { scroll: 4.0, ..here() }) == [Roll], "");
    l.check("one sound per volume change", cues(1.0, |_, i| Mouse { volume: (i == 1).then_some(0.5), ..here() }) == [Meow], "");
    l.check("hard shake sounds once", cues(1.6, shake(150.0, 4.0)) == [Fall], ""); l.check("moving and resting are silent", cues(60.0, |t, _| at(500.0 + (300.0 * t).min(400.0), 500.0)).is_empty(), "");
    let mut f = fresh(); go(2.1, &mut f, |_, _| at(900.0, 500.0)); l.check("turns back to face you", far(&f, -0.8) < 0.1, f.anim.heading);
}
fn files(l: &mut Log) {
    let broken: Vec<_> = sounds::ALL.iter().filter(|x| !sounds::wave(x.1).is_some_and(|w| w.samples.len() > 2000 && w.bits == 16 && w.channels == 1 && w.rate == 48000)).map(|x| x.0).collect();
    l.check("every sound is there", broken.is_empty() && Animal::ALL.iter().all(|a| sounds::ALL.iter().any(|x| x.0.strip_prefix("voice-") == Some(a.name()))), broken.join(" "));
    let read = |t: &str| Style::from_json(&serde_json::from_str::<Value>(t).unwrap());
    let lost = (0..200).filter(|_| { let r = Style::surprise(); read(&r.to_json().to_string()).is_none_or(|q| q.to_json() != r.to_json()) }).count(); l.check("styles survive saving", lost == 0, lost);
    let mac = read(r#"{"id":"X","name":"From a Mac","animal":"fox","pattern":2,"accessory":"bow","fluff":2.4000000953674316,"nose":true,"emoji":"🐸"}"#);
    l.check("opens a style made on a Mac", mac.is_some_and(|m| m.animal == Animal::Fox && m.pattern == Pattern::Tuxedo && m.accessory == Accessory::Bow && m.nose), "");
    l.check("refuses a broken style", read(r#"{"id":"X","animal":"dragon"}"#).is_none() && read(r#"{"chub":"wide"}"#).is_none() && read("3").is_none(), "");
    let mut a = Model::new(); a.set.sounds = false; a.set.volume = 0.3; a.select("marmalade"); a.edit(|s| s.fur = Rgb(0x3366FF)); a.edit(|s| s.name = "Blue".into()); l.check("editing a built-in makes one copy", a.custom.len() == 1 && a.current().name == "Blue" && BUILTINS[1].fur == Rgb(0xF08C2E), "");
    a.save(); let mut b = Model::new(); l.check("settings and styles survive a restart", b.custom.len() == 1 && b.current() == a.current() && b.set == a.set && b.set.volume == 0.3, "");
    let id = b.selected.clone(); b.remove(&id); l.check("delete falls back to Midnight", b.custom.is_empty() && b.current().id == "midnight", ""); b.save();
    let on = crate::os::set_at_login(true).is_ok() && crate::os::at_login(); let off = crate::os::set_at_login(false).is_ok() && !crate::os::at_login(); l.check("opens at sign-in, and can be turned off", on && off, "");
    #[cfg(target_os = "linux")]
    l.check("reads the volume", crate::os::parse_volume("Server Name: x\nDefault Sink: b.two\n", "Sink #0\n\tName: a.one\n\tMute: no\n\tVolume: front-left: 1 / 10% / 0 dB\nSink #1\n\tName: b.two\n\tMute: no\n\tVolume: front-left: 45875 /  70% / -9.29 dB\n") == Some(0.7), "");
}
fn clips(l: &mut Log) {
    const ALL: [Act; 17] = [Idle, Walk, Run, Sit, Loading, Lie, Sleep, Wake, LeftPaw, RightPaw, BothPaws, Drag, Fall, Purr, Stretch, Meow, Roll];
    l.check("every move is on the reel", ALL.iter().all(|a| REEL.contains(a) != (*a == Drag)), "");
    let apart = |a: &Pose, b: &Pose| [(a.head - b.head).len(), (a.hip - b.hip).len(), (a.fl - b.fl).len(), (a.hr - b.hr).len(), (a.tail_up - b.tail_up).abs() * 20.0, (a.squash - b.squash).abs() * 50.0].into_iter().fold(0.0, f32::max);
    for s in [&BUILTINS[0], Style::builtin("fibi").unwrap()] { for a in ALL {
        let two = s.is_chibi(); let n = format!("{}{}", if two { "chibi: " } else { "" }, a.label()); let clip = Clip::of(a, FACING, two); let c = &clip.cels;
        l.check(format!("{n} clip"), c.len() == a.frames() * FINE + 1 && c.iter().all(|x| x.act == a && x.pose.head.len() < 95.0), "");
        let most = c.iter().map(|x| rig::build(&x.pose, s, Scene { heading: 0.0, eyes: EyeMode::Open, spinner: -1.0, time: x.time, shadow: 1.0, wind: x.wind, bones: false }).prims.len()).max().unwrap(); l.check(format!("{n} fits the shader"), most > 10 && most <= rig::MOST, format!("{most} bones"));
        if a.loops() { let d = apart(&c[0].pose, &c[c.len() - 1].pose); l.check(format!("{n} loops without a jump"), d < 0.5, d); }
    } }
    let mut d = Desk::default(); d.duplicate(0); d.duplicate(0); let names: Vec<_> = d.docs.iter().map(|x| x.name.as_str()).collect(); l.check("files can be duplicated", names == ["meow.txt", "meow copy.txt", "meow copy 2.txt"], names.join(", "));
    d.open(0, false); d.open(0, false); d.open(0, true); l.check("one window per file and kind", d.panes.len() == 2, ""); d.trash(0); l.check("trash closes its windows", d.panes.is_empty() && d.docs.len() == 2, "");
    let first = Style::cats().next().unwrap(); let (mut s, mut seen, n) = (first, HashSet::new(), Style::cats().count()); for _ in 0..n { seen.insert(&s.id); s = s.next_cat(); } l.check("next cat goes all the way round", seen.len() == n && s.id == first.id, format!("{n} cats"));
}
fn heroes(l: &mut Log) {
    l.check("six heroes", BUILTINS.iter().filter(|s| s.hero != Power::None).count() == 6, "");
    for s in BUILTINS.iter() {
        let (mut p, mut f, mut slow) = (Powers::default(), fresh(), 0.0f64);
        let mut run = |secs: f64, g: &dyn Fn(f64, usize) -> Mouse| { let mut most = 0; for i in 0..(secs * 60.0) as usize {
            f.step(1.0 / 60.0, &g(i as f64 / 60.0, i)); let w = Instant::now(); p.step(1.0 / 60.0, s, Deed { feet: f.pos, k: 0.72, act: f.anim.act, cue: f.cue, paw: f.pos, drift: p2(0.0, 0.0), quiet: false }); most = most.max(p.sparks(s, 0.72).len()); slow = slow.max(w.elapsed().as_secs_f64() * 1000.0); } (most, p.is_empty()) };
        let trail = run(3.0, &|t, _| at(500.0 + 700.0 * (t * 4.0).sin(), 500.0 + 300.0 * (t * 5.0).cos())).0; run(3.0, &|_, _| here()); let tap = run(0.4, &|_, i| Mouse { left_clicks: (i == 2) as u32, ..here() }).0; let empty = run(45.0, &|_, _| here()).1;
        l.check(format!("{}: trail and tap", s.name), if s.hero != Power::None { trail > 15 && tap > 3 } else { trail == 0 && tap == 0 }, format!("trail {trail}, tap {tap}, slowest {slow:.2} ms")); l.check(format!("{}: nothing left while asleep", s.name), empty, "");
    }
}
