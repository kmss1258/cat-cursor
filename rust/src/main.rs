#![cfg_attr(windows, windows_subsystem = "windows")]
#![allow(clippy::too_many_arguments)]
mod again; mod app; mod chibi; mod clip; mod desk; mod draw; mod effects; mod follower; mod fonts; mod maths; mod model; mod overlay; mod pose; mod powers; mod rig; mod screens; mod screentest; mod selftest; mod shader; mod sounds; mod sticker; mod still; mod studio; mod style; mod tray; mod ui; mod uitest;
#[cfg(target_os = "linux")] #[path = "gl.rs"] mod gpu;
#[cfg(target_os = "linux")] #[path = "linux.rs"] #[allow(non_upper_case_globals)] mod os;
#[cfg(windows)] #[path = "d3d.rs"] mod gpu;
#[cfg(windows)] #[path = "windows.rs"] mod os;
#[cfg(target_os = "macos")] #[path = "metal.rs"] mod gpu;
#[cfg(target_os = "macos")] #[path = "mac.rs"] #[allow(non_upper_case_globals)] mod os;

/// Remembers what went wrong, for whoever has to find out later.
pub fn note(e: &dyn std::fmt::Display) { use std::io::Write; if let Ok(mut f) = std::fs::OpenOptions::new().append(true).create(true).open(model::folder().join("errors.txt")) { _ = writeln!(f, "{:?} {e}\n", std::time::SystemTime::now()); } }
pub fn tell(s: String) { eprintln!("{s}"); os::message(&format!("{s}\n\nMore may be in {}", model::folder().join("errors.txt").display())); }

fn main() {
    os::setup(); let a: Vec<String> = std::env::args().skip(1).collect(); 
    std::process::exit(match go(&a) { Ok(n) => n, Err(e) => { eprintln!("{e}"); note(&*e); if !a.iter().any(|x| x == "--background") && model::OWN.is_none() { tell(e.to_string()); std::thread::sleep(std::time::Duration::from_secs(1)); } 2 } });
}
fn go(a: &[String]) -> Result<i32, gpu::Fail> {
    let has = |k: &str| a.iter().any(|x| x == k); let after = |k: &str| a.iter().position(|x| x == k).and_then(|i| a.get(i + 1)).map(String::as_str); #[cfg(windows)] if let Some(p) = after("--guard") { os::guard(p); return Ok(0); }
    let png = |p: tiny_skia::Pixmap, to: &str| -> Result<i32, gpu::Fail> { p.save_png(to)?; Ok(0) }; let own = |n: i32| if model::OWN.is_some() { Ok(n) } else { Err("The tests need CATCURSOR_DIR, so they cannot touch your own settings and styles") };
    if let Some(p) = after("--sheet") { return png(still::sheet(&mut gpu::Gpu::offscreen()?, after("--style"), after("--zoom").map_or(Ok(1.0), str::parse)?), p); }
    if let Some(p) = after("--heroes") { return png(still::heroes(&mut gpu::Gpu::offscreen()?), p); }
    if let Some(p) = after("--icon") { let s = &style::BUILTINS[0]; let mut g = gpu::Gpu::offscreen()?; if p.ends_with(".ico") { std::fs::write(p, still::ico(&mut g, s))?; return Ok(0); } return png(still::app_icon(&mut g, s, after("--size").map_or(Ok(256), str::parse)?), p); }
    if has("--bench") { selftest::bench(&mut gpu::Gpu::offscreen()?); return Ok(0); }
    if let Some(p) = after("--logictest") { own(0)?; return Ok(selftest::logic(p)); }
    if let Some(p) = after("--screentest") { own(0)?; return Ok(screentest::screen(p)); }
    let test = after("--uitest").map(String::from); if test.is_some() { own(0)?; } else { #[cfg(unix)] again::hold(); if !again::first() { return Ok(0); } #[cfg(windows)] os::start_guard(); }
    let testing = test.is_some(); app::App::run(after("--tab").and_then(|t| t.parse().ok()).unwrap_or(0), has("--background"), test)?; Ok(if testing { uitest::CODE.load(std::sync::atomic::Ordering::Relaxed) } else { 0 })
}
