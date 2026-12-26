//! What only a Mac does. Everything here but `Hands`, `speaker` and `message` belongs to the main thread.
use std::cell::{Cell, RefCell};
use std::ffi::{CStr, c_void};
use std::path::PathBuf;
use std::ptr::{NonNull, null, null_mut};
use std::sync::LazyLock;
use std::time::Duration;

use block2::RcBlock;
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2::{AnyThread, DefinedClass, Message, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::*;
use objc2_audio_toolbox::*;
use objc2_core_audio::*;
use objc2_core_audio_types::{AudioStreamBasicDescription, kAudioFormatFlagIsPacked, kAudioFormatFlagIsSignedInteger, kAudioFormatLinearPCM};
use objc2_core_foundation::{CFBoolean, CFRetained, CFString, CFUserNotification, CGPoint, CGRect, CGSize, kCFBooleanTrue};
use objc2_core_graphics::*;
use objc2_foundation::*;
use objc2_quartz_core::{CACurrentMediaTime, CADisplayLink, CAFrameRateRange, CALayer, CAMetalLayer};
use objc2_service_management::{SMAppService, SMAppServiceStatus};
use tiny_skia::Pixmap;
use winit::event_loop::{ActiveEventLoop, EventLoopBuilder};
use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS, WindowAttributesExtMacOS};

use crate::gpu::{Fail, Gpu, at_once};
use crate::overlay::{Arrow, Nap, Senses};
use crate::sounds::Wave;

/// A Mac counts in points. The cat counts in halves of them: the real pixels of a Retina screen, and enough for four samples on any other.
const K: f64 = 2.0;
/// Points below the top of the main screen, where a Mac counts from its bottom.
fn top() -> f64 { CGDisplayBounds(CGMainDisplayID()).size.height }
fn pointer() -> (i32, i32) { let p = NSEvent::mouseLocation(); ((p.x * K).round() as i32, ((top() - p.y) * K).round() as i32) }
fn main_thread() -> MainThreadMarker { MainThreadMarker::new().expect("only the main thread may do this") }
fn app() -> Retained<NSApplication> { NSApplication::sharedApplication(main_thread()) }
/// Something that is in the system but in none of its headers.
fn hidden<T: Copy>(name: &CStr) -> Option<T> { let p = unsafe { libc::dlsym(libc::RTLD_DEFAULT, name.as_ptr()) }; (!p.is_null()).then(|| unsafe { std::mem::transmute_copy(&p) }) }

pub fn setup() {}
/// No icon in the Dock until the window opens.
pub fn shape<T>(b: &mut EventLoopBuilder<T>) { b.with_activation_policy(ActivationPolicy::Accessory).with_activate_ignoring_other_apps(false); }
pub fn speaker(w: &Wave, s: &[u8]) {
    unsafe extern "C-unwind" fn done(_: *mut c_void, _: AudioQueueRef, _: AudioQueueBufferRef) {}
    let (frame, secs) = (w.channels as u32 * 2, s.len() as f64 / (w.rate * w.channels as u32 * 2) as f64); let mut f = AudioStreamBasicDescription { mSampleRate: w.rate as f64, mFormatID: kAudioFormatLinearPCM, mFormatFlags: kAudioFormatFlagIsSignedInteger | kAudioFormatFlagIsPacked, mBytesPerPacket: frame, mFramesPerPacket: 1, mBytesPerFrame: frame, mChannelsPerFrame: w.channels as u32, mBitsPerChannel: 16, mReserved: 0 };
    unsafe {
        let mut q: AudioQueueRef = null_mut(); if AudioQueueNewOutput(NonNull::from(&mut f), Some(done), null_mut(), None, None, 0, NonNull::from(&mut q)) != 0 { return; }       // no speakers
        let mut b: AudioQueueBufferRef = null_mut(); if AudioQueueAllocateBuffer(q, s.len() as u32, NonNull::from(&mut b)) == 0 { std::ptr::copy_nonoverlapping(s.as_ptr(), (*b).mAudioData.as_ptr() as *mut u8, s.len()); (*b).mAudioDataByteSize = s.len() as u32; if AudioQueueEnqueueBuffer(q, b, 0, null()) == 0 && AudioQueueStart(q, null()) == 0 { std::thread::sleep(Duration::from_secs_f64(secs + 0.3)); } }
        AudioQueueDispose(q, true);
    }
}

/// Tests leave the real entry alone.
fn login_test() -> Option<PathBuf> { crate::model::OWN.as_ref().map(|p| p.join("login")) }
pub fn at_login() -> bool { login_test().map_or_else(|| unsafe { SMAppService::mainAppService().status() } == SMAppServiceStatus::Enabled, |p| p.exists()) }
pub fn set_at_login(on: bool) -> std::io::Result<()> {
    if let Some(p) = login_test() { return if on { std::fs::write(p, "") } else { std::fs::remove_file(p) }; }
    let s = unsafe { SMAppService::mainAppService() }; unsafe { if on { s.registerAndReturnError() } else { s.unregisterAndReturnError() } }.map_err(|e| std::io::Error::other(e.to_string()))
}
/// Year, month, day, day of the week from Sunday.
pub fn today() -> [i32; 4] { unsafe { let t = libc::time(null_mut()); let mut l: libc::tm = std::mem::zeroed(); libc::localtime_r(&t, &mut l); [l.tm_year + 1900, l.tm_mon + 1, l.tm_mday, l.tm_wday] } }

fn view(w: &winit::window::Window) -> Option<Retained<NSView>> { use raw_window_handle::{HasWindowHandle, RawWindowHandle}; match w.window_handle().map(|h| h.as_raw()) { Ok(RawWindowHandle::AppKit(h)) => unsafe { Retained::retain(h.ns_view.as_ptr() as *mut NSView) }, _ => None } }
pub fn window(el: &ActiveEventLoop, a: winit::window::WindowAttributes) -> Result<(winit::window::Window, Gpu), Fail> {
    let size = a.inner_size; let w = el.create_window(a.with_titlebar_transparent(true).with_title_hidden(true).with_fullsize_content_view(true).with_theme(Some(winit::window::Theme::Light)))?;
    // The empty toolbar only makes the title bar as tall as the header, so the three buttons line up with it.
    if let Some(n) = view(&w).and_then(|v| v.window()) { n.setToolbar(Some(&NSToolbar::new(main_thread()))); n.setToolbarStyle(NSWindowToolbarStyle::Unified); n.setTitlebarSeparatorStyle(NSTitlebarSeparatorStyle::None); n.setContentAspectRatio(CGSize::new(1.0, 1.0)); if let Some(s) = size { _ = w.request_inner_size(s); } n.center(); }
    app().setActivationPolicy(NSApplicationActivationPolicy::Regular); Ok((w, Gpu::offscreen()?))
}
impl crate::gpu::Window for winit::window::Window { fn layer(&self) -> Retained<CAMetalLayer> { let m = CAMetalLayer::new(); if let Some(v) = view(self) { v.setWantsLayer(true); if let Some(l) = v.layer() { l.addSublayer(&m); } } m } }
pub fn dock(p: &Pixmap) { if let Some(i) = p.encode_png().ok().and_then(|b| NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(&b))) { unsafe { app().setApplicationIconImage(Some(&i)); } } }
pub fn message(s: &str) { CFUserNotification::display_notice(0.0, 1, None, None, None, Some(&CFString::from_static_str("Cat Cursor")), Some(&CFString::from_str(s)), None); }
pub fn pick(done: impl FnOnce(PathBuf) + Send + 'static) {
    let p = NSOpenPanel::openPanel(main_thread()); p.setMessage(Some(ns_string!("Choose a picture"))); #[allow(deprecated)] p.setAllowedFileTypes(Some(&NSArray::from_retained_slice(&["png", "jpg", "jpeg", "gif", "webp", "bmp"].map(NSString::from_str))));
    let (q, done) = (p.clone(), Cell::new(Some(done))); p.beginWithCompletionHandler(&RcBlock::new(move |r: NSModalResponse| if let (true, Some(f)) = (r == NSModalResponseOK, done.take()) { if let Some(s) = q.URL().and_then(|u| u.path()) { f(s.to_string().into()); } }));
}
/// The window has closed.
pub fn tidy() { app().setActivationPolicy(NSApplicationActivationPolicy::Accessory); }
/// Seconds of processor time this program has used.
pub fn cpu_time() -> f64 { unsafe { let mut u: libc::rusage = std::mem::zeroed(); libc::getrusage(libc::RUSAGE_SELF, &mut u); [u.ru_utime, u.ru_stime].iter().map(|t| t.tv_sec as f64 + t.tv_usec as f64 / 1e6).sum() } }
/// Memory in use, in MB, as Activity Monitor counts it.
pub fn memory() -> u64 { unsafe { let mut u: libc::rusage_info_v0 = std::mem::zeroed(); libc::proc_pid_rusage(libc::getpid(), libc::RUSAGE_INFO_V0, &raw mut u as _); u.ri_phys_footprint >> 20 } }

define_class!(
    /// Hears that the program was started again.
    #[unsafe(super(NSObject))]
    #[name = "CatCursorDoor"]
    #[ivars = Box<dyn Fn()>]
    struct Knock;
    impl Knock { #[unsafe(method(open:reply:))] fn open(&self, _: &AnyObject, _: &AnyObject) { (self.ivars())(); } }
);
/// The program is up. True when it was started by signing in, which is no reason to open the window.
pub fn started(open: impl Fn() + 'static) -> bool {
    let m = NSAppleEventManager::sharedAppleEventManager(); let k = Knock::alloc().set_ivars(Box::new(open)); let k: Retained<Knock> = unsafe { msg_send![super(k), init] };
    unsafe { let () = msg_send![&m, setEventHandler: &*k, andSelector: sel!(open:reply:), forEventClass: u32::from_be_bytes(*b"aevt"), andEventID: u32::from_be_bytes(*b"rapp")]; } std::mem::forget(k);       // nobody else holds it
    m.currentAppleEvent().and_then(|e| -> Option<Retained<NSAppleEventDescriptor>> { unsafe { msg_send![&e, paramDescriptorForKeyword: u32::from_be_bytes(*b"prdt")] } }).is_some_and(|d| d.enumCodeValue() == u32::from_be_bytes(*b"lgit"))
}

/// The shortcut that turns the cat on and off from anywhere: Control + Option + Command + C.
pub fn hotkey(pressed: impl Fn() + Send + 'static) {
    #[repr(C)] struct Pair(u32, u32);
    type Handler = unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> i32;
    #[link(name = "Carbon", kind = "framework")] unsafe extern "C" { fn GetApplicationEventTarget() -> *mut c_void; fn InstallEventHandler(to: *mut c_void, f: Handler, n: usize, kinds: *const Pair, data: *mut c_void, out: *mut *mut c_void) -> i32; fn RegisterEventHotKey(key: u32, with: u32, id: Pair, to: *mut c_void, options: u32, out: *mut *mut c_void) -> i32; }
    unsafe extern "C" fn hear(_: *mut c_void, _: *mut c_void, f: *mut c_void) -> i32 { unsafe { (*(f as *const Box<dyn Fn()>))(); } 0 }
    unsafe { let (to, mut key) = (GetApplicationEventTarget(), null_mut()); let f: Box<dyn Fn()> = Box::new(pressed); InstallEventHandler(to, hear, 1, &Pair(u32::from_be_bytes(*b"keyb"), 5), Box::into_raw(Box::new(f)) as _, null_mut()); RegisterEventHotKey(8, 0x1000 | 0x800 | 0x100, Pair(u32::from_be_bytes(*b"CATC"), 1), to, 0, &mut key); }
}

/// What windows and watchers heard since the last time.
#[derive(Clone, Copy, Default)]
struct Heard { scroll: f64, grabbed: bool, put_away: bool }
thread_local! { static HEARD: Cell<Heard> = Cell::default(); static BUSY: Cell<f64> = const { Cell::new(0.0) }; }
fn hear(f: impl FnOnce(&mut Heard)) { let mut h = HEARD.get(); f(&mut h); HEARD.set(h); }

define_class!(
    /// The yarn takes clicks where the ball is, and leaves the rest to what lies below.
    #[unsafe(super(NSView))]
    #[name = "CatCursorYarn"]
    struct YarnView;
    impl YarnView {
        #[unsafe(method(acceptsFirstMouse:))] fn first(&self, _: Option<&NSEvent>) -> bool { true }
        #[unsafe(method(mouseDown:))] fn down(&self, _: &NSEvent) { hear(|h| h.grabbed = true); }
        #[unsafe(method(rightMouseDown:))] fn right(&self, _: &NSEvent) { hear(|h| h.put_away = true); }
        #[unsafe(method_id(hitTest:))] fn hit(&self, p: NSPoint) -> Option<Retained<NSView>> { let z = self.bounds().size; ((p.x - z.width / 2.0).hypot(p.y - z.height / 2.0) < z.width * 0.31).then(|| self.retain().into_super()) }
    }
);

/// See-through, above everything else, on every desktop.
fn panel(level: isize, w: f64, h: f64, v: &NSView) -> Retained<NSPanel> {
    let m = main_thread(); let p = NSPanel::initWithContentRect_styleMask_backing_defer(NSPanel::alloc(m), CGRect::new(CGPoint::ZERO, CGSize::new(w, h)), NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel, NSBackingStoreType::Buffered, false);
    unsafe { p.setReleasedWhenClosed(false); } p.setOpaque(false); p.setBackgroundColor(Some(&NSColor::clearColor())); p.setHasShadow(false); p.setIgnoresMouseEvents(true); p.setHidesOnDeactivate(false); p.setLevel(level); p.setAnimationBehavior(NSWindowAnimationBehavior::None);
    p.setCollectionBehavior(NSWindowCollectionBehavior::CanJoinAllSpaces | NSWindowCollectionBehavior::Stationary | NSWindowCollectionBehavior::FullScreenAuxiliary | NSWindowCollectionBehavior::IgnoresCycle); v.setWantsLayer(true); p.setContentView(Some(v)); p
}
pub struct Layer { w: Retained<NSPanel>, m: Retained<CAMetalLayer>, at: (i32, i32), size: (i32, i32) }
impl crate::gpu::Window for Layer { fn layer(&self) -> Retained<CAMetalLayer> { self.m.clone() } fn see_through(&self) -> bool { true } }
impl Layer {
    fn new(clickable: bool) -> Layer {
        let v = if clickable { let v: Retained<YarnView> = unsafe { msg_send![YarnView::alloc(main_thread()), init] }; v.into_super() } else { NSView::new(main_thread()) }; let w = panel(2001, 1.0, 1.0, &v); w.setIgnoresMouseEvents(!clickable);
        let m = CAMetalLayer::new(); m.setContentsScale(K); if let Some(l) = v.layer() { l.addSublayer(&m); } Layer { w, m, at: (i32::MIN, 0), size: (0, 0) }
    }
    pub fn size(&self) -> (i32, i32) { self.size }
    pub fn place(&mut self, x: i32, y: i32, w: i32, h: i32) {
        let (pw, ph) = ((w as f64 / K).ceil(), (h as f64 / K).ceil()); let p = CGPoint::new(x as f64 / K, top() - y as f64 / K - ph);
        if (w, h) != self.size { self.w.setFrame_display(CGRect::new(p, CGSize::new(pw, ph)), false); at_once(|| self.m.setFrame(CGRect::new(CGPoint::new(0.0, ph - h as f64 / K), CGSize::new(w as f64 / K, h as f64 / K)))); } else if (x, y) != self.at { self.w.setFrameOrigin(p); }
        (self.at, self.size) = ((x, y), (w, h));
    }
    pub fn show(&self, on: bool) { if on { self.w.orderFrontRegardless(); } else { self.w.orderOut(None); } }
    /// A Mac always blends.
    pub fn cut(&self, _: &Pixmap) {}
}
impl Drop for Layer { fn drop(&mut self) { self.w.orderOut(None); self.w.close(); } }

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "CatCursorBeat"]
    #[ivars = RefCell<Option<Box<dyn FnMut() -> Nap>>>]
    struct Ticker;
    impl Ticker {
        #[unsafe(method(frame:))]
        fn frame(&self, l: &CADisplayLink) {
            autoreleasepool(|_| {
                let Some(mut f) = self.ivars().take() else { return }; let want = match f() { Nap::Over => { l.invalidate(); return; } Nap::Ms(n) if n >= 55 => 15.0, Nap::Ms(n) if n >= 30 => 30.0, _ => 60.0 }; self.ivars().replace(Some(f));
                if l.preferredFrameRateRange().preferred != want { l.setPreferredFrameRateRange(CAFrameRateRange { minimum: 15.0, maximum: if want == 60.0 { 120.0 } else { want }, preferred: want }); }
            });
        }
    }
);
/// Calls the cat for every frame its screen shows, even while a menu is open, until it is over or this is dropped.
pub struct Beat { link: Retained<CADisplayLink>, t: Retained<Ticker> }
impl Beat {
    pub fn new(at: &Layer) -> Beat {
        let t = Ticker::alloc(main_thread()).set_ivars(None.into()); let t: Retained<Ticker> = unsafe { msg_send![super(t), init] }; at.show(true); let link = unsafe { at.w.displayLinkWithTarget_selector(&t, sel!(frame:)) };
        unsafe { link.addToRunLoop_forMode(&NSRunLoop::mainRunLoop(), NSRunLoopCommonModes); } Beat { link, t }
    }
    pub fn call(&self, f: impl FnMut() -> Nap + 'static) { self.t.ivars().replace(Some(Box::new(f))); }
}
impl Drop for Beat { fn drop(&mut self) { self.link.invalidate(); self.t.ivars().take(); } }
/// For tests without the program around them: lets the system work for a while.
pub fn pump(secs: f64) {
    static ONCE: std::sync::Once = std::sync::Once::new(); let a = app(); ONCE.call_once(|| { a.setActivationPolicy(NSApplicationActivationPolicy::Accessory); a.finishLaunching(); }); let end = NSDate::dateWithTimeIntervalSinceNow(secs);
    while end.timeIntervalSinceNow() > 0.0 { autoreleasepool(|_| if let Some(e) = a.nextEventMatchingMask_untilDate_inMode_dequeue(NSEventMask::Any, Some(&end), unsafe { NSDefaultRunLoopMode }, true) { a.sendEvent(&e); }); }
}

/// The real arrow. A program in the background needs a property of the window server before it may hide it.
static READY: LazyLock<bool> = LazyLock::new(|| {
    type Mine = unsafe extern "C" fn() -> i32; type Set = unsafe extern "C" fn(i32, i32, &CFString, Option<&CFBoolean>) -> i32;
    let (Some(mine), Some(set)) = (hidden::<Mine>(c"_CGSDefaultConnection").or_else(|| hidden(c"CGSMainConnectionID")), hidden::<Set>(c"CGSSetConnectionProperty")) else { return false }; unsafe { let c = mine(); set(c, c, &CFString::from_static_str("SetsCursorInBackground"), kCFBooleanTrue) == 0 }
});
fn arrow_visible() -> bool { hidden::<unsafe extern "C" fn() -> u32>(c"CGCursorIsVisible").is_none_or(|f| unsafe { f() } != 0) }

type Sign = [f64; 4];
fn sign(c: &NSCursor) -> Sign { let (z, h) = (c.image().size(), c.hotSpot()); [z.width, z.height, h.x, h.y] }
fn count(e: CGEventType) -> u32 { CGEventSource::counter_for_event_type(CGEventSourceStateID::CombinedSessionState, e) }
fn clicks() -> [u32; 3] { [CGEventType::LeftMouseDown, CGEventType::RightMouseDown, CGEventType::OtherMouseDown].map(count) }

pub struct Desktop { pub now: Senses, clicks: [u32; 3], keys: u32, ticks: u32, gone: bool, dotted: bool, dot: Retained<NSPanel>, mark: Retained<CALayer>, glyph: Retained<CALayer>, arrow: Sign, shown: Sign, ears: Vec<Retained<AnyObject>>, eyes: Vec<Retained<ProtocolObject<dyn NSObjectProtocol>>> }
const HALF: f64 = 48.0;       // points of the window around the dot
impl Desktop {
    pub fn open() -> Result<(Desktop, Gpu), Fail> {
        app(); let gpu = Gpu::offscreen()?; HEARD.take(); BUSY.set(0.0);
        let v = NSView::new(main_thread()); let dot = panel(2002, HALF * 2.0, HALF * 2.0, &v); dot.setAlphaValue(0.0); dot.orderFrontRegardless(); let (mark, glyph) = (CALayer::new(), CALayer::new());
        mark.setBounds(CGRect::new(CGPoint::ZERO, CGSize::new(9.0, 9.0))); mark.setPosition(CGPoint::new(HALF, HALF)); mark.setCornerRadius(4.5); mark.setBorderWidth(1.5); mark.setBorderColor(Some(&NSColor::whiteColor().CGColor())); mark.setBackgroundColor(Some(&NSColor::colorWithWhite_alpha(0.25, 0.95).CGColor()));
        mark.setShadowOpacity(0.3); mark.setShadowRadius(1.5); mark.setShadowOffset(CGSize::ZERO); if let Some(l) = v.layer() { l.addSublayer(&mark); l.addSublayer(&glyph); }
        let roll = |e: NonNull<NSEvent>| { let e = unsafe { e.as_ref() }; let (x, y) = (e.scrollingDeltaX(), e.scrollingDeltaY()); hear(|h| h.scroll += if y == 0.0 { x } else { y } * if e.hasPreciseScrollingDeltas() { 1.0 } else { 6.0 }); };
        let mut ears = vec![]; ears.extend(NSEvent::addGlobalMonitorForEventsMatchingMask_handler(NSEventMask::ScrollWheel, &RcBlock::new(roll))); ears.extend(unsafe { NSEvent::addLocalMonitorForEventsMatchingMask_handler(NSEventMask::ScrollWheel, &RcBlock::new(move |e: NonNull<NSEvent>| { roll(e); e.as_ptr() })) });
        let c = NSWorkspace::sharedWorkspace().notificationCenter(); let watch = |n: &NSNotificationName, f: fn()| unsafe { c.addObserverForName_object_queue_usingBlock(Some(n), None, None, &RcBlock::new(move |_: NonNull<NSNotification>| f())) };
        let eyes = unsafe { vec![watch(NSWorkspaceWillLaunchApplicationNotification, || BUSY.set(CACurrentMediaTime() + 12.0)), watch(NSWorkspaceDidLaunchApplicationNotification, || BUSY.set(BUSY.get().min(CACurrentMediaTime() + 0.8)))] }; let arrow = sign(&NSCursor::arrowCursor());
        Ok((Desktop { now: Senses::default(), clicks: clicks(), keys: count(CGEventType::KeyDown), ticks: 0, gone: false, dotted: false, dot, mark, glyph, arrow, shown: arrow, ears, eyes }, gpu))
    }
    pub fn blends(&self) -> bool { true }
    /// Hears what happened since the last time.
    pub fn listen(&mut self, slow: bool) {
        let o = &mut self.now; (o.x, o.y) = pointer(); let b = NSEvent::pressedMouseButtons(); [o.left, o.right, o.other] = [1, 2, 4].map(|n| b & n != 0);
        let c = clicks(); for (n, i) in [(&mut o.left_clicks, 0), (&mut o.right_clicks, 1), (&mut o.other_clicks, 2)] { *n += c[i].wrapping_sub(self.clicks[i]); } self.clicks = c; let k = count(CGEventType::KeyDown); o.typed |= k != self.keys; self.keys = k;       // how many, never which
        let h = HEARD.take(); o.scroll += h.scroll; o.grabbed |= h.grabbed; o.put_away |= h.put_away; o.busy = CACurrentMediaTime() < BUSY.get();
        self.dot.setFrameOrigin(CGPoint::new(o.x as f64 / K - HALF, top() - o.y as f64 / K - HALF)); self.ticks += 1; if self.gone && self.ticks % 6 == 0 && arrow_visible() { let d = CGMainDisplayID(); CGDisplayShowCursor(d); CGDisplayHideCursor(d); }       // macOS brings it back when programs come to the front
        if !slow { return; } self.now.menu = menu_open(); if self.dotted { self.copy_pointer(); }
    }
    /// Only the arrow is replaced. Text, hand and resize pointers mean something, so they are shown as they are.
    fn copy_pointer(&mut self) {
        #[allow(deprecated)] let Some(c) = NSCursor::currentSystemCursor() else { return }; let s = sign(&c); if s == self.shown { return; } self.shown = s; let own = s != self.arrow;
        at_once(|| { self.mark.setHidden(own); self.glyph.setHidden(!own); if own { let i = c.image(); unsafe { self.glyph.setContents(Some(&i.layerContentsForContentsScale(K))); } self.glyph.setFrame(CGRect::new(CGPoint::new(HALF - s[2], HALF - s[1] + s[3]), CGSize::new(s[0], s[1]))); } });
    }
    pub fn point(&mut self, a: Arrow) {
        let d = CGMainDisplayID(); if a == Arrow::Own { if self.gone { CGDisplayShowCursor(d); self.gone = false; } } else if !self.gone && *READY { self.gone = CGDisplayHideCursor(d) == CGError::Success; }
        self.dotted = a == Arrow::Dot; self.dot.setAlphaValue(if self.dotted { 1.0 } else { 0.0 });
    }
    pub fn scale(&self) -> f64 { K }
    /// Of the screen it is on, or else of the nearest one.
    pub fn room(&self, x: i32, y: i32) -> [i32; 4] {
        let (x, y) = (x as f64 / K, top() - y as f64 / K); let far = |r: CGRect| (r.min().x - x).max(x - r.max().x).max(0.0).hypot((r.min().y - y).max(y - r.max().y).max(0.0));
        let r = NSScreen::screens(main_thread()).iter().min_by(|a, b| far(a.frame()).total_cmp(&far(b.frame()))).map(|s| s.visibleFrame()).unwrap_or_default(); [r.min().x, top() - r.max().y, r.max().x, top() - r.min().y].map(|v| (v * K) as i32)
    }
    pub fn volume(&self) -> Option<f32> {
        fn ask<T: Default>(of: u32, what: u32, scope: u32) -> Option<T> { let mut v = T::default(); let mut n = size_of::<T>() as u32; let mut a = AudioObjectPropertyAddress { mSelector: what, mScope: scope, mElement: kAudioObjectPropertyElementMain }; (unsafe { AudioObjectGetPropertyData(of, NonNull::from(&mut a), 0, null(), NonNull::from(&mut n), NonNull::from(&mut v).cast()) } == 0).then_some(v) }
        let d: u32 = ask(kAudioObjectSystemObject as u32, kAudioHardwarePropertyDefaultOutputDevice, kAudioObjectPropertyScopeGlobal)?; let v = ask(d, u32::from_be_bytes(*b"vmvc"), kAudioDevicePropertyScopeOutput)?;
        if ask(d, kAudioDevicePropertyMute, kAudioDevicePropertyScopeOutput) == Some(1u32) { Some(0.0) } else { Some(v) }
    }
    pub fn layer(&mut self, clickable: bool) -> Result<Layer, Fail> { Ok(Layer::new(clickable)) }
    /// Puts them right behind each other, the first on top.
    pub fn stack(&self, l: &[&Layer]) { for (i, x) in l.iter().enumerate() { if i == 0 { x.show(true); } else { x.w.orderWindow_relativeTo(NSWindowOrderingMode::Below, l[i - 1].w.windowNumber()); } } }
}
impl Drop for Desktop {
    fn drop(&mut self) { self.point(Arrow::Own); self.dot.orderOut(None); for e in &self.ears { unsafe { NSEvent::removeMonitor(e); } } let c = NSWorkspace::sharedWorkspace().notificationCenter(); for e in &self.eyes { unsafe { c.removeObserver((**e).as_ref()); } } }
}
/// Every open menu is a window of the same height above the others.
fn menu_open() -> bool {
    let Some(l) = CGWindowListCopyWindowInfo(CGWindowListOption::OptionOnScreenOnly, 0) else { return false }; let l = unsafe { &*(CFRetained::as_ptr(&l).as_ptr() as *const NSArray<NSDictionary<NSString, AnyObject>>) };
    l.iter().any(|d| d.objectForKey(ns_string!("kCGWindowLayer")).and_then(|n| n.downcast::<NSNumber>().ok()).is_some_and(|n| n.integerValue() == 101))
}

/// For the tests: moves the real pointer and presses real buttons, so only for a machine nobody is using.
pub struct Hands { pub w: i32, pub h: i32, held: Cell<u32> }
impl Hands {
    pub fn new() -> Hands { let z = CGDisplayBounds(CGMainDisplayID()).size; Hands { w: (z.width * K) as i32, h: (z.height * K) as i32, held: Cell::new(0) } }
    fn send(&self, e: Option<CFRetained<CGEvent>>) { CGEvent::post(CGEventTapLocation::HIDEventTap, e.as_deref()); }
    fn mouse(&self, kind: CGEventType, (x, y): (i32, i32), b: u32) { self.send(CGEvent::new_mouse_event(None, kind, CGPoint::new(x as f64 / K, y as f64 / K), match b { 3 => CGMouseButton::Right, 2 => CGMouseButton::Center, _ => CGMouseButton::Left })); }
    pub fn go(&self, x: i32, y: i32) { let b = self.held.get(); self.mouse(match b { 0 => CGEventType::MouseMoved, 1 => CGEventType::LeftMouseDragged, 3 => CGEventType::RightMouseDragged, _ => CGEventType::OtherMouseDragged }, (x, y), b); }
    /// 1 left, 2 middle, 3 right
    pub fn press(&self, b: u32, down: bool) { self.held.set(if down { b } else { 0 }); self.mouse(match (b, down) { (1, true) => CGEventType::LeftMouseDown, (1, _) => CGEventType::LeftMouseUp, (3, true) => CGEventType::RightMouseDown, (3, _) => CGEventType::RightMouseUp, (_, true) => CGEventType::OtherMouseDown, _ => CGEventType::OtherMouseUp }, self.at(), b); }
    pub fn scroll(&self) { self.send(CGEvent::new_scroll_wheel_event2(None, CGScrollEventUnit::Line, 1, -1, 0, 0)); }
    /// The letter a.
    pub fn key(&self) { for down in [true, false] { self.send(CGEvent::new_keyboard_event(None, 0, down)); } }
    pub fn at(&self) -> (i32, i32) { pointer() }
    /// Changes when the arrow is hidden.
    pub fn pointer(&self) -> Vec<u8> { vec![arrow_visible() as u8] }
    pub fn dotted(&self) -> bool { true }
    pub fn screen(&self) -> Pixmap { let p = crate::model::folder().join("screen.png"); _ = std::process::Command::new("screencapture").arg("-x").arg(&p).status(); Pixmap::load_png(p).unwrap_or_else(|_| Pixmap::new(1, 1).unwrap()) }
}
