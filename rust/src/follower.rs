use crate::maths::*;
use crate::pose::{Act, Act::*, Animator};
use crate::rig;

/// One frame of mouse state. The live app reads it from the system; the self-test feeds a script. y points up.
#[derive(Clone, Copy, Default)]
pub struct Mouse {
    pub p: P2,
    pub left: bool, pub right: bool, pub other: bool,                       // currently held
    pub left_clicks: u32, pub right_clicks: u32, pub other_clicks: u32,     // new presses since last frame
    pub scroll: f64,
    pub volume: Option<f32>,                                                // set when the volume just changed
    pub busy: bool, pub small: bool,
}

/// Decides what the cat does and where it stands. Position is the cat's feet.
pub struct Follower {
    pub anim: Animator,
    pub pos: P2,
    pub size: f64,              // points per rig unit
    pub allow_sleep: bool,
    pub shrink: f64, pub idle: f64, pub gap: f64,
    pub cue: Option<Act>,       // set for the one frame where a move with a sound begins
    pub demo: Option<Act>,      // a one-off move asked for by the window
    last: Option<P2>, trail: Option<P2>, down_at: Option<P2>,   // trail: dragged behind the pointer like a leash, so the cat faces where it is going
    velocity: f64, scroll_idle: f64, dir_x: f64, run_x: f64, run_start: f64, clock: f64, cooldown: f64, next_stretch: f64,
    wanted: f32, dragging: bool, resting: bool,
    reversals: Vec<(f64, f64)>,
}
impl Default for Follower {
    fn default() -> Self {
        Follower { anim: Animator::default(), pos: p2(400.0, 400.0), size: 1.0, allow_sleep: true, shrink: 1.0, idle: 0.0, gap: 0.0, cue: None, demo: None, last: None, trail: None, down_at: None,
            velocity: 0.0, scroll_idle: 9.0, dir_x: 0.0, run_x: 0.0, run_start: 0.0, clock: 0.0, cooldown: 0.0, next_stretch: 14.0, wanted: -2.3, dragging: false, resting: false, reversals: Vec::new() }
    }
}

impl Follower {
    pub fn new(size: f64) -> Follower { Follower { size, ..Default::default() } }
    /// Straight to sleep, without the wait. Any movement ends it.
    pub fn rest(&mut self) { self.idle = self.idle.max(7.0); self.next_stretch = f64::INFINITY; self.resting = true; }
    pub fn jump(&mut self, p: P2) { self.pos = p; self.last = Some(p); self.trail = None; }
    fn hit(&mut self, a: Act) { self.anim.replay(a); self.cue = Some(a); }

    pub fn step(&mut self, dt: f64, m: &Mouse) {
        self.clock += dt; self.cooldown -= dt; self.cue = None;
        let from = self.last.replace(m.p).unwrap_or(m.p);
        let (dx, was_idle) = (m.p.x - from.x, self.idle);
        let moved = dx.hypot(m.p.y - from.y);
        if moved > 0.2 || m.left_clicks + m.right_clicks + m.other_clicks > 0 || m.scroll != 0.0 { self.idle = 0.0; } else { self.idle += dt; }
        if self.idle < was_idle { self.next_stretch = random(12.0, 17.0); self.resting = false; }
        self.shrink += (if m.small { 0.62 } else { 1.0 } - self.shrink) * (1.0 - (-12.0 * dt).exp());
        let k = self.size * self.shrink; let act = self.anim.act;

        // Shake: several quick left-right reversals. Speed tells petting from shaking.
        if dx != 0.0 {
            if dx * self.dir_x < 0.0 {
                let took = self.clock - self.run_start;
                if self.run_x.abs() > 14.0 && took < 0.6 { self.reversals.push((self.clock, self.run_x.abs() / took.max(0.01))); }
                self.run_x = 0.0; self.run_start = self.clock;
            }
            if self.run_x == 0.0 { self.run_start = self.clock - dt; }
            self.run_x += dx; self.dir_x = dx;
        }
        let clock = self.clock;
        self.reversals.retain(|r| clock - r.0 <= 1.3);
        let mut shake = None;
        if self.reversals.len() >= 5 && self.cooldown <= 0.0 && !m.left {
            let mean = self.reversals.iter().map(|r| r.1).sum::<f64>() / self.reversals.len() as f64;
            shake = Some(if mean > 1100.0 { Fall } else { Purr }); self.reversals.clear(); self.cooldown = 3.0;
        }
        shake = self.demo.take().or(shake);

        // Where to look and stand: paws just behind the pointer.
        let dist = (m.p.x - self.pos.x).hypot(m.p.y - self.pos.y);
        let tail = *self.trail.get_or_insert(m.p); let (px, py) = (m.p.x - tail.x, m.p.y - tail.y); let (leash, reach) = (px.hypot(py), 12.0 * k);
        if leash > reach {
            self.trail = Some(p2(m.p.x - px / leash * reach, m.p.y - py / leash * reach));
            self.wanted = (py / 0.62).atan2(px) as f32;
        }
        // Settle facing the viewer, so the body never hides what the pointer is on for long.
        else if self.idle > 0.35 && !m.left && act != Fall && act != Purr { self.wanted = if cos(self.wanted) <= 0.0 { -2.35 } else { -0.8 }; }
        let locked = matches!(act, Fall | Purr) && !self.anim.finished();
        if !locked {
            let mut turn = wrap_angle(self.wanted - self.anim.heading);
            // Turn around through the front, so the face stays in view.
            if turn.abs() > 2.2 && sin(self.wanted) < 0.4 && sin(self.anim.heading + turn / 2.0) > 0.1 { turn -= if turn > 0.0 { 2.0 * PI } else { -2.0 * PI }; }
            let most = dt as f32 * 15.0; let now = clamp(turn * (1.0 - (-18.0 * dt).exp()) as f32, -most, most);
            self.anim.heading = wrap_angle(self.anim.heading + now);
            self.anim.turn_rate += (now / dt as f32 - self.anim.turn_rate) * (1.0 - (-20.0 * dt).exp()) as f32;
        } else { self.anim.turn_rate = 0.0; }
        let g = rig::project_ground(cos(self.anim.heading) * 33.0, sin(self.anim.heading) * 33.0);
        let (ex, ey) = (m.p.x - g.x as f64 * k - self.pos.x, m.p.y - (g.y as f64 * k - 1.0) - self.pos.y); let (err, mut speed) = (ex.hypot(ey), 0.0);
        self.gap = dist;
        if !locked || dist > 260.0 {
            let f = 1.0 - (-(if m.left { 22.0 } else { 11.0 }) * dt).exp();
            self.pos.x += ex * f; self.pos.y += ey * f; speed = err * f / dt;
        }
        let unit = speed / k;       // rig units per second
        let push = (unit - self.velocity) * (1.0 - (-9.0 * dt).exp()); self.velocity += push;
        self.anim.push = clamp((push / dt) as f32 / 2200.0, -1.0, 1.0);

        // Pick the move, most urgent first.
        self.anim.held = m.left || m.right || m.other;
        if m.left_clicks > 0 { self.down_at = Some(m.p); }
        if !m.left { self.down_at = None; self.dragging = false; } else if self.down_at.is_some_and(|d| (m.p.x - d.x).hypot(m.p.y - d.y) > 6.0) { self.dragging = true; }
        self.scroll_idle = if m.scroll != 0.0 { 0.0 } else { self.scroll_idle + dt };
        let moving = unit > 26.0 || err > 9.0 * k;
        if let Some(s) = shake {
            if s == Fall { self.anim.heading = if cos(self.anim.heading) <= 0.0 { -2.75 } else { -0.4 }; self.wanted = self.anim.heading; }
            self.hit(s);
        }
        else if m.left_clicks > 0 { self.hit(LeftPaw); }
        else if m.right_clicks > 0 { self.hit(RightPaw); }
        else if m.other_clicks > 0 { self.hit(BothPaws); }
        else if self.dragging { self.anim.play(Drag); }
        else if let Some(v) = m.volume {
            self.anim.loudness = v; self.hit(Meow);
            if act == Meow { self.anim.step(0.13); }        // already talking: skip the pop-in
        }
        else if act.duration().is_some() && !self.anim.finished() && !(moving && matches!(act, Stretch | Wake) && dist > 70.0 * k) {}
        else if self.scroll_idle < 0.32 && (m.scroll != 0.0 || act == Roll) { if act != Roll { self.cue = Some(Roll); } self.anim.play(Roll); }
        else if moving {
            if act == Sleep && self.anim.t > 3.0 && dist < 90.0 * k { self.anim.play(Wake); }
            else { self.anim.play(if unit > if act == Run { 190.0 } else { 260.0 } { Run } else { Walk }); }
        }
        else if m.busy { self.anim.play(Loading); }
        else if matches!(act, Sleep | Lie) && self.idle < 0.1 { self.anim.play(Wake); }
        else if self.resting || self.idle > 40.0 && self.allow_sleep { self.anim.play(Sleep); }
        else if self.idle > 25.0 && self.allow_sleep { self.anim.play(Lie); }
        else if self.idle > 6.0 { if self.idle > self.next_stretch { self.next_stretch = self.idle + random(14.0, 24.0); self.anim.replay(Stretch); } else { self.anim.play(Sit); } }
        else { self.anim.play(Idle); }

        self.anim.gait = if self.anim.act == Run { (unit / 120.0).clamp(2.0, 3.4) } else { (unit / 55.0).clamp(1.1, 2.6) } as f32;
        if m.scroll != 0.0 { self.anim.roll_speed = clamp(m.scroll.abs() as f32 * 1.1 + 4.0, 4.0, 16.0) * if m.scroll > 0.0 { -1.0 } else { 1.0 }; }
        self.anim.step(dt as f32);
    }
}
