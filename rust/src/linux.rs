//! What only Linux does.
use std::cell::Cell;
use std::ffi::CStr;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::ptr::null_mut;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tiny_skia::Pixmap;
use x11_dl::xinput2::{XI_RawButtonPress, XI_RawMotion, XIAllMasterDevices, XIEventMask, XIRawEvent, XISetMask, XInput2};
use x11_dl::xlib::*;
use x11_dl::{xfixes, xss};

use crate::gpu::{Card, Fail, Gpu};
use crate::overlay::{self, Arrow, Senses};
use crate::sounds::Wave;

/// Both sound systems come with a small player that reads from a pipe.
pub fn speaker(w: &Wave, s: &[u8]) {
    let (rate, channels) = (w.rate.to_string(), w.channels.to_string());
    let play = |c: &mut Command| -> Option<bool> { let mut p = c.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().ok()?; let sent = p.stdin.take()?.write_all(s).is_ok(); Some(p.wait().ok()?.success() && sent) };
    if play(Command::new("pacat").args(["--playback", "--latency-msec=30", "--format=s16le", &format!("--rate={rate}"), &format!("--channels={channels}")])) != Some(true) { play(Command::new("aplay").args(["-q", "-t", "raw", "-f", "S16_LE", "-r", &rate, "-c", &channels, "-"])); }
}
fn autostart() -> PathBuf { crate::model::OWN.clone().unwrap_or_else(crate::model::config).join("autostart/cat-cursor.desktop") }
pub fn at_login() -> bool { autostart().exists() }
pub fn set_at_login(on: bool) -> std::io::Result<()> {
    let p = autostart(); if !on { return if p.exists() { std::fs::remove_file(p) } else { Ok(()) }; }
    std::fs::create_dir_all(p.parent().unwrap())?; std::fs::write(p, format!("[Desktop Entry]\nType=Application\nName=Cat Cursor\nExec=\"{}\" --background\nIcon=cat-cursor\n", std::env::current_exe()?.display()))
}
/// Year, month, day, day of the week from Sunday.
pub fn today() -> [i32; 4] { unsafe { let t = libc::time(null_mut()); let mut l: libc::tm = std::mem::zeroed(); libc::localtime_r(&t, &mut l); [l.tm_year + 1900, l.tm_mon + 1, l.tm_mday, l.tm_wday] } }
/// The window with the settings, and the way to draw in it. Has to be opened with the kind of pixels that the graphics card wants.
pub fn window(el: &winit::event_loop::ActiveEventLoop, a: winit::window::WindowAttributes) -> Result<(winit::window::Window, Gpu), Fail> {
    use {raw_window_handle::{HasDisplayHandle, RawDisplayHandle}, winit::platform::x11::WindowAttributesExtX11}; let RawDisplayHandle::Xlib(d) = el.display_handle()?.as_raw() else { return Err("There is no X11 display to draw on".into()) };
    let d = d.display.map_or(null_mut(), |p| p.as_ptr()); WINDOWS.store(d as usize, Relaxed); let card = Card::open(d, false)?; let mut a = a.with_name("cat-cursor", "cat-cursor"); if let Some(v) = card.visual { a = a.with_x11_visual(v as _); } let w = el.create_window(a)?; Ok((w, card.start()?))
}
impl crate::gpu::Window for winit::window::Window { fn id(&self) -> u64 { use raw_window_handle::{HasWindowHandle, RawWindowHandle}; match self.window_handle().map(|h| h.as_raw()) { Ok(RawWindowHandle::Xlib(h)) => h.window, _ => 0 } } }
/// The desktop's own small programs for a message and for choosing a file: GNOME's, or else KDE's.
fn ask(gnome: &[&str], kde: &[&str]) -> Option<String> { let run = |n: &str, a: &[&str]| Command::new(n).args(a).stderr(Stdio::null()).output().ok(); let o = run("zenity", gnome).or_else(|| run("kdialog", kde))?; o.status.success().then(|| String::from_utf8_lossy(&o.stdout).trim_end().to_string()) }
pub fn message(s: &str) { let s = s.to_string(); std::thread::spawn(move || ask(&["--info", "--no-markup", "--title=Cat Cursor", "--width=420", &format!("--text={s}")], &["--title", "Cat Cursor", "--msgbox", &s])); }
pub fn pick(done: impl FnOnce(PathBuf) + Send + 'static) { std::thread::spawn(move || if let Some(p) = ask(&["--file-selection", "--title=Choose a picture", "--file-filter=Pictures | *.png *.jpg *.jpeg *.gif *.webp *.bmp *.PNG *.JPG *.JPEG"], &["--getopenfilename", ".", "Pictures (*.png *.jpg *.jpeg *.gif *.webp *.bmp)"]).filter(|p| !p.is_empty()) { done(p.into()); }); }
/// Gives memory back after the window has closed.
pub fn tidy() { #[cfg(target_env = "gnu")] unsafe { libc::malloc_trim(0); } }
/// Seconds of processor time this program has used.
pub fn cpu_time() -> f64 { unsafe { let mut t: libc::timespec = std::mem::zeroed(); libc::clock_gettime(libc::CLOCK_PROCESS_CPUTIME_ID, &mut t); t.tv_sec as f64 + t.tv_nsec as f64 / 1e9 } }

/// `info` and `sinks` are what pactl prints. None: muted or unknown.
pub fn parse_volume(info: &str, sinks: &str) -> Option<f32> {
    let name = info.lines().find_map(|l| l.strip_prefix("Default Sink: "))?.trim(); let mut mine = false; let mut muted = false;
    for l in sinks.lines().map(str::trim) {
        if let Some(n) = l.strip_prefix("Name: ") { mine = n == name; } if !mine { continue; }
        if let Some(m) = l.strip_prefix("Mute: ") { muted = m == "yes"; }
        if l.starts_with("Volume: ") { if muted { return Some(0.0); } return l.split('/').nth(1)?.trim().trim_end_matches('%').parse::<f32>().ok().map(|v| (v / 100.0).min(1.0)); }
    }
    None
}

struct X { l: Xlib, f: xfixes::Xlib, i: XInput2, idle: Option<Idle>, d: *mut Display, root: u64, screen: i32, colormap: u64, visual: *mut Visual, blends: bool, dot: Cell<u64> }
/// Two functions that x11-dl has wrong.
type Idle = unsafe extern "C" fn(*mut Display, u64, *mut xss::XScreenSaverInfo) -> i32;
type Select = unsafe extern "C" fn(*mut Display, u64, u64);
unsafe fn load<T: Copy>(lib: &str, name: &str) -> Result<T, Fail> { unsafe { let l = std::mem::ManuallyDrop::new(libloading::Library::new(lib)?); Ok(*l.get::<T>(name.as_bytes())?) } }
impl X {
    fn atom(&self, n: &std::ffi::CStr) -> u64 { unsafe { (self.l.XInternAtom)(self.d, n.as_ptr(), 0) } }
    fn property(&self, w: u64, name: u64, kind: u64, n: i64) -> Vec<u64> {
        unsafe {
            let (mut real, mut format, mut got, mut after, mut p) = (0, 0, 0, 0, null_mut()); if (self.l.XGetWindowProperty)(self.d, w, name, 0, n, 0, kind, &mut real, &mut format, &mut got, &mut after, &mut p) != 0 || p.is_null() { return vec![]; }
            let v = if format == 32 { std::slice::from_raw_parts(p as *const u64, got as usize).to_vec() } else { vec![] }; (self.l.XFree)(p as _); v
        }
    }
}
impl Drop for X { fn drop(&mut self) { unsafe { (self.l.XCloseDisplay)(self.d); } } }
unsafe extern "C" fn ignore(_: *mut Display, _: *mut XErrorEvent) -> i32 { 0 }
/// The window library's own connection. It takes any X error for its own and stops the program, also when our shortcut merely belongs to another program already.
static WINDOWS: AtomicUsize = AtomicUsize::new(0);
/// Before anything else touches X11.
pub fn setup() {
    winit::platform::x11::register_xlib_error_hook(Box::new(|d, _| d as usize != WINDOWS.load(Relaxed)));
    unsafe {
        libc::setenv(c"__GL_YIELD".as_ptr(), c"USLEEP".as_ptr(), 0);       // otherwise NVIDIA's driver keeps a whole core busy while a window waits for the next picture
        if let Ok(l) = Xlib::open() { (l.XInitThreads)(); (l.XSetErrorHandler)(Some(ignore)); }        // Xlib ends the program at the first error by default, for instance when a window closes just before it is asked about
    }
}

pub struct Layer { x: Rc<X>, w: u64, at: (i32, i32), size: (i32, i32) }
impl crate::gpu::Window for Layer { fn id(&self) -> u64 { self.w } }
impl Layer {
    fn new(x: &Rc<X>, clickable: bool) -> Layer {
        unsafe {
            let mut a: XSetWindowAttributes = std::mem::zeroed(); a.colormap = x.colormap; a.override_redirect = 1; a.event_mask = ExposureMask | if clickable { ButtonPressMask } else { 0 };
            let w = (x.l.XCreateWindow)(x.d, x.root, 0, 0, 1, 1, 0, 32, InputOutput as u32, x.visual, CWBackPixel | CWBorderPixel | CWOverrideRedirect | CWEventMask | CWColormap, &mut a); (x.l.XStoreName)(x.d, w, c"Cat Cursor layer".as_ptr());
            if !clickable { let none = (x.f.XFixesCreateRegion)(x.d, null_mut(), 0); (x.f.XFixesSetWindowShapeRegion)(x.d, w, 2, 0, 0, none); (x.f.XFixesDestroyRegion)(x.d, none); }        // clicks fall through
            Layer { x: x.clone(), w, at: (i32::MIN, 0), size: (1, 1) }
        }
    }
    pub fn size(&self) -> (i32, i32) { self.size }
    pub fn place(&mut self, x: i32, y: i32, w: i32, h: i32) {
        let l = &self.x.l; let d = self.x.d;
        unsafe { if (w, h) != self.size { (l.XMoveResizeWindow)(d, self.w, x, y, w as u32, h as u32); (l.XSync)(d, 0); } else if (x, y) != self.at { (l.XMoveWindow)(d, self.w, x, y); } } (self.at, self.size) = ((x, y), (w, h));
    }
    pub fn show(&self, on: bool) { unsafe { if on { (self.x.l.XMapWindow)(self.x.d, self.w); } else { (self.x.l.XUnmapWindow)(self.x.d, self.w); } (self.x.l.XFlush)(self.x.d); } }
    /// Desktops that cannot blend windows get a hard edge instead of a black box.
    pub fn cut(&self, p: &Pixmap) {
        let (w, mut l) = (p.width() as usize, Vec::<XRectangle>::new());
        for (y, row) in p.pixels().chunks_exact(w).enumerate() { let mut from = None; for i in 0..=w { let on = i < w && row[i].alpha() >= 128; match from { None if on => from = Some(i), Some(f) if !on => { l.push(XRectangle { x: f as i16, y: y as i16, width: (i - f) as u16, height: 1 }); from = None; } _ => {} } } }
        unsafe { let g = (self.x.f.XFixesCreateRegion)(self.x.d, l.as_mut_ptr(), l.len() as i32); (self.x.f.XFixesSetWindowShapeRegion)(self.x.d, self.w, 0, 0, 0, g); (self.x.f.XFixesDestroyRegion)(self.x.d, g); }
    }
}
impl Drop for Layer { fn drop(&mut self) { unsafe { (self.x.l.XDestroyWindow)(self.x.d, self.w); (self.x.l.XFlush)(self.x.d); } } }

/// Linux with an X11 session.
pub struct Desktop { pub now: Senses, dot: Option<(Layer, Pixmap)>, scale: f64, volume: Volume, want: Arrow, hidden: bool, is_arrow: bool, arrows: Vec<u64>, menus: Vec<u64>, idle: u64, events: u32, due: Instant, xi: i32, fixes: i32, area: u64, kind: u64, menu_kinds: [u64; 2], x: Rc<X> }
impl Desktop {
    pub fn open() -> Result<(Desktop, Gpu), Fail> {
        unsafe {
            let (l, f, i) = (Xlib::open()?, xfixes::Xlib::open()?, XInput2::open()?); let d = (l.XOpenDisplay)(std::ptr::null()); if d.is_null() { return Err("There is no X11 display to draw on".into()); }
            let (root, screen) = ((l.XDefaultRootWindow)(d), (l.XDefaultScreen)(d));
            let mut x = X { l, f, i, idle: load("libXss.so.1", "XScreenSaverQueryInfo").ok(), d, root, screen, colormap: 0, visual: null_mut(), blends: false, dot: Cell::new(0) };
            let card = Card::open(d as _, true)?; let mut v: XVisualInfo = std::mem::zeroed();
            if let Some(id) = card.visual { let mut n = 0; v.visualid = id; let p = (x.l.XGetVisualInfo)(d, VisualIDMask, &mut v, &mut n); v = *p; (x.l.XFree)(p as _); } else if (x.l.XMatchVisualInfo)(d, screen, 32, TrueColor, &mut v) == 0 { return Err("This screen cannot show see-through windows".into()); }
            x.visual = v.visual; x.colormap = (x.l.XCreateColormap)(d, root, x.visual, 0); x.blends = (x.l.XGetSelectionOwner)(d, x.atom(&std::ffi::CString::new(format!("_NET_WM_CM_S{screen}"))?)) != 0;
            let (mut fixes, mut xi, mut a, mut b) = (0, 0, 5, 0); (x.f.XFixesQueryVersion)(d, &mut a, &b); (x.l.XQueryExtension)(d, c"XFIXES".as_ptr(), &mut a, &mut fixes, &mut b);
            load::<Select>("libXfixes.so.3", "XFixesSelectCursorInput")?(d, root, 1);
            let (mut major, mut minor) = (2, 2); if (x.l.XQueryExtension)(d, c"XInputExtension".as_ptr(), &mut xi, &mut a, &mut b) == 0 || (x.i.XIQueryVersion)(d, &mut major, &mut minor) != 0 { return Err("The X server is too old: it has no XInput 2".into()); }
            // Raw button presses and movement of the mouse, wherever it is. Keys are not asked for.
            (x.l.XSelectInput)(d, root, SubstructureNotifyMask); let mut mask = [0u8; 4]; XISetMask(&mut mask, XI_RawButtonPress); XISetMask(&mut mask, XI_RawMotion); (x.i.XISelectEvents)(d, root, &mut XIEventMask { deviceid: XIAllMasterDevices, mask_len: 4, mask: mask.as_mut_ptr() }, 1);
            let res = (x.l.XResourceManagerString)(d); let res = if res.is_null() { "".into() } else { CStr::from_ptr(res).to_string_lossy() };
            let scale = res.lines().find_map(|l| l.strip_prefix("Xft.dpi:")?.trim().parse::<f64>().ok()).filter(|v| *v >= 48.0).map_or(1.0, |v| v / 96.0);
            let (area, kind, menu_kinds) = (x.atom(c"_NET_WORKAREA"), x.atom(c"_NET_WM_WINDOW_TYPE"), [x.atom(c"_NET_WM_WINDOW_TYPE_DROPDOWN_MENU"), x.atom(c"_NET_WM_WINDOW_TYPE_POPUP_MENU")]);
            let mut o = Desktop { now: Senses::default(), dot: None, scale, volume: Volume::new(), want: Arrow::Own, hidden: false, is_arrow: true, arrows: vec![], menus: vec![], idle: 0, events: 0, due: Instant::now(), xi, fixes, area, kind, menu_kinds, x: Rc::new(x) }; o.look(); Ok((o, card.start()?))
        }
    }
    pub fn blends(&self) -> bool { self.x.blends }
    /// Hears what happened since the last time.
    pub fn listen(&mut self, _slow: bool) {
        let x = self.x.clone(); let now = &mut self.now; let mut look = false;
        unsafe {
            let mut e: XEvent = std::mem::zeroed();
            while (x.l.XPending)(x.d) > 0 {
                (x.l.XNextEvent)(x.d, &mut e);
                match e.get_type() {
                    GenericEvent if e.generic_event_cookie.extension == self.xi => if (x.l.XGetEventData)(x.d, &mut e.generic_event_cookie) != 0 {
                        self.events += 1; let c = e.generic_event_cookie;
                        if c.evtype == XI_RawButtonPress { match (*(c.data as *const XIRawEvent)).detail { 1 => now.left_clicks += 1, 2 => now.other_clicks += 1, 3 => now.right_clicks += 1, 4 | 6 => now.scroll += 6.0, 5 | 7 => now.scroll -= 6.0, _ => {} } }
                        (x.l.XFreeEventData)(x.d, &mut e.generic_event_cookie);
                    },
                    t if t == self.fixes + 1 => look = true,
                    Expose => now.stale = true,        // the X server does not remember what was there
                    MapNotify if e.map.override_redirect != 0 => { let t = x.property(e.map.window, self.kind, XA_ATOM, 1); if t.first().is_some_and(|t| self.menu_kinds.contains(t)) { self.menus.push(e.map.window); } }        // a menu opened
                    DestroyNotify | UnmapNotify => { let w = e.unmap.window; self.menus.retain(|m| *m != w); }
                    ButtonPress => match e.button.button { 1 => now.grabbed = true, 3 => now.put_away = true, _ => {} },       // only the yarn hears clicks
                    _ => {}
                }
            }
            let (mut a, mut b, mut c, mut f, mut mask) = (0, 0, 0, 0, 0); (x.l.XQueryPointer)(x.d, x.root, &mut a, &mut b, &mut now.x, &mut now.y, &mut c, &mut f, &mut mask); now.left = mask & Button1Mask != 0; now.other = mask & Button2Mask != 0; now.right = mask & Button3Mask != 0;
            // Something was typed if there was input and the mouse did nothing.
            if let Some(idle) = x.idle { let mut i: xss::XScreenSaverInfo = std::mem::zeroed(); if idle(x.d, x.root, &mut i) != 0 { now.typed |= i.idle + 5 < self.idle && self.events == 0; self.idle = i.idle; } }
        }
        self.events = 0; now.menu = !self.menus.is_empty(); let stale = now.stale; if look { self.look(); } self.move_dot(stale);
    }
    /// Which pointer is showing? Names come from the pointer theme; programs that bring their own picture of the arrow are recognised by that picture.
    fn look(&mut self) {
        unsafe {
            let c = (self.x.f.XFixesGetCursorImage)(self.x.d); if c.is_null() { return; } let i = &*c;
            let n = if i.name.is_null() { "".into() } else { CStr::from_ptr(i.name).to_string_lossy() }; let h = std::slice::from_raw_parts(i.pixels, i.width as usize * i.height as usize).iter().fold(i.width as u64 * 31 + i.height as u64, |h, p| h.wrapping_mul(31).wrapping_add(*p & 0xFFFFFFFF));
            let busy = ["watch", "wait", "left_ptr_watch", "progress", "half-busy"].contains(&&*n); let arrow = ["left_ptr", "default", "arrow", "top_left_arrow"].contains(&&*n); if arrow && !self.arrows.contains(&h) { self.arrows.push(h); }
            self.now.busy = busy; self.is_arrow = arrow || n.is_empty() && self.arrows.contains(&h) || busy && n != "watch" && n != "wait"; (self.x.l.XFree)(c as _);
        }
        self.apply();
    }
    /// Swaps the arrow for a dot, or for nothing. Text, hand and resize pointers carry meaning, so those stay as they are.
    pub fn point(&mut self, a: Arrow) { self.want = a; self.apply(); }
    fn apply(&mut self) {
        let hide = self.want != Arrow::Own && self.is_arrow; let x = self.x.clone();
        unsafe { if hide != self.hidden { self.hidden = hide; if hide { (x.f.XFixesHideCursor)(x.d, x.root); } else { (x.f.XFixesShowCursor)(x.d, x.root); } } }       // the X server shows it again by itself if this program dies
        let show = hide && self.want == Arrow::Dot;
        if show && self.dot.is_none() { let n = (6.0 * self.scale).ceil() as u32 * 2; let l = Layer::new(&x, false); x.dot.set(l.w); let p = overlay::dot(n, self.scale as f32); if !x.blends { l.cut(&p); } self.dot = Some((l, p)); self.move_dot(true); unsafe { (x.l.XMapRaised)(x.d, x.dot.get()); } self.move_dot(true); }
        else if !show { self.dot = None; x.dot.set(0); }
        unsafe { (x.l.XFlush)(x.d); }
    }
    fn move_dot(&mut self, paint: bool) { if let Some((l, p)) = &mut self.dot { let n = p.width() as i32; l.place(self.now.x - n / 2, self.now.y - n / 2, n, n); if paint { crate::gpu::put(self.x.d as _, l.w, p); } } }
    pub fn scale(&self) -> f64 { self.scale }
    // ponytail: with several screens the yarn uses the area of all of them together; ask XRandR for each one if it gets lost in a corner
    pub fn room(&self, _x: i32, _y: i32) -> [i32; 4] {
        let a = self.x.property(self.x.root, self.area, XA_CARDINAL, 4); if a.len() == 4 && a[2] > 0 { return [a[0], a[1], a[0] + a[2], a[1] + a[3]].map(|v| v as i32); }
        unsafe { [0, 0, (self.x.l.XDisplayWidth)(self.x.d, self.x.screen), (self.x.l.XDisplayHeight)(self.x.d, self.x.screen)] }
    }
    pub fn volume(&self) -> Option<f32> { *self.volume.now.lock().unwrap() }
    pub fn layer(&mut self, clickable: bool) -> Result<Layer, Fail> { Ok(Layer::new(&self.x, clickable)) }
    /// Puts them right behind each other, the first on top, above everything else on the screen. The dot stays above the cat, as a pointer would.
    pub fn stack(&self, l: &[&Layer]) {
        let mut w: Vec<u64> = std::iter::once(self.x.dot.get()).filter(|w| *w != 0).chain(l.iter().map(|l| l.w)).collect(); unsafe { (self.x.l.XRaiseWindow)(self.x.d, w[0]); (self.x.l.XRestackWindows)(self.x.d, w.as_mut_ptr(), w.len() as i32); (self.x.l.XFlush)(self.x.d); }
    }
    pub fn next_frame(&mut self) { let now = Instant::now(); self.due = (self.due + Duration::from_nanos(16_666_667)).max(now); std::thread::sleep((self.due - now).max(Duration::from_millis(1))); }
}

/// The shortcut that turns the cat on and off from anywhere: Ctrl + Alt + Shift + C.
pub fn hotkey(pressed: impl Fn() + Send + 'static) {
    _ = std::thread::Builder::new().name("shortcut".into()).stack_size(128 << 10).spawn(move || unsafe {
        let Ok(l) = Xlib::open() else { return }; let d = (l.XOpenDisplay)(std::ptr::null()); if d.is_null() { return; } let root = (l.XDefaultRootWindow)(d); let code = (l.XKeysymToKeycode)(d, 'c' as u64) as i32;
        for locks in [0, 2, 16, 18] { (l.XGrabKey)(d, code, ShiftMask | ControlMask | Mod1Mask | locks, root, 0, GrabModeAsync, GrabModeAsync); }     // with and without Caps Lock and Num Lock
        let mut e: XEvent = std::mem::zeroed(); loop { (l.XNextEvent)(d, &mut e); if e.get_type() == KeyPress { pressed(); } }
    });
}

/// The speakers' volume, from the sound server's own tool. It says when something changes, so nothing is asked in vain.
struct Volume { now: Arc<Mutex<Option<f32>>>, watch: Option<Child> }
impl Volume {
    fn new() -> Volume {
        let now = Arc::new(Mutex::new(None)); let pactl = |a: &[&str]| { let mut c = Command::new("pactl"); c.args(a).env("LC_ALL", "C").stdin(Stdio::null()).stderr(Stdio::null()); c };
        let Ok(mut watch) = pactl(&["subscribe"]).stdout(Stdio::piped()).spawn() else { return Volume { now, watch: None } };        // no pactl: the cat just does not hear the volume
        let (out, to) = (watch.stdout.take(), now.clone());
        _ = std::thread::Builder::new().name("volume".into()).stack_size(256 << 10).spawn(move || {
            let read = || { let ask = |a: &[&str]| pactl(a).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default(); if let Some(v) = parse_volume(&ask(&["info"]), &ask(&["list", "sinks"])) { *to.lock().unwrap() = Some(v); } };
            read(); for l in BufReader::new(out.unwrap()).lines().map_while(Result::ok) { if l.contains(" on sink #") || l.contains(" on server") { read(); } }
        });
        Volume { now, watch: Some(watch) }
    }
}
impl Drop for Volume { fn drop(&mut self) { if let Some(w) = &mut self.watch { _ = w.kill(); _ = w.wait(); } } }

/// For the tests: moves the real pointer and presses real buttons, so only for a machine nobody is using.
pub struct Hands { l: Xlib, t: x11_dl::xtest::Xf86vmode, d: *mut Display, root: u64, pub w: i32, pub h: i32 }
impl Hands {
    pub fn new() -> Hands {
        unsafe {
            let (l, f, t) = (Xlib::open().unwrap(), xfixes::Xlib::open().unwrap(), x11_dl::xtest::Xf86vmode::open().unwrap()); let d = (l.XOpenDisplay)(std::ptr::null()); let root = (l.XDefaultRootWindow)(d);
            let c = (l.XCreateFontCursor)(d, 68); (f.XFixesSetCursorName)(d, c, c"left_ptr".as_ptr()); (l.XDefineCursor)(d, root, c); (l.XSync)(d, 0); Hands { w: (l.XDisplayWidth)(d, 0), h: (l.XDisplayHeight)(d, 0), l, t, d, root }
        }
    }
    pub fn go(&self, x: i32, y: i32) { unsafe { (self.t.XTestFakeMotionEvent)(self.d, -1, x, y, 0); (self.l.XFlush)(self.d); } }
    /// 1 left, 2 middle, 3 right
    pub fn press(&self, b: u32, down: bool) { unsafe { (self.t.XTestFakeButtonEvent)(self.d, b, down as i32, 0); (self.l.XFlush)(self.d); } }
    pub fn scroll(&self) { self.press(5, true); self.press(5, false); }
    /// The letter a, for the window under the pointer: there may be no window manager here that gives it the keyboard.
    pub fn key(&self) { unsafe { let (mut r, mut c, mut n, mut m) = (0, 0, 0, 0); (self.l.XQueryPointer)(self.d, self.root, &mut r, &mut c, &mut n, &mut n, &mut { 0 }, &mut { 0 }, &mut m); if c != 0 { (self.l.XSetInputFocus)(self.d, c, RevertToParent, CurrentTime); (self.l.XSync)(self.d, 0); std::thread::sleep(Duration::from_millis(30)); } let k = (self.l.XKeysymToKeycode)(self.d, 'a' as u64) as u32; for on in [1, 0] { (self.t.XTestFakeKeyEvent)(self.d, k, on, 0); } (self.l.XFlush)(self.d); } }
    pub fn at(&self) -> (i32, i32) { unsafe { let (mut a, mut b, mut c, mut f, mut m, mut x, mut y) = (0, 0, 0, 0, 0, 0, 0); (self.l.XQueryPointer)(self.d, self.root, &mut a, &mut b, &mut x, &mut y, &mut c, &mut f, &mut m); (x, y) } }
    /// Changes when the arrow is swapped. The dot is a window here, so what counts is the picture around the pointer.
    pub fn pointer(&self) -> Vec<u8> { let (x, y) = self.at(); self.grab(x - 5, y - 5, 10, 10).take() }
    /// The middle of the dot is really on the screen.
    pub fn dotted(&self) -> bool { let (x, y) = self.at(); self.grab(x, y, 1, 1).data()[..3] == [64; 3] }
    fn grab(&self, x: i32, y: i32, w: u32, h: u32) -> Pixmap {
        let mut p = Pixmap::new(w, h).unwrap();
        unsafe { (self.l.XSync)(self.d, 0); let i = (self.l.XGetImage)(self.d, self.root, x, y, w, h, !0, ZPixmap); if i.is_null() { return p; }
            for (n, c) in p.data_mut().chunks_exact_mut(4).enumerate() { let (x, y) = (n as i32 % w as i32, n as i32 / w as i32); let v = (self.l.XGetPixel)(i, x, y); c.copy_from_slice(&[(v >> 16) as u8, (v >> 8) as u8, v as u8, 255]); } (self.l.XDestroyImage)(i); }
        p
    }
    pub fn screen(&self) -> Pixmap { self.grab(0, 0, self.w as u32, self.h as u32) }
}
/// Memory in use, in MB.
pub fn memory() -> u64 { std::fs::read_to_string("/proc/self/statm").ok().and_then(|s| s.split(' ').nth(1)?.parse::<u64>().ok()).unwrap_or(0) * 4096 >> 20 }
