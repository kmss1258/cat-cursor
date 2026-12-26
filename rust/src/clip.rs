use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::maths::*;
use crate::pose::{Act, Act::*, Animator, Cel};

/// The moves in the order the window shows them, and how each one is cut into frames.
pub const REEL: [Act; 16] = [Idle, Walk, Run, Sit, Loading, Lie, Sleep, Wake, LeftPaw, RightPaw, BothPaws, Fall, Purr, Stretch, Meow, Roll];
impl Act {
    pub fn frames(self) -> usize { match self { Idle | Sit | Sleep => 32, Loading | Lie | Wake | Stretch => 24, Run => 12, BothPaws => 20, Fall => 48, Purr => 40, Meow => 28, _ => 16 } }
    pub fn loops(self) -> bool { self.duration().is_none() && self != Lie }
    /// One play, or one turn of the loop.
    pub fn seconds(self) -> f32 {
        match self {
            Walk | Drag => 0.7,
            Run => 0.42, Sit => 2.99,
            Loading => 3.0 / 1.1,       // three turns of the spinner on the forehead
            Sleep => 2.7,               // one round of Zs
            Roll => 2.0 * PI / 5.0, Lie => 1.8, _ => self.duration().unwrap_or(3.7),
        }
    }
}

/// One move played through the real springs and written down, so it can be stepped, slowed and looped.
pub struct Clip { pub cels: Vec<Cel> }          // the last one is where the next round begins
pub const FACING: f32 = -3.0 * PI / 4.0;        // towards the viewer and a little to the left
pub const FLAT: f32 = -2.95;                    // sideways, so a cat on its back reads well
pub const QUIET: f32 = 0.2;                     // a small speech bubble
pub const FINE: usize = 4;                      // stored moments per shown frame, for smooth slow motion

static CACHE: Mutex<Option<HashMap<(Act, i32, bool), Arc<Clip>>>> = Mutex::new(None);

impl Clip {
    pub fn of(act: Act, heading: f32, biped: bool) -> Arc<Clip> {
        let mut c = CACHE.lock().unwrap();
        let cache = c.get_or_insert_default();
        if cache.len() > 40 { cache.clear(); }
        cache.entry((act, (heading * 100.0).round() as i32, biped)).or_insert_with(|| Arc::new(Clip::new(act, heading, biped))).clone()
    }
    /// The window is closed: nobody needs the recordings.
    pub fn forget() { *CACHE.lock().unwrap() = None; }
    pub fn at(&self, frame: f64) -> &Cel { &self.cels[((frame * FINE as f64 + 0.001).max(0.0) as usize).min(self.cels.len() - 1)] }

    fn new(act: Act, heading: f32, biped: bool) -> Clip {
        let mut a = Animator::new(heading, biped); a.lifelike = false;
        let n = act.frames() * FINE; let h = act.seconds() / n as f32;
        if act == Wake { a.play(Sleep); }
        for _ in 0..240 { a.step(1.0 / 120.0); }
        a.replay(act);
        if matches!(act, Walk | Drag | Run) { a.gait = 1.0 / act.seconds(); a.phase = 0.0; }
        let round = |a: &mut Animator| { let mut l = Vec::with_capacity(n + 1); l.push(a.cel); for _ in 0..n { a.step(h); l.push(a.cel); } l };
        if !act.loops() { return Clip { cels: round(&mut a) }; }
        // Let it settle, record two rounds, and fade the end of the second into the end of the first.
        for _ in 0..n * (5.0 / act.seconds()).ceil() as usize { a.step(h); }
        let before = round(&mut a); let mut cels = round(&mut a);
        for (i, c) in cels.iter_mut().enumerate() {
            let k = smooth((i as f32 / n as f32 - 0.7) / 0.3); let y = c.pose.roll_y;
            c.pose = c.pose.mix(&before[i].pose, k); c.pose.roll_y = y;
        }
        Clip { cels }
    }
}
