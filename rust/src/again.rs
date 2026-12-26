//! There is never a second one: starting the program again opens the window of the one that is running. And how the system ends it.
use std::fs::{File, OpenOptions, TryLockError};
use std::io::{Read, Write};
use std::sync::OnceLock;

static ONLY: OnceLock<File> = OnceLock::new();        // locked as long as the program runs
/// False when there is one already; it has been told to open its window.
pub fn first() -> bool {
    let Ok(mut f) = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(crate::model::folder().join("running")) else { return true };
    match f.try_lock() {
        Ok(()) => { _ = f.set_len(0); _ = write!(f, "{}", std::process::id()); _ = ONLY.set(f); true }
        Err(TryLockError::WouldBlock) => { let mut s = String::new(); _ = f.read_to_string(&mut s); knock(&s); false }
        Err(TryLockError::Error(_)) => true,        // a disk that cannot lock
    }
}
/// Its number is only there while it holds the lock, so it is really ours.
#[cfg(unix)]
fn knock(pid: &str) { if let Some(p) = pid.trim().parse::<i32>().ok().filter(|p| *p > 1) { unsafe { libc::kill(p, libc::SIGUSR1); } } }
#[cfg(windows)]
fn knock(_: &str) { crate::os::knock(); }

#[cfg(unix)]
fn signals() -> libc::sigset_t { unsafe { let mut s = std::mem::zeroed(); libc::sigemptyset(&mut s); for n in [libc::SIGTERM, libc::SIGINT, libc::SIGHUP, libc::SIGUSR1] { libc::sigaddset(&mut s, n); } s } }
/// Before the first thread, so that every thread leaves them alone.
#[cfg(unix)]
pub fn hold() { unsafe { libc::pthread_sigmask(libc::SIG_BLOCK, &signals(), std::ptr::null_mut()); } }
#[cfg(unix)]
pub fn listen(open: impl Fn() + Send + 'static, quit: impl Fn() + Send + 'static) {
    _ = std::thread::Builder::new().name("signals".into()).stack_size(128 << 10).spawn(move || { let (s, mut n) = (signals(), 0); while unsafe { libc::sigwait(&s, &mut n) } == 0 { if n == libc::SIGUSR1 { open() } else { quit() } } });
}
#[cfg(windows)]
pub fn listen(open: impl Fn() + Send + 'static, _quit: impl Fn() + Send + 'static) { crate::os::listen_for_knocks(open); }
