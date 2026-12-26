//! Short sounds for what the cat does. The files are made by promo/sound.py and live inside the program.
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::pose::{Act, Act::*};
use crate::style::Animal;

macro_rules! waves { ($($n:literal)*) => { pub static ALL: &[(&str, &[u8])] = &[$(($n, include_bytes!(concat!("../../Sounds/", $n, ".wav")))),*]; } }
waves! { "tap" "tap2" "roll" "purr" "fall" "voice-cat" "voice-fox" "voice-bunny" "voice-bear" "voice-dog" "voice-picture" "voice-chibi" }

pub struct Wave { pub rate: u32, pub channels: u16, pub bits: u16, pub samples: &'static [u8] }
pub fn wave(b: &'static [u8]) -> Option<Wave> {
    let int = |b: &[u8], i: usize| Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?)); let mut b = b.get(12..)?; let mut w = Wave { rate: 0, channels: 0, bits: 0, samples: &[] };
    loop {
        let n = int(b, 4)? as usize; let (id, body) = (&b[..4], b.get(8..8 + n)?);
        if id == b"fmt " { w.channels = int(body, 0)?.to_be_bytes()[1] as u16; w.rate = int(body, 4)?; w.bits = (int(body, 12)? >> 16) as u16; }
        if id == b"data" { w.samples = body; return Some(w); }
        b = &b[8 + n..];
    }
}
fn name(a: Act, who: Animal) -> Option<&'static (&'static str, &'static [u8])> {
    let n = match a { LeftPaw | BothPaws => "tap", RightPaw => "tap2", Roll => "roll", Purr => "purr", Fall => "fall", Meow => return ALL.iter().find(|x| x.0.strip_prefix("voice-") == Some(who.name())), _ => return None };
    ALL.iter().find(|x| x.0 == n)
}

pub fn play(a: Act, who: Animal, volume: f64) {
    struct Busy { began: Vec<(&'static str, Instant)>, playing: usize }
    static BUSY: Mutex<Busy> = Mutex::new(Busy { began: Vec::new(), playing: 0 });
    let Some(&(n, file)) = name(a, who) else { return }; let mut b = BUSY.lock().unwrap(); let now = Instant::now();
    // Holding a volume key must not stutter.
    if b.playing >= 6 || !n.starts_with("tap") && b.began.iter().any(|x| x.0 == n && now - x.1 < Duration::from_millis(450)) { return; }
    b.began.retain(|x| x.0 != n); b.began.push((n, now)); b.playing += 1; drop(b);
    // Waking the speakers must never stall the cat.
    let t = std::thread::Builder::new().stack_size(256 << 10).spawn(move || {
        if let Some(w) = wave(file) {
            let s: Vec<u8> = w.samples.chunks_exact(2).flat_map(|c| ((i16::from_le_bytes([c[0], c[1]]) as f64 * volume) as i16).to_le_bytes()).collect(); crate::os::speaker(&w, &s);
        }
        BUSY.lock().unwrap().playing -= 1;
    });
    if t.is_err() { BUSY.lock().unwrap().playing -= 1; }
}
