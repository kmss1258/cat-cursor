//! What only Windows does.
use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

use tiny_skia::Pixmap;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Media::Audio::{Endpoints::IAudioEndpointVolume, *};
use windows::Win32::Media::{timeBeginPeriod, timeEndPeriod};
use windows::Win32::System::Com::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows::Win32::System::Registry::*;
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Input::*;
use windows::Win32::UI::Shell::{Common::COMDLG_FILTERSPEC, *};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, w};

use crate::gpu::{Fail, Gpu};
use crate::overlay::{self, Arrow, Senses};
use crate::sounds::Wave;

/// Before anything else: every screen's real pixels.
pub fn setup() { unsafe { _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2); } }
pub fn speaker(w: &Wave, s: &[u8]) {
    unsafe {
        let f = WAVEFORMATEX { wFormatTag: WAVE_FORMAT_PCM as u16, nChannels: w.channels, nSamplesPerSec: w.rate, nAvgBytesPerSec: w.rate * w.channels as u32 * 2, nBlockAlign: w.channels * 2, wBitsPerSample: 16, cbSize: 0 };
        let mut o = HWAVEOUT::default(); if waveOutOpen(Some(&mut o), WAVE_MAPPER, &f, None, None, CALLBACK_NULL) != 0 { return; }      // no speakers
        let mut h = WAVEHDR { lpData: windows::core::PSTR(s.as_ptr() as *mut u8), dwBufferLength: s.len() as u32, ..Default::default() }; let n = size_of::<WAVEHDR>() as u32;
        if waveOutPrepareHeader(o, &mut h, n) == 0 && waveOutWrite(o, &mut h, n) == 0 { for _ in 0..s.len() as u32 / f.nAvgBytesPerSec.max(1) * 66 + 200 { if (&raw const h.dwFlags).read_unaligned() & WHDR_DONE != 0 { break; } std::thread::sleep(Duration::from_millis(15)); } }
        waveOutReset(o); waveOutUnprepareHeader(o, &mut h, n); waveOutClose(o);
    }
}

const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
/// Tests leave the real entry alone.
fn entry() -> PCWSTR { if crate::model::OWN.is_some() { w!("Cat Cursor test") } else { w!("Cat Cursor") } }
fn command() -> String { format!("\"{}\" --background", std::env::current_exe().unwrap_or_default().display()) }
pub fn at_login() -> bool {
    let mut b = [0u16; 1024]; let mut n = size_of_val(&b) as u32; if unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN, entry(), RRF_RT_REG_SZ, None, Some(b.as_mut_ptr() as _), Some(&mut n)) }.is_err() { return false; }
    String::from_utf16_lossy(&b[..n as usize / 2]).trim_end_matches('\0').eq_ignore_ascii_case(&command())
}
pub fn set_at_login(on: bool) -> std::io::Result<()> {
    let r = unsafe { if on { let s = HSTRING::from(command()); RegSetKeyValueW(HKEY_CURRENT_USER, RUN, entry(), REG_SZ.0, Some(s.as_ptr() as _), (s.len() as u32 + 1) * 2) } else { RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, entry()) } };
    if r.is_ok() || !on && r == ERROR_FILE_NOT_FOUND { Ok(()) } else { Err(std::io::Error::from_raw_os_error(r.0 as i32)) }
}
/// Year, month, day, day of the week from Sunday.
pub fn today() -> [i32; 4] { let t = unsafe { GetLocalTime() }; [t.wYear, t.wMonth, t.wDay, t.wDayOfWeek].map(|v| v as i32) }
pub fn window(el: &winit::event_loop::ActiveEventLoop, a: winit::window::WindowAttributes) -> Result<(winit::window::Window, Gpu), Fail> {
    use winit::platform::windows::WindowAttributesExtWindows; let w = el.create_window(a.with_no_redirection_bitmap(true))?; Ok((w, Gpu::offscreen()?))
}
impl crate::gpu::Window for winit::window::Window { fn hwnd(&self) -> HWND { use raw_window_handle::{HasWindowHandle, RawWindowHandle}; match self.window_handle().map(|h| h.as_raw()) { Ok(RawWindowHandle::Win32(h)) => HWND(h.hwnd.get() as _), _ => HWND::default() } } }
pub fn message(s: &str) { let s = HSTRING::from(s); std::thread::spawn(move || unsafe { MessageBoxW(None, &s, w!("Cat Cursor"), MB_ICONINFORMATION | MB_SETFOREGROUND) }); }
pub fn pick(done: impl FnOnce(PathBuf) + Send + 'static) {
    std::thread::spawn(move || {
        let ask = || -> windows::core::Result<PathBuf> { unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?; let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?; d.SetTitle(w!("Choose a picture"))?; d.SetFileTypes(&[COMDLG_FILTERSPEC { pszName: w!("Pictures"), pszSpec: w!("*.png;*.jpg;*.jpeg;*.gif;*.webp;*.bmp") }])?;
            d.Show(Some(GetForegroundWindow()))?; let n = d.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?; let p = n.to_string().unwrap_or_default().into(); CoTaskMemFree(Some(n.0 as _)); Ok(p)
        } };
        if let Ok(p) = ask() { done(p); }
    });
}
/// Gives memory back after the window has closed.
pub fn tidy() { unsafe { _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX); } }
/// Seconds of processor time this program has used.
pub fn cpu_time() -> f64 { let mut t = [FILETIME::default(); 4]; let [a, b, c, d] = &mut t; unsafe { _ = GetProcessTimes(GetCurrentProcess(), a, b, c, d); } t[2..].iter().map(|t| ((t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64) as f64 / 1e7).sum() }
/// Memory in use, in MB.
pub fn memory() -> u64 { let mut m = PROCESS_MEMORY_COUNTERS::default(); unsafe { _ = GetProcessMemoryInfo(GetCurrentProcess(), &mut m, size_of_val(&m) as u32); } m.WorkingSetSize as u64 >> 20 }

/// There once per user: whoever starts the program again rings it.
fn bell() -> HSTRING { format!("Local\\CatCursor.{}.open", std::env::var("USERNAME").unwrap_or_default().chars().filter(|c| c.is_alphanumeric()).collect::<String>()).into() }
pub fn knock() { unsafe { if let Ok(e) = OpenEventW(EVENT_MODIFY_STATE, false, &bell()) { _ = AllowSetForegroundWindow(ASFW_ANY); _ = SetEvent(e); _ = CloseHandle(e); } } }
pub fn listen_for_knocks(open: impl Fn() + Send + 'static) { _ = std::thread::Builder::new().name("knocks".into()).spawn(move || unsafe { let Ok(e) = CreateEventW(None, false, false, &bell()) else { return }; while WaitForSingleObject(e, INFINITE) == WAIT_OBJECT_0 { open(); } }); }
/// A second, sleeping copy of the program that gives the arrow back if the first one is killed.
pub fn start_guard() {
    restore(true);       // in case an earlier run was killed with the arrow still swapped
    if let Ok(e) = std::env::current_exe() { _ = std::process::Command::new(e).args(["--guard", &std::process::id().to_string()]).spawn(); }
}
pub fn guard(pid: &str) {
    unsafe {
        if let Ok(p) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid.parse().unwrap_or(0)) { WaitForSingleObject(p, INFINITE); _ = CloseHandle(p); }
        std::thread::sleep(Duration::from_millis(150)); match OpenEventW(SYNCHRONIZATION_SYNCHRONIZE, false, &bell()) { Ok(e) => _ = CloseHandle(e), Err(_) => restore(true) }       // a new start has already done it
    }
}

const IDS: [SYSTEM_CURSOR_ID; 2] = [OCR_NORMAL, OCR_APPSTARTING];      // the arrow, and the arrow with a spinner
static CHANGED: Mutex<bool> = Mutex::new(false);
/// Swaps Windows' arrow, system-wide, until it is given back.
fn replace(dot: bool, scale: f64) {
    let mut changed = CHANGED.lock().unwrap(); for id in IDS { unsafe { if let Ok(c) = cursor(dot, scale as f32) { if SetSystemCursor(c, id).is_err() { _ = DestroyCursor(c); } } } } *changed = true;       // Windows takes over the cursor it is given
}
/// Reloads the user's own set.
fn restore(force: bool) { let mut changed = CHANGED.lock().unwrap(); if *changed || force { *changed = unsafe { SystemParametersInfoW(SPI_SETCURSORS, 0, None, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) }.is_err(); } }
unsafe fn cursor(dot: bool, scale: f32) -> windows::core::Result<HCURSOR> { unsafe {
    let n = GetSystemMetrics(SM_CXCURSOR).max(32); let p = if dot { overlay::dot(n as u32, scale) } else { Pixmap::new(n as u32, n as u32).unwrap() }; let px: Vec<u8> = p.data().chunks_exact(4).flat_map(|c| [c[2], c[1], c[0], c[3]]).collect(); let mask = vec![255u8; ((n + 15) / 16 * 2 * n) as usize];
    let i = ICONINFO { fIcon: false.into(), xHotspot: n as u32 / 2, yHotspot: n as u32 / 2, hbmMask: CreateBitmap(n, n, 1, 1, Some(mask.as_ptr() as _)), hbmColor: CreateBitmap(n, n, 1, 32, Some(px.as_ptr() as _)) };
    let c = CreateIconIndirect(&i); _ = DeleteObject(i.hbmMask.into()); _ = DeleteObject(i.hbmColor.into()); c.map(|c| HCURSOR(c.0))
} }

/// What the windows of this thread heard since the last time.
#[derive(Clone, Copy, Default)]
struct Heard { left: u32, right: u32, other: u32, scroll: f64, events: u32, grabbed: bool, put_away: bool }
thread_local! { static HEARD: RefCell<Heard> = RefCell::default(); static SWAPPED: Cell<bool> = const { Cell::new(false) }; }
unsafe extern "system" fn hear(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    HEARD.with_borrow_mut(|o| match m {
        WM_LBUTTONDOWN => o.grabbed = true, WM_RBUTTONDOWN => o.put_away = true,       // only the yarn hears clicks
        WM_INPUT => unsafe {
            let mut r = RAWINPUT::default(); let mut n = size_of::<RAWINPUT>() as u32; if GetRawInputData(HRAWINPUT(l.0 as _), RID_INPUT, Some(&mut r as *mut _ as _), &mut n, size_of::<RAWINPUTHEADER>() as u32) as i32 <= 0 || r.header.dwType != RIM_TYPEMOUSE.0 { return; }
            o.events += 1; let b = r.data.mouse.Anonymous.Anonymous; let (f, s) = (b.usButtonFlags as u32, SWAPPED.get()); let (one, two) = ((f & RI_MOUSE_LEFT_BUTTON_DOWN != 0) as u32, (f & RI_MOUSE_RIGHT_BUTTON_DOWN != 0) as u32);
            o.left += if s { two } else { one }; o.right += if s { one } else { two }; o.other += (f & RI_MOUSE_MIDDLE_BUTTON_DOWN != 0) as u32; if f & (RI_MOUSE_WHEEL | RI_MOUSE_HWHEEL) != 0 { o.scroll += b.usButtonData as i16 as f64 / 120.0 * 6.0; }
        },
        _ => {}
    });
    if matches!(m, WM_LBUTTONDOWN | WM_RBUTTONDOWN) { return LRESULT(0); } unsafe { DefWindowProcW(h, m, w, l) }
}
fn create(ex: WINDOW_EX_STYLE, style: WINDOW_STYLE, parent: Option<HWND>) -> Result<HWND, Fail> {
    unsafe {
        let me = GetModuleHandleW(None)?.into(); let c = WNDCLASSW { lpfnWndProc: Some(hear), hInstance: me, hCursor: LoadCursorW(None, IDC_ARROW)?, lpszClassName: w!("CatCursorLayer"), ..Default::default() }; RegisterClassW(&c);       // fails harmlessly the second time
        Ok(CreateWindowExW(ex, c.lpszClassName, w!("Cat Cursor layer"), style, 0, 0, 1, 1, parent, None, Some(me), None)?)
    }
}

pub struct Layer { h: HWND, at: (i32, i32), size: (i32, i32) }
impl crate::gpu::Window for Layer { fn hwnd(&self) -> HWND { self.h } fn see_through(&self) -> bool { true } }
const STILL: SET_WINDOW_POS_FLAGS = SET_WINDOW_POS_FLAGS(SWP_NOACTIVATE.0 | SWP_NOOWNERZORDER.0 | SWP_NOSENDCHANGING.0);
impl Layer {
    fn new(clickable: bool) -> Result<Layer, Fail> {
        let through = if clickable { WINDOW_EX_STYLE(0) } else { WS_EX_LAYERED | WS_EX_TRANSPARENT };        // clicks fall through
        let h = create(WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | through, WS_POPUP, None)?; if !clickable { unsafe { SetLayeredWindowAttributes(h, COLORREF(0), 255, LWA_ALPHA)?; } } Ok(Layer { h, at: (i32::MIN, 0), size: (1, 1) })
    }
    pub fn size(&self) -> (i32, i32) { self.size }
    pub fn place(&mut self, x: i32, y: i32, w: i32, h: i32) { let now = ((x, y), (w, h)); if now != (self.at, self.size) { unsafe { _ = SetWindowPos(self.h, None, x, y, w, h, STILL | SWP_NOZORDER | SWP_NOCOPYBITS); } (self.at, self.size) = now; } }
    pub fn show(&self, on: bool) { unsafe { _ = ShowWindow(self.h, if on { SW_SHOWNA } else { SW_HIDE }); } }
    /// Windows always blends.
    pub fn cut(&self, _: &Pixmap) {}
}
impl Drop for Layer { fn drop(&mut self) { unsafe { _ = DestroyWindow(self.h); } } }

pub struct Desktop { pub now: Senses, ears: HWND, input: u32, busy: [HCURSOR; 2], sound: Option<IMMDeviceEnumerator> }
impl Desktop {
    pub fn open() -> Result<(Desktop, Gpu), Fail> {
        unsafe {
            _ = CoInitializeEx(None, COINIT_MULTITHREADED); timeBeginPeriod(1); let ears = create(WINDOW_EX_STYLE(0), WINDOW_STYLE(0), Some(HWND_MESSAGE))?;        // hears clicks and scrolling anywhere on the screen. It never registers for the keyboard.
            RegisterRawInputDevices(&[RAWINPUTDEVICE { usUsagePage: 1, usUsage: 2, dwFlags: RIDEV_INPUTSINK, hwndTarget: ears }], size_of::<RAWINPUTDEVICE>() as u32)?; HEARD.take();
            Ok((Desktop { now: Senses::default(), ears, input: 0, busy: [LoadCursorW(None, IDC_APPSTARTING)?, LoadCursorW(None, IDC_WAIT)?], sound: CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok() }, Gpu::offscreen()?))
        }
    }
    pub fn blends(&self) -> bool { true }
    /// Hears what happened since the last time.
    pub fn listen(&mut self, slow: bool) {
        let o = &mut self.now; let down = |k: VIRTUAL_KEY| unsafe { GetAsyncKeyState(k.0 as i32) } < 0;
        unsafe {
            let mut m = MSG::default(); while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() { DispatchMessageW(&m); }
            let mut p = POINT::default(); if GetCursorPos(&mut p).is_ok() { (o.x, o.y) = (p.x, p.y); } let s = SWAPPED.get(); (o.left, o.right, o.other) = (down(if s { VK_RBUTTON } else { VK_LBUTTON }), down(if s { VK_LBUTTON } else { VK_RBUTTON }), down(VK_MBUTTON));
            let h = HEARD.take(); o.left_clicks += h.left; o.right_clicks += h.right; o.other_clicks += h.other; o.scroll += h.scroll; o.grabbed |= h.grabbed; o.put_away |= h.put_away;
            // Something was typed if Windows saw input and the mouse did nothing.
            let mut i = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 }; _ = GetLastInputInfo(&mut i); if i.dwTime != self.input { self.input = i.dwTime; o.typed |= h.events == 0; }
            if !slow { return; }
            SWAPPED.set(GetSystemMetrics(SM_SWAPBUTTON) != 0); let mut c = CURSORINFO { cbSize: size_of::<CURSORINFO>() as u32, ..Default::default() }; o.busy = GetCursorInfo(&mut c).is_ok() && self.busy.contains(&c.hCursor);
            let mut g = GUITHREADINFO { cbSize: size_of::<GUITHREADINFO>() as u32, ..Default::default() }; o.menu = GetGUIThreadInfo(0, &mut g).is_ok() && g.flags.0 & (GUI_INMENUMODE.0 | GUI_POPUPMENUMODE.0) != 0;
            o.away = SHQueryUserNotificationState().is_ok_and(|q| q == QUNS_RUNNING_D3D_FULL_SCREEN);
        }
    }
    pub fn point(&mut self, a: Arrow) { if a == Arrow::Own { restore(false); } else { replace(a == Arrow::Dot, self.scale()); } }
    fn monitor(x: i32, y: i32) -> HMONITOR { unsafe { MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST) } }
    pub fn scale(&self) -> f64 { let (mut x, mut y) = (0, 0); if unsafe { GetDpiForMonitor(Self::monitor(self.now.x, self.now.y), MDT_EFFECTIVE_DPI, &mut x, &mut y) }.is_ok() && x > 0 { x as f64 / 96.0 } else { 1.0 } }
    pub fn room(&self, x: i32, y: i32) -> [i32; 4] { let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() }; unsafe { _ = GetMonitorInfoW(Self::monitor(x, y), &mut i); } let r = i.rcWork; [r.left, r.top, r.right, r.bottom] }
    pub fn volume(&self) -> Option<f32> { unsafe { let v: IAudioEndpointVolume = self.sound.as_ref()?.GetDefaultAudioEndpoint(eRender, eMultimedia).ok()?.Activate(CLSCTX_ALL, None).ok()?; if v.GetMute().ok()?.as_bool() { Some(0.0) } else { v.GetMasterVolumeLevelScalar().ok() } } }
    pub fn layer(&mut self, clickable: bool) -> Result<Layer, Fail> { Layer::new(clickable) }
    /// Puts them right behind each other, the first on top, above everything else on the screen.
    pub fn stack(&self, l: &[&Layer]) { let mut over = HWND_TOPMOST; for l in l { unsafe { _ = SetWindowPos(l.h, Some(over), 0, 0, 0, 0, STILL | SWP_NOMOVE | SWP_NOSIZE); } over = l.h; } }
    pub fn next_frame(&mut self) { if unsafe { DwmFlush() }.is_err() { std::thread::sleep(Duration::from_millis(15)); } }
}
impl Drop for Desktop { fn drop(&mut self) { restore(false); unsafe { _ = DestroyWindow(self.ears); timeEndPeriod(1); } } }

/// The shortcut that turns the cat on and off from anywhere: Ctrl + Alt + Shift + C.
pub fn hotkey(pressed: impl Fn() + Send + 'static) {
    _ = std::thread::Builder::new().name("shortcut".into()).spawn(move || unsafe {
        if RegisterHotKey(None, 1, MOD_NOREPEAT | MOD_ALT | MOD_CONTROL | MOD_SHIFT, 'C' as u32).is_err() { return; }      // another program has it
        let mut m = MSG::default(); while GetMessageW(&mut m, None, 0, 0).0 > 0 { if m.message == WM_HOTKEY { pressed(); } }
    });
}

/// For the tests: moves the real pointer and presses real buttons, so only for a machine nobody is using.
pub struct Hands { pub w: i32, pub h: i32 }
impl Hands {
    pub fn new() -> Hands { unsafe { Hands { w: GetSystemMetrics(SM_CXSCREEN), h: GetSystemMetrics(SM_CYSCREEN) } } }
    fn send(&self, x: i32, y: i32, data: i32, f: MOUSE_EVENT_FLAGS) { unsafe { SendInput(&[INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dx: x, dy: y, mouseData: data as u32, dwFlags: f, ..Default::default() } } }], size_of::<INPUT>() as i32); } }
    pub fn go(&self, x: i32, y: i32) { let k = |v: i32, n: i32| ((v as i64 * 65536 + 32768) / n as i64) as i32; self.send(k(x, self.w), k(y, self.h), 0, MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE); }
    /// 1 left, 2 middle, 3 right
    pub fn press(&self, b: u32, down: bool) { self.send(0, 0, 0, match (b, down) { (1, true) => MOUSEEVENTF_LEFTDOWN, (1, _) => MOUSEEVENTF_LEFTUP, (3, true) => MOUSEEVENTF_RIGHTDOWN, (3, _) => MOUSEEVENTF_RIGHTUP, (_, true) => MOUSEEVENTF_MIDDLEDOWN, _ => MOUSEEVENTF_MIDDLEUP }); }
    pub fn scroll(&self) { self.send(0, 0, -120, MOUSEEVENTF_WHEEL); }
    /// The letter a.
    pub fn key(&self) { for f in [KEYBD_EVENT_FLAGS(0), KEYEVENTF_KEYUP] { unsafe { keybd_event(b'A', 0x1E, f, 0); } } }
    pub fn at(&self) -> (i32, i32) { let mut p = POINT::default(); unsafe { _ = GetCursorPos(&mut p); } (p.x, p.y) }
    /// Changes when the arrow is swapped.
    pub fn pointer(&self) -> Vec<u8> { shot(64, 64, |dc| unsafe { if let Ok(c) = LoadCursorW(None, IDC_ARROW) { _ = DrawIconEx(dc, 0, 0, HICON(c.0), 64, 64, 0, None, DI_NORMAL); } }).take() }
    /// The dot is the arrow itself here, so there is nothing more to see than that it was swapped.
    pub fn dotted(&self) -> bool { true }
    pub fn screen(&self) -> Pixmap { shot(self.w, self.h, |to| unsafe { let dc = GetDC(None); _ = BitBlt(to, 0, 0, self.w, self.h, Some(dc), 0, 0, SRCCOPY | CAPTUREBLT); ReleaseDC(None, dc); }) }
}
/// What `draw` puts into a picture of Windows' own.
fn shot(w: i32, h: i32, draw: impl FnOnce(HDC)) -> Pixmap {
    let mut p = Pixmap::new(w as u32, h as u32).unwrap();
    unsafe {
        let dc = CreateCompatibleDC(None); let i = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() }; let mut bits: *mut c_void = std::ptr::null_mut();
        if let Ok(b) = CreateDIBSection(Some(dc), &i, DIB_RGB_COLORS, &mut bits, None, 0) {
            let old = SelectObject(dc, b.into()); draw(dc); _ = GdiFlush(); for (to, c) in p.data_mut().chunks_exact_mut(4).zip(std::slice::from_raw_parts(bits as *const u8, (w * h * 4) as usize).chunks_exact(4)) { to.copy_from_slice(&[c[2], c[1], c[0], 255]); }
            SelectObject(dc, old); _ = DeleteObject(b.into());
        }
        _ = DeleteDC(dc);
    }
    p
}
