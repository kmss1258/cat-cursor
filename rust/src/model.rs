//! Settings and the user's own characters, and the files they live in.
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::sounds;
use crate::pose::Act;
use crate::style::{Animal, BUILTINS, Style, new_id};

/// Tests set CATCURSOR_DIR and get their own settings, so they never touch the real ones.
pub static OWN: LazyLock<Option<PathBuf>> = LazyLock::new(|| std::env::var_os("CATCURSOR_DIR").map(Into::into));
static FOLDER: LazyLock<PathBuf> = LazyLock::new(|| { let p = OWN.clone().unwrap_or_else(|| config().join("Cat Cursor")); _ = fs::create_dir_all(&p); p });
pub fn folder() -> &'static Path { &FOLDER }
/// Where programs of this system keep their settings.
pub fn config() -> PathBuf {
    let home = |s: &str| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(s);
    if cfg!(windows) { std::env::var_os("APPDATA").unwrap_or_default().into() } else if cfg!(target_os = "macos") { home("Library/Application Support") }
    else { std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).filter(|p| p.is_absolute()).unwrap_or_else(|| home(".config")) }
}
/// A failure in the middle leaves the old file as it was.
fn write(name: &str, v: &Value) -> io::Result<()> { let p = folder().join(name); let t = folder().join(format!("{name}.new")); fs::write(&t, v.to_string())?; fs::rename(t, p) }

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Settings { pub enabled: bool, pub hide_pointer: bool, pub show_dot: bool, pub hide_typing: bool, pub naps: bool, pub sounds: bool, pub size: f64, pub opacity: f64, pub volume: f64 }
impl Default for Settings { fn default() -> Settings { Settings { enabled: true, hide_pointer: true, show_dot: true, hide_typing: true, naps: true, sounds: true, size: 72.0, opacity: 1.0, volume: 0.5 } } }
impl Settings {
    fn read(v: &Value) -> Settings {
        let d = Settings::default(); let flag = |k: &str| v[k].as_bool().or(v[k].as_i64().map(|n| n != 0)).unwrap_or(true); let num = |k: &str, d: f64, a: f64, b: f64| v[k].as_f64().unwrap_or(d).clamp(a, b);
        Settings { enabled: flag("enabled"), hide_pointer: flag("hidePointer"), show_dot: flag("showDot"), hide_typing: flag("hideTyping"), naps: flag("naps"), sounds: flag("sounds"), size: num("size", d.size, 36.0, 150.0), opacity: num("opacity", d.opacity, 0.3, 1.0), volume: num("soundVolume", d.volume, 0.05, 1.0) }
    }
}
fn stored() -> Value {
    let v = fs::read(folder().join("settings.json")).ok().and_then(|b| serde_json::from_slice(&b).ok());
    // The first Mac version kept them in the system's own store.
    #[cfg(target_os = "macos")]
    let v = v.or_else(|| { if OWN.is_some() { return None; } let p = config().parent()?.join("Preferences/local.catcursor.plist"); serde_json::from_slice(&std::process::Command::new("plutil").args(["-convert", "json", "-o", "-"]).arg(p).output().ok()?.stdout).ok() });
    v.unwrap_or(Value::Null)
}

/// What the cat on the desktop needs to know. A style is replaced, never changed in place.
#[derive(Clone)]
pub struct Now { pub set: Settings, pub style: Arc<Style> }
pub struct Model { pub set: Settings, pub custom: Vec<Style>, pub selected: String, now: Arc<Style>, shared: Arc<Mutex<Now>>, saving: Option<Instant> }

impl Model {
    pub fn new() -> Model {
        let v = stored(); let file = folder().join("styles.json"); let mut custom = Vec::new();
        if let Ok(b) = fs::read(&file) {
            match serde_json::from_slice::<Value>(&b).ok().and_then(|v| v.as_array()?.iter().map(Style::from_json).collect()) {
                Some(l) => custom = l,
                None => { let t = std::time::UNIX_EPOCH.elapsed().map_or(0, |d| d.as_secs()); _ = fs::copy(&file, folder().join(format!("styles-unreadable-{t}.json"))); }
            }
        }
        let set = Settings::read(&v); let now = Arc::new(BUILTINS[0].clone());
        let mut m = Model { set, custom, selected: v["selected"].as_str().unwrap_or("midnight").into(), shared: Arc::new(Mutex::new(Now { set, style: now.clone() })), now, saving: None };
        m.touch(); m.saving = None; m
    }
    pub fn shared(&self) -> Arc<Mutex<Now>> { self.shared.clone() }
    pub fn current(&self) -> &Arc<Style> { &self.now }
    pub fn all(&self) -> impl Iterator<Item = &Style> { BUILTINS.iter().chain(&self.custom) }
    /// After every change: tells the cat, and saves a little later.
    pub fn touch(&mut self) {
        let s = self.custom.iter().chain(BUILTINS.iter()).find(|s| s.id == self.selected).unwrap_or(&BUILTINS[0]);
        if *self.now != *s { self.now = Arc::new(s.clone()); }
        *self.shared.lock().unwrap() = Now { set: self.set, style: self.now.clone() }; self.saving.get_or_insert(Instant::now() + Duration::from_millis(400));
    }
    pub fn select(&mut self, id: &str) { self.selected = id.into(); self.touch(); }

    /// Changing a built-in style makes a copy first, so the originals always stay.
    pub fn edit(&mut self, change: impl FnOnce(&mut Style)) {
        let old = self.now.clone(); let mut s = (*old).clone(); change(&mut s); if s == *old { return; }
        if s.is_builtin() { s.id = new_id(); if s.name == old.name { s.name = format!("My {}", old.name); } self.selected = s.id.clone(); self.custom.push(s); }
        else if let Some(x) = self.custom.iter_mut().find(|x| x.id == s.id) { *x = s; }
        self.touch();
    }
    pub fn add(&mut self, s: Style) { self.selected = s.id.clone(); self.custom.push(s); self.touch(); }
    pub fn duplicate(&mut self) { let s = (*self.now).clone(); self.add(Style { id: new_id(), name: format!("My {}", s.name.replace("My ", "")), ..s }); }
    pub fn remove(&mut self, id: &str) { self.custom.retain(|s| s.id != id); if self.selected == id { self.selected = "midnight".into(); } self.touch(); }
    pub fn use_picture(&mut self, file: &Path) -> Result<(), String> {
        if crate::sticker::open(file).is_none() { return Err("This file is not a picture the cat can wear. Try a PNG or a JPEG.".into()); }
        let n = format!("{}.{}", new_id(), file.extension().unwrap_or_default().to_string_lossy()); fs::copy(file, folder().join(&n)).map_err(|e| e.to_string())?;
        self.edit(|s| { s.animal = Animal::Picture; s.image_file = Some(n); }); Ok(())
    }
    pub fn sound(&self, a: Act) { if self.set.sounds { sounds::play(a, self.now.animal, self.set.volume); } }

    pub fn save_at(&self) -> Option<Instant> { self.saving }
    /// Disk full or locked: the next change tries again.
    pub fn save(&mut self) {
        self.saving = None; let s = &self.set;
        _ = write("settings.json", &json!({ "selected": self.selected, "enabled": s.enabled, "hidePointer": s.hide_pointer, "showDot": s.show_dot, "hideTyping": s.hide_typing, "naps": s.naps, "sounds": s.sounds, "size": s.size, "opacity": s.opacity, "soundVolume": s.volume }));
        _ = write("styles.json", &Value::Array(self.custom.iter().map(Style::to_json).collect()));
    }
}
