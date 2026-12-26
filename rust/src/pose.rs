use crate::maths::*;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Act { Idle, Walk, Run, Sit, Loading, Lie, Sleep, Wake, LeftPaw, RightPaw, BothPaws, Drag, Fall, Purr, Stretch, Meow, Roll }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EyeMode { Open = 0, Happy = 1, Closed = 2, Dizzy = 3 }
use Act::*;

/// When a raised paw comes down on the pointer.
pub const HIT: f32 = 0.17;
impl Act {
    pub fn label(self) -> &'static str {
        ["Idle", "Walk", "Run", "Sit", "Loading", "Lie down", "Sleep", "Wake up", "Left paw", "Right paw", "Both paws", "Drag", "Spin and fall", "Purr and turn", "Stretch", "Meow", "Roll"][self as usize]
    }
    /// Length of one play; None = lasts as long as the situation does.
    pub fn duration(self) -> Option<f32> {
        Some(match self { LeftPaw | RightPaw => 0.52, BothPaws => 0.6, Fall => 2.6, Purr => 2.0, Stretch => 1.3, Wake => 0.9, Meow => 1.1, _ => return None })
    }
    pub fn is_paw(self) -> bool { matches!(self, LeftPaw | RightPaw | BothPaws) }
}

/// Joint positions in cat space: x forward, y left, z up. Plain floats only, so the springs can walk over the memory.
#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Pose {
    pub hip: V3, pub chest: V3, pub head: V3, pub fl: V3, pub fr: V3, pub hl: V3, pub hr: V3, pub tail_base: V3,
    pub head_yaw: f32, pub head_pitch: f32, pub head_roll: f32, pub ear_back: f32, pub tail_up: f32, pub tail_curl: f32, pub tail_side: f32, pub tail_side_curl: f32,
    pub roll_x: f32, pub roll_y: f32, pub lift: f32, pub hip_r: f32, pub chest_r: f32, pub eye_open: f32, pub mouth: f32, pub tuck: f32, pub squash: f32, pub tail_wave: f32,
}
const N: usize = size_of::<Pose>() / 4;
const fn all(x: f32) -> V3 { v3(x, x, x) }
const ZERO: Pose = Pose { hip: all(0.0), chest: all(0.0), head: all(0.0), fl: all(0.0), fr: all(0.0), hl: all(0.0), hr: all(0.0), tail_base: all(0.0), head_yaw: 0.0, head_pitch: 0.0, head_roll: 0.0, ear_back: 0.0,
    tail_up: 0.0, tail_curl: 0.0, tail_side: 0.0, tail_side_curl: 0.0, roll_x: 0.0, roll_y: 0.0, lift: 0.0, hip_r: 0.0, chest_r: 0.0, eye_open: 0.0, mouth: 0.0, tuck: 0.0, squash: 0.0, tail_wave: 0.0 };
/// How fast each joint follows its target, and how much it swings past (1 = not at all). Loose parts swing most.
const SPEED: Pose = Pose {
    hip: all(1.0), chest: all(1.0), head: all(0.82), fl: all(1.5), fr: all(1.5), hl: all(1.5), hr: all(1.5), tail_base: all(1.0),
    head_yaw: 0.8, head_pitch: 0.8, head_roll: 0.7, ear_back: 0.95, tail_up: 0.55, tail_curl: 0.42, tail_side: 0.5, tail_side_curl: 0.4,
    roll_x: 0.8, roll_y: 0.8, lift: 1.0, hip_r: 1.0, chest_r: 1.0, eye_open: 2.0, mouth: 1.4, tuck: 1.2, squash: 0.9, tail_wave: 0.6 };
const CALM: Pose = Pose {
    hip: all(0.68), chest: all(0.68), head: all(0.55), fl: all(1.0), fr: all(1.0), hl: all(1.0), hr: all(1.0), tail_base: all(1.0),
    head_yaw: 0.6, head_pitch: 0.5, head_roll: 0.5, ear_back: 0.35, tail_up: 0.75, tail_curl: 0.7, tail_side: 0.5, tail_side_curl: 0.55,
    roll_x: 0.8, roll_y: 1.0, lift: 0.8, hip_r: 0.6, chest_r: 0.6, eye_open: 1.0, mouth: 0.7, tuck: 1.0, squash: 0.34, tail_wave: 1.0 };

impl Pose {
    pub const REST: Pose = Pose {
        hip: v3(-17.0, 0.0, 33.0), chest: v3(11.0, 0.0, 34.0), head: v3(23.0, 0.0, 58.0), fl: v3(13.0, 7.0, 5.0), fr: v3(13.0, -7.0, 5.0), hl: v3(-20.0, 7.5, 5.0), hr: v3(-20.0, -7.5, 5.0), tail_base: v3(-11.0, 0.0, 7.0),
        head_pitch: 0.24, tail_up: 0.98, tail_curl: 0.135, hip_r: 14.5, chest_r: 13.5, eye_open: 1.0, tail_wave: 0.1, ..ZERO };
    // Safe: a Pose is nothing but f32s in a row (repr(C), no padding).
    fn floats(&self) -> &[f32; N] { unsafe { &*(self as *const Pose as *const [f32; N]) } }
    fn floats_mut(&mut self) -> &mut [f32; N] { unsafe { &mut *(self as *mut Pose as *mut [f32; N]) } }

    /// Moves `a` towards `goal` as if every joint hung on a spring; `v` is how fast each is moving.
    pub fn spring(a: &mut Pose, v: &mut Pose, goal: &Pose, rate: f32, dt: f32) {
        let steps = ((dt * 240.0).ceil() as i32).max(1);
        let h = dt / steps as f32;
        let (x, u, g, s, c) = (a.floats_mut(), v.floats_mut(), goal.floats(), SPEED, CALM);
        let (s, c) = (s.floats(), c.floats());
        for _ in 0..steps {
            for i in 0..N { let w = rate * s[i]; u[i] = (u[i] + w * w * h * (g[i] - x[i])) / (1.0 + 2.0 * c[i] * w * h); x[i] += u[i] * h; }
        }
    }
    pub fn mix(mut self, b: &Pose, k: f32) -> Pose { for (x, y) in self.floats_mut().iter_mut().zip(b.floats()) { *x += (y - *x) * k; } self }
}

/// Everything that decides how one moment of an animation looks, so it can be stored and shown again.
#[derive(Clone, Copy)]
pub struct Cel { pub act: Act, pub t: f32, pub time: f32, pub phase: f32, pub roll_angle: f32, pub wind: f32, pub pose: Pose }

/// Turns "what the cat is doing" into a pose, blending smoothly between moves.
pub struct Animator {
    pub cel: Cel,                // wind lifts a cape: 0 hangs, 1 flies straight back; phase is the walk cycle
    motion: Pose,                // how fast every joint is moving
    pub turn_rate: f32, pub push: f32,  // set by the follower: turning speed, and speeding up (+) or braking (-)
    pub heading: f32,            // ground angle; 0 = right, -pi/2 = towards the viewer
    pub gait: f32,               // cycles per second, set by the follower
    pub held: bool,              // button still down: keep the paw on the ground
    pub roll_speed: f32, pub loudness: f32,
    pub biped: bool,             // stands on two legs: a chibi. Same joints, other poses; paws are hands and feet
    pub lifelike: bool,          // blinks and ear twitches at random moments
    blink_at: f32, twitch_at: f32,
    pub from: Act,               // the move before this one
}
impl std::ops::Deref for Animator { type Target = Cel; fn deref(&self) -> &Cel { &self.cel } }
impl std::ops::DerefMut for Animator { fn deref_mut(&mut self) -> &mut Cel { &mut self.cel } }

impl Default for Animator {
    fn default() -> Self {
        Animator { cel: Cel { act: Idle, t: 0.0, time: 0.0, phase: 0.0, roll_angle: 0.0, wind: 0.0, pose: Pose::REST }, motion: ZERO, turn_rate: 0.0, push: 0.0, heading: -2.3, gait: 1.3, held: false,
            roll_speed: 5.0, loudness: 0.7, biped: false, lifelike: true, blink_at: 2.0, twitch_at: 3.0, from: Idle }
    }
}

impl Animator {
    pub fn new(heading: f32, biped: bool) -> Animator { Animator { heading, biped, ..Default::default() } }
    pub fn finished(&self) -> bool { self.act.duration().is_some_and(|d| self.t >= d) }

    pub fn play(&mut self, a: Act) { if a != self.act { self.replay(a); } }
    pub fn replay(&mut self, a: Act) {
        // A kick of squash and stretch sells the change of move.
        let was = self.act;
        self.motion.squash += if was == Run && matches!(a, Idle | Walk) || was == Roll { -2.6 } else { match a {
            Run => -1.6, Sleep if was == Lie => 0.0, Sit | Sleep | Lie => -1.4, Meow | Purr => 1.8, BothPaws => 2.4, Stretch | Wake => 1.0, _ => 0.0 } };
        self.from = was; self.act = a; self.t = 0.0;
        if a == Roll { self.roll_angle = 0.0; }
    }
    pub fn seek(&mut self, x: f32) {
        self.t = x; self.time = x; self.phase = x * self.gait; self.roll_angle = x * self.roll_speed;
        self.wind = match self.act { Run => 1.0, Walk => 0.45, _ => 0.0 };
        self.pose = self.target(); self.motion = ZERO;
    }

    pub fn step(&mut self, dt: f32) {
        self.time += dt;
        let act = self.act;
        self.wind += (match act { Run => 1.0, Walk | Drag => 0.45, Fall => 0.7, _ => 0.0 } - self.wind) * (1.0 - (-7.0 * dt).exp());
        // While the button is held, freeze the tap at the moment of contact.
        if self.held && act.is_paw() && self.t > HIT + 0.09 { self.t = HIT + 0.09; } else { self.t += dt; }
        if let Some(d) = act.duration() { self.t = self.t.min(d); }
        self.phase = frac(self.phase + self.gait * dt);
        if act == Roll { self.roll_angle += self.roll_speed * dt; }
        if self.time > self.blink_at + 0.16 { self.blink_at = self.time + random(1.8, 4.5) as f32; }
        if self.time > self.twitch_at + 0.25 { self.twitch_at = self.time + random(2.5, 6.0) as f32; }
        let rate = match act { LeftPaw | RightPaw | BothPaws => 46.0, Walk | Run | Drag | Roll => 34.0, Sleep | Lie | Sit | Loading => 11.0, _ => 19.0 };
        // Whole-body rotations wrap, so unwind them before blending back.
        if act != Roll && self.pose.roll_y.abs() > PI { self.pose.roll_y = wrap_angle(self.pose.roll_y); self.motion.roll_y = 0.0; }
        let goal = self.target();
        Pose::spring(&mut self.cel.pose, &mut self.motion, &goal, rate, dt.min(0.05));
        let p = &mut self.cel.pose;
        if act == Roll { p.roll_y = goal.roll_y; self.motion.roll_y = 0.0; }
        p.squash = clamp(p.squash, -0.22, 0.2); p.eye_open = clamp01(p.eye_open); p.mouth = p.mouth.max(0.0); p.tuck = clamp01(p.tuck);
        p.ear_back = clamp(p.ear_back, -0.15, 1.0);
        if act != Roll { p.tail_up = p.tail_up.max(-0.35); p.tail_curl = p.tail_curl.max(-0.12); }
    }

    /// Extra turn on top of the heading (spinning, turning while purring).
    pub fn spin(&self) -> f32 {
        let t = self.t;
        match self.act {
            Purr => smooth(t / 2.0) * 2.0 * PI,
            Fall => smooth(t / 0.8) * 4.0 * PI,
            // Shows its front while the paw is up; with both paws it stays the way it was facing.
            LeftPaw | RightPaw => clamp(wrap_angle(-PI / 2.0 - self.heading), -0.7, 0.7) * smooth(t / 0.07) * (1.0 - smooth((t - HIT + 0.03) / 0.07)),
            _ => 0.0,
        }
    }
    pub(crate) fn view_side(&self) -> f32 { if cos(self.heading) <= 0.0 { 1.0 } else { -1.0 } }

    fn target(&self) -> Pose {
        let act = self.act;
        let mut p = if self.biped { self.person() } else { self.quadruped() };
        // At rest, look towards the person at the screen, and keep the resting tail on the visible side.
        let look = wrap_angle(-PI / 2.0 - self.heading);
        match act {
            Sit | Loading | Sleep | Lie => { p.head_yaw = clamp(look, -0.5, 0.5); p.tail_side *= self.view_side(); p.tail_side_curl *= self.view_side(); }
            Idle => { let far = if self.biped { 0.6 } else { 0.25 }; p.head_yaw = clamp(look, -far, far); }
            _ => {}
        }
        if matches!(act, Idle | Walk | Run) {
            let (lean, bend) = (self.push * 6.0, clamp(self.turn_rate * 0.09, -1.0, 1.0));
            p.chest.x -= lean * 0.4; p.head.x -= lean; p.head.z -= lean.abs() * 0.3; p.hip.z -= (-lean).max(0.0) * 0.6; p.ear_back += self.push.max(0.0) * 0.5;
            p.tail_up -= self.push * 0.12; p.tail_side -= bend * 0.8; p.tail_side_curl -= bend * 0.05;
            p.head_yaw += bend * 0.35; p.head_roll -= bend * 0.16; p.head.y += bend * 3.0; p.hip.y -= bend * 2.0;
        }
        if self.lifelike && matches!(act, Idle | Sit | Walk | Loading | Lie) {
            if self.time > self.blink_at { p.eye_open = 0.0; }
            if self.time > self.twitch_at { p.ear_back += 0.3; }
        }
        p
    }

    fn quadruped(&self) -> Pose {
        let (act, t, time, phase) = (self.act, self.t, self.time, self.phase);
        let mut q = Pose::REST;
        let p = &mut q;
        let breathe = sin(time * 2.4);
        match act {
            Idle | Purr | Meow | LeftPaw | RightPaw | BothPaws => {
                p.head.z += breathe * 0.7; p.chest.z += breathe * 0.4;
                p.tail_up += sin(time * 1.7) * 0.14; p.tail_curl += sin(time * 1.7 - 0.9) * 0.1; p.tail_side = sin(time * 1.1) * 0.3;
            }
            Walk => self.walk(p),
            Run => self.run(p),
            Sit => self.sit(p),
            Loading => { self.sit(p); p.head_roll = sin(time * 2.6) * 0.2; p.head.y = -sin(time * 2.6) * 2.5; }
            Sleep | Lie => if if act == Lie { t < 0.75 } else { t < 0.45 && self.from != Lie } { self.sit(p) } else { self.loaf(p) },
            Wake => if t < 0.12 { self.loaf(p) } else if t < 0.65 { bow(p) },
            Stretch => if t < 1.1 { bow(p); p.tail_up += sin(time * 6.0) * 0.1; },
            Drag => {
                self.walk(p);
                let (hl, hr) = (p.hl, p.hr);
                bow(p);
                p.hl = hl; p.hr = hr;
                p.hip = v3(-13.0, 0.0, 35.0); p.chest = v3(15.0, 0.0, 24.0); p.head = v3(25.0, 0.0, 41.0);
                p.fl = v3(32.0, 5.0, 7.0); p.fr = v3(32.0, -5.0, 7.0);
            }
            Roll => {
                p.hip = v3(-6.0, 0.0, 21.0); p.chest = v3(6.0, 0.0, 23.0); p.head = v3(9.0, 0.0, 27.0); p.hip_r = 18.5; p.chest_r = 18.0;
                p.fl = v3(12.0, 5.0, 11.0); p.fr = v3(12.0, -5.0, 11.0); p.hl = v3(3.0, 7.0, 7.0); p.hr = v3(3.0, -7.0, 7.0);
                p.head_pitch = -0.7; p.ear_back = 0.8; p.tuck = 1.0; p.tail_base = v3(-13.0, 0.0, -4.0); p.tail_up = -1.2; p.tail_curl = 0.62; p.tail_wave = 0.0;
                p.roll_y = self.roll_angle;
            }
            Fall => {
                p.tail_up = 0.5;
                if t < 0.8 { self.run(p); p.head.z += 4.0; }
                else if t < 2.15 {
                    let k = sin(time * 9.0) * 1.5;
                    p.roll_x = PI * 0.9; p.lift = 2.0;
                    p.hip = v3(-16.0, 0.0, 33.0); p.chest = v3(12.0, 0.0, 34.0); p.head = v3(34.0, 0.0, 37.0); p.head_pitch = -0.85; p.head_yaw = 0.35 * self.view_side();
                    p.fl = v3(14.0 + k, 8.0, 1.0); p.fr = v3(10.0 - k, -8.0, 1.0); p.hl = v3(-20.0 - k, 8.0, 1.0); p.hr = v3(-16.0 + k, -8.0, 1.0);
                    p.tail_up = 0.0; p.tail_curl = 0.02;
                } else { self.loaf(p); p.head.z += 8.0; }
            }
        }
        match act {
            LeftPaw | RightPaw | BothPaws => {
                let both = act == BothPaws;
                if t < HIT {    // stand up with the paw out to the side
                    p.hip = v3(-8.0, 0.0, 24.0); p.chest = v3(0.0, 0.0, 45.0); p.head = v3(8.0, 0.0, 68.0); p.hl = v3(-4.0, 9.0, 5.0); p.hr = v3(-4.0, -9.0, 5.0); p.tail_base = v3(-13.0, 0.0, -2.0);
                    p.fl = v3(14.0, 7.0, 33.0); p.fr = v3(14.0, -7.0, 33.0); p.squash = 0.05;
                    if both { p.lift = 9.0; }
                    if both || act == LeftPaw { p.fl = v3(9.0, 37.0, 60.0); }
                    if both || act == RightPaw { p.fr = v3(9.0, -37.0, 60.0); }
                } else if t < HIT + 0.23 {  // and slap it down on the pointer
                    p.chest = v3(16.0, 0.0, 26.0); p.head = v3(28.0, 0.0, 45.0); p.head_pitch = 0.05;
                    if both || act == LeftPaw { p.fl = v3(32.0, 4.0, 5.0); }
                    if both || act == RightPaw { p.fr = v3(32.0, -4.0, 5.0); }
                    p.tail_up = 1.5; p.squash = if both { -0.12 } else { -0.07 };
                }
            }
            Meow => {
                let k = smooth(t / 0.12) * (1.0 - smooth((t - 0.8) / 0.25));
                p.squash = 0.07 * k; p.head_pitch = 0.24 + 0.3 * k; p.head.z += 3.0 * k; p.mouth = k; p.ear_back = 0.35 * k;
            }
            Purr => {
                p.head.y = sin(time * 40.0) * 0.5; p.hip.y = -sin(time * 40.0) * 0.5; p.head_pitch = 0.22;
                p.fl += foot(phase, 3.0, 4.0); p.hr += foot(phase, 3.0, 4.0); p.fr += foot(phase + 0.5, 3.0, 4.0); p.hl += foot(phase + 0.5, 3.0, 4.0);
            }
            _ => {}
        }
        q
    }

    fn walk(&self, p: &mut Pose) {
        let (a, f, w) = (11.0, self.phase, self.phase * 2.0 * PI);
        p.fl += foot(f, a, 8.0); p.hr += foot(f + 0.08, a, 7.0); p.fr += foot(f + 0.5, a, 8.0); p.hl += foot(f + 0.58, a, 7.0);
        let bob = sin(w * 2.0) * 1.6;
        p.hip.z += bob; p.chest.z -= bob * 0.6; p.head.z -= bob * 0.5; p.head.x += sin(w * 2.0 + 0.6) * 0.9;
        p.hip.y = sin(w) * 1.2; p.chest.y = -sin(w);
        p.tail_up = 0.95 + sin(w * 2.0) * 0.07; p.tail_side = sin(w) * 0.32; p.tail_curl = 0.15; p.tail_wave = 0.14; p.squash = sin(w * 2.0 + 0.5) * 0.022; p.head_roll = sin(w) * 0.045;
    }
    fn run(&self, p: &mut Pose) {
        let w = self.phase * 2.0 * PI; let (s, c) = (sin(w), cos(w));
        p.hip = v3(-18.0 - s * 4.0, 0.0, 29.0 + c * 4.0); p.chest = v3(12.0 + s * 4.0, 0.0, 30.0 - c * 3.0); p.head = v3(27.0 + s * 3.0, 0.0, 50.0 - c * 2.5);
        p.lift = s.max(0.0) * 7.0;
        p.fl = v3(14.0 + s * 20.0, 6.0, 5.0 + c.max(0.0) * 9.0); p.fr = v3(14.0 + sin(w - 0.5) * 20.0, -6.0, 5.0 + cos(w - 0.5).max(0.0) * 9.0);
        p.hl = v3(-17.0 - s * 19.0, 6.5, 5.0 + (-c).max(0.0) * 7.0); p.hr = v3(-17.0 - sin(w - 0.4) * 19.0, -6.5, 5.0 + (-cos(w - 0.4)).max(0.0) * 7.0);
        p.squash = s * 0.05; p.tail_up = 0.6 + c * 0.2; p.tail_curl = 0.07 + s * 0.05; p.tail_wave = 0.16; p.ear_back = 0.35; p.hip_r = 13.5; p.chest_r = 12.5;
    }
    fn sit(&self, p: &mut Pose) {
        let time = self.time; let b = sin(time * 2.1);
        p.hip = v3(-8.0, 0.0, 17.0); p.chest = v3(4.0, 0.0, 38.0 + b * 0.5); p.head = v3(9.0, 0.0, 63.0 + b * 0.8); p.hip_r = 18.5 + b * 0.2; p.chest_r = 14.5;
        p.fl = v3(12.0, 5.0, 5.0); p.fr = v3(12.0, -5.0, 5.0); p.hl = v3(5.0, 11.0, 5.0); p.hr = v3(5.0, -11.0, 5.0);
        p.tail_base = v3(-13.0, 0.0, -10.0); p.tail_up = -0.1; p.tail_curl = 0.07 + sin(time * 1.3).max(0.0) * 0.09;
        p.tail_side = 0.85 + sin(time * 0.9) * 0.12; p.tail_side_curl = 0.25 + sin(time * 0.9 - 0.8) * 0.07; p.tail_wave = 0.0;
    }
    fn loaf(&self, p: &mut Pose) {
        let b = sin(self.time * 1.6);
        p.hip = v3(-12.0, 0.0, 15.0 + b * 0.5); p.chest = v3(6.0, 0.0, 14.0); p.head = v3(17.0, 3.0, 20.0 + b * 0.5); p.hip_r = 16.0 + b * 0.5; p.chest_r = 14.0;
        p.fl = v3(14.0, 7.0, 5.0); p.fr = v3(14.0, -7.0, 5.0); p.hl = v3(-6.0, 11.0, 5.0); p.hr = v3(-6.0, -11.0, 5.0);
        p.head_pitch = 0.1; p.head_roll = 0.13; p.tail_base = v3(-13.0, 0.0, -9.0); p.tail_up = 0.0; p.tail_curl = 0.0; p.tail_side = 1.0; p.tail_side_curl = 0.42; p.tail_wave = 0.0;
    }
}

impl Cel {
    pub fn eyes(&self) -> EyeMode {
        let t = self.t;
        match self.act {
            Sleep if t > 0.8 => EyeMode::Closed,
            Purr | Meow => EyeMode::Happy,
            Fall => EyeMode::Dizzy,
            Wake if t < 0.55 => EyeMode::Closed,
            Stretch if t > 0.35 && t < 0.95 => EyeMode::Closed,
            _ => EyeMode::Open,
        }
    }
}

pub fn foot(p: f32, amp: f32, lift: f32) -> V3 {
    let p = frac(p);
    if p < 0.55 { return v3(amp * (1.0 - 2.0 * p / 0.55), 0.0, 0.0); }
    let q = (p - 0.55) / 0.45;
    v3(amp * (-1.0 + 2.0 * smooth(q)), 0.0, lift * sin(PI * q))
}
fn bow(p: &mut Pose) {
    p.hip = v3(-14.0, 0.0, 37.0); p.chest = v3(15.0, 0.0, 19.0); p.head = v3(24.0, 0.0, 34.0); p.head_pitch = 0.2;
    p.fl = v3(35.0, 6.0, 5.0); p.fr = v3(35.0, -6.0, 5.0); p.tail_up = 1.2; p.tail_curl = 0.1;
}
