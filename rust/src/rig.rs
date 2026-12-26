use crate::maths::*;
use crate::pose::{EyeMode, Pose};
use crate::style::{Accessory, Animal, Rgb, Style};

/// One rounded bone, already projected to the screen.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Prim {
    pub a: V4, pub b: V4,   // x, y, depth, radius
    pub sh: V4,             // shadow end points on the ground
    pub up: V4,             // "back of the cat" direction in view space, w = blend softness
    pub info: V4,           // part, t0, t1, which ear (1 or -1); for a chibi, how it is painted
    pub tint: V4,           // chibi only: its own colour, and the piece it belongs to. Pieces get an ink line between them
}
pub const MOST: usize = 100;
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Uniforms {
    pub view: V4, pub head_c: V4, pub head_f: V4, pub head_l: V4, pub head_u: V4, pub fur: V4, pub fur2: V4, pub eye: V4, pub pupil: V4, pub outline: V4, pub line: V4, pub inner: V4, pub acc: V4,
    pub p1: V4,             // pattern, outline width, eye mode, eye open
    pub p2: V4,             // mouth, spinner (-1 = none), nose, eye size
    pub p3: V4,             // shadow alpha, pupil size, animal, unused
}
#[derive(Clone, Copy, PartialEq)]
pub enum Part { Body = 0, Neck, Head, Foreleg, Forelow, Hindleg, Hindlow, Paw, Ear, Tail, Acc, White, Muzzle, Disc }

#[derive(Default)]
pub struct Frame { pub prims: Vec<Prim>, pub u: Uniforms, pub head: V2, pub ear_top: V2, pub paw: V2, pub bones: Vec<Vec<V2>> }

/// Canvas: 240 x 220 units, ground point of the cat at (120, 58), y up.
pub const CANVAS_W: f32 = 240.0;
pub const CANVAS_H: f32 = 220.0;
pub const ORIGIN_X: f32 = 120.0;
pub const ORIGIN_Y: f32 = 58.0;
const CAM_S: f32 = 0.42;    // camera looks down about 25 degrees
const CAM_C: f32 = 0.9075;
pub fn project_ground(x: f32, y: f32) -> V2 { v2(x, y * CAM_S) }

/// The parts of a moment that are not in the pose.
#[derive(Clone, Copy)]
pub struct Scene { pub heading: f32, pub eyes: EyeMode, pub spinner: f32, pub time: f32, pub shadow: f32, pub wind: f32, pub bones: bool }

pub(crate) const Z: V3 = v3(0.0, 0.0, 1.0);
pub(crate) const T: [f32; 3] = [0.0, 1.0, 0.0];     // t0, t1, side
pub(crate) struct Rig<'a> {
    pub o: Frame, pub pose: &'a Pose, pub s: &'a Style, pub at: Scene,
    ch: f32, sh: f32, cx: f32, sx: f32, cy: f32, sy: f32, pub rolling: bool, pub pivot: f32,
    pub f: V3, pub l: V3, pub u: V3, pub hs: f32, pub tint: V4,
}

pub fn build(pose: &Pose, s: &Style, at: Scene) -> Frame {
    let mut r = Rig {
        o: Frame { prims: Vec::with_capacity(80), ..Default::default() }, pose, s, at, ch: cos(at.heading), sh: sin(at.heading), cx: cos(pose.roll_x), sx: sin(pose.roll_x), cy: cos(pose.roll_y), sy: sin(pose.roll_y),
        rolling: pose.roll_x.abs() > 0.01 || pose.roll_y.abs() > 0.01, pivot: 23.0, f: Z, l: Z, u: Z, hs: 1.0, tint: [0.0; 4],
    };
    if s.is_chibi() { r.chibi() } else { r.animal() }
    r.o
}
pub(crate) fn proj(w: V3) -> V3 { v3(w.x + ORIGIN_X, w.y * CAM_S + w.z * CAM_C + ORIGIN_Y, -w.y * CAM_C + w.z * CAM_S) }
fn ground(w: V3) -> V2 { v2(w.x + w.z * 0.24 + ORIGIN_X, (w.y - w.z * 0.02) * CAM_S + ORIGIN_Y - 1.0) }
/// Points round a loop, first one left out: (cos, sin).
fn ring() -> impl Iterator<Item = (f32, f32)> { (1..=10).map(|i| { let a = i as f32 / 10.0 * 2.0 * PI; (cos(a), sin(a)) }) }

impl Rig<'_> {
    fn rot(&self, v: V3) -> V3 { if !self.rolling { return v; } let a = v3(v.x * self.cy + v.z * self.sy, v.y, -v.x * self.sy + v.z * self.cy); v3(a.x, a.y * self.cx - a.z * self.sx, a.y * self.sx + a.z * self.cx) }
    pub fn world(&self, mut q: V3) -> V3 {
        q.z -= self.pivot; q = self.rot(q); q.z += self.pivot;
        let k = self.pose.squash;
        q.x *= 1.0 - k * 0.5; q.y *= 1.0 - k * 0.5; q.z = q.z * (1.0 + k) + self.pose.lift;
        v3(q.x * self.ch - q.y * self.sh, q.x * self.sh + q.y * self.ch, q.z)
    }
    pub fn view_dir(&self, d: V3) -> V3 { let q = self.rot(d); let w = v3(q.x * self.ch - q.y * self.sh, q.x * self.sh + q.y * self.ch, q.z); v3(w.x, w.y * CAM_S + w.z * CAM_C, -w.y * CAM_C + w.z * CAM_S) }
    pub fn flat(&self, p: V3) -> V2 { let q = proj(self.world(p)); v2(q.x, q.y) }
    pub fn h(&self, f: f32, l: f32, u: f32) -> V3 { self.pose.head + (self.f * f + self.l * l + self.u * u) * self.hs }
    pub fn bones(&mut self, p: &[V3]) { if self.at.bones { let l = p.iter().map(|&q| self.flat(q)).collect(); self.o.bones.push(l); } }
    pub fn face(&mut self) {
        let p = self.pose;
        let (cyaw, syaw, cp, sp, cr, sr) = (cos(p.head_yaw), sin(p.head_yaw), cos(p.head_pitch), sin(p.head_pitch), cos(p.head_roll), sin(p.head_roll));
        self.f = v3(cyaw * cp, syaw * cp, sp); let l0 = v3(-syaw, cyaw, 0.0); let u0 = self.f.cross(l0);
        self.l = l0 * cr + u0 * sr; self.u = u0 * cr - l0 * sr;
    }
    /// Colours and switches for the shader. `c` is the middle of the face.
    pub fn uniforms(&mut self, c: V3, r: f32, line: V4, pattern: f32, nose: bool) -> V3 {
        let (s, at) = (self.s, self.at); let hc = proj(self.world(c));
        self.o.u = Uniforms {
            view: [0.0, 0.0, self.o.prims.len() as f32, at.time],
            head_c: v4(hc, r), head_f: v4(self.view_dir(self.f), 0.0), head_l: v4(self.view_dir(self.l), 0.0), head_u: v4(self.view_dir(self.u), 0.0),
            fur: s.fur.vec(), fur2: s.fur2.vec(), eye: s.eye.vec(), pupil: s.pupil.vec(), outline: s.outline.vec(), line, inner: s.inner.vec(), acc: s.accessory_color.vec(),
            p1: [pattern, 3.4 * s.outline_width, at.eyes as i32 as f32, self.pose.eye_open],
            p2: [self.pose.mouth, at.spinner, nose as i32 as f32, s.eye_size],
            p3: [0.17 * at.shadow, s.pupil_size, s.animal as i32 as f32, 0.0],
        };
        self.o.head = v2(hc.x, hc.y);
        hc
    }
    /// The hand or paw that is further forward.
    pub fn reach(&self) -> V3 { let p = self.pose; p.fl.mix(p.fr, clamp01((p.fr.x - p.fl.x) / 12.0 + 0.5)) }

    #[allow(clippy::too_many_arguments)]
    pub fn add(&mut self, a: V3, ra: f32, b: V3, rb: f32, part: Part, k: f32, up: V3, [t0, t1, side]: [f32; 3]) {
        let (wa, wb) = (self.world(a), self.world(b)); let (ga, gb) = (ground(wa), ground(wb));
        self.o.prims.push(Prim { a: v4(proj(wa), ra), b: v4(proj(wb), rb), sh: [ga.x, ga.y, gb.x, gb.y], up: v4(self.view_dir(up), k), info: [part as i32 as f32, t0, t1, side], tint: self.tint });
    }
    fn leg(&mut self, root: V3, paw: V3, front: bool) {
        let knee = root.mix(paw, 0.52) + v3(if front { -2.0 } else { 4.0 }, 0.0, 0.0); let foot = paw + v3(3.2, 0.0, 0.0);
        self.add(root, if front { 8.0 } else { 9.4 }, knee, 6.7, if front { Part::Foreleg } else { Part::Hindleg }, 6.0, Z, [0.0, 0.5, 0.0]);
        self.add(knee, 6.7, paw, 6.0, if front { Part::Forelow } else { Part::Hindlow }, 4.0, Z, [0.5, 1.0, 0.0]);
        self.add(paw, 6.2, foot, 6.0, Part::Paw, 2.0, Z, T);
        self.bones(&[root, knee, paw, foot]);
    }
    /// A band round the neck. Returns its middle, the way the neck goes, and forward.
    fn collar(&mut self, share: f32, r: f32, thick: f32) -> (V3, V3, V3) {
        let p = self.pose;
        let n = p.chest.mix(p.head, share); let f = (p.head - p.chest).unit(); let fw = (v3(f.z, 0.0, -f.x) + v3(0.001, 0.0, 0.0)).unit();
        let mut prev = n + fw * (r * 0.9);
        for (c, s) in ring() { let q = n + (fw * (c * 0.9) + v3(0.0, s, 0.0)) * r; self.add(prev, thick, q, thick, Part::Acc, 0.0, Z, T); prev = q; }
        (n, f, fw)
    }

    fn animal(&mut self) {
        use Part::*;
        let (pose, s, time, wind) = (self.pose, self.s, self.at.time, self.at.wind);
        // Torso
        let axis = (pose.chest - pose.hip).unit();
        let dorsal = (v3(-axis.z, 0.0, axis.x) + v3(0.0, 0.0, 0.001)).unit();
        let (hr, cr) = (pose.hip_r * s.chub, pose.chest_r * s.chub);
        self.add(pose.hip, hr, pose.chest, cr, Body, 0.0, dorsal, T);

        // Head
        self.face(); self.hs = s.head * 1.1; let hs = self.hs;
        let (f, u) = (self.f, self.u);
        let neck_end = pose.chest.mix(pose.head, 0.6);
        self.add(pose.chest, cr * 0.92, neck_end, 13.0 * hs, Neck, 9.0, dorsal, T);
        self.add(self.h(-1.5, 0.0, 2.0), 18.0 * hs, self.h(3.0, 0.0, -3.0), 16.0 * hs, Head, 8.0, u, T);
        match s.animal {
            Animal::Fox => self.add(self.h(8.0, 0.0, -6.0), 10.0 * hs, self.h(23.0, 0.0, -7.0), 3.2 * hs, Muzzle, 5.0, u, T),
            Animal::Dog => self.add(self.h(8.0, 0.0, -6.0), 10.0 * hs, self.h(19.0, 0.0, -7.0), 7.0 * hs, Muzzle, 5.0, u, T),
            Animal::Bear => self.add(self.h(8.0, 0.0, -6.0), 9.0 * hs, self.h(15.0, 0.0, -6.0), 7.0 * hs, Muzzle, 3.0, u, T),
            _ => {}
        }

        // Ears
        let (e, back) = (s.ears, pose.ear_back);
        for side in [1.0, -1.0] {
            match s.animal {
                Animal::Bunny => {
                    let flop = 0.12 + back * 0.7;
                    let (mid, tip) = (self.h(-3.0 - 18.0 * flop, side * 9.0, 12.0 + 22.0 * e), self.h(-4.0 - 46.0 * flop, side * (11.0 + 6.0 * flop), 10.0 + 46.0 * e * (1.0 - flop * 0.5)));
                    self.add(self.h(-1.0, side * 7.0, 11.0), 6.0, mid, 7.2, Ear, 5.0, f, [0.0, 0.5, side]);
                    self.add(mid, 7.2, tip, 3.6, Ear, 3.0, f, [0.5, 1.0, side]);
                }
                Animal::Bear => self.add(self.h(-2.0, side * 12.0, 12.0), 7.0 * e, self.h(-3.0 - 4.0 * back, side * 14.0, 17.0), 7.0 * e, Ear, 2.0, f, [0.0, 1.0, side]),
                Animal::Dog => {
                    let mid = self.h(-3.0 - 6.0 * back, side * 20.0, 6.0);
                    self.add(self.h(-2.0, side * 13.0, 12.0), 6.0, mid, 7.5 * e, Ear, 3.0, f, [0.0, 0.5, side]);
                    self.add(mid, 7.5 * e, self.h(-2.0 - 12.0 * back, side * 21.0, 6.0 - 15.0 * e), 6.0 * e, Ear, 2.0, f, [0.5, 1.0, side]);
                }
                _ => {  // Two bones, wide in the middle, for a leaf shape instead of a spike.
                    let tall = (24.0 - 6.0 * back) * e * (1.0 - pose.tuck * 0.55);
                    let (mid, tip) = (self.h(-2.5 - 4.0 * back, side * (11.0 + 2.0 * back), 9.0 + tall * 0.5), self.h(-4.0 - 11.0 * back, side * (13.0 + 6.0 * back), 9.0 + tall));
                    self.add(self.h(-2.0, side * 9.0, 7.0), 10.5, mid, 6.9, Ear, 6.0, f, [0.0, 0.5, side]);
                    self.add(mid, 6.9, tip, 1.5 + pose.tuck * 3.0, Ear, 5.0, f, [0.5, 1.0, side]);
                }
            }
        }

        for (y, paw) in [(1.0, pose.fl), (-1.0, pose.fr)] { self.leg(pose.chest + v3(0.0, y * 6.0, -3.0), paw, true); }
        for (y, paw) in [(1.0, pose.hl), (-1.0, pose.hr)] { self.leg(pose.hip + v3(-1.0, y * 7.0, -3.0), paw, false); }

        // Tail
        let mut tp = pose.hip + pose.tail_base; let (mut el, mut sd) = (pose.tail_up, pose.tail_side);
        let mut tail = vec![pose.hip, tp];
        if matches!(s.animal, Animal::Bunny | Animal::Bear) {
            let n = pose.hip + v3(-hr * 0.95, 0.0, 4.0);
            self.add(n, 7.0 * s.tail, n + v3(-1.0, 0.0, 1.0), 7.0 * s.tail, if s.animal == Animal::Bunny { White } else { Tail }, 1.0, Z, T);
        } else {
            const N: i32 = 18; let seg = 60.0 * s.tail * (1.0 - pose.tuck * 0.55) / N as f32;
            let rad = |t: f32| 5.2 - 2.2 * t + (s.fluff - 1.0) * 4.2 * sin(PI * (0.12 + t * 0.86).min(1.0)) + if t == 0.0 { 0.8 } else { 0.0 };
            for i in 0..N {
                let mut q = tp + v3(-cos(el) * cos(sd), cos(el) * sin(sd), sin(el)) * seg;
                if !self.rolling { q.z = q.z.max(4.5); }
                let (t0, t1) = (i as f32 / N as f32, (i + 1) as f32 / N as f32);
                self.add(tp, rad(t0), q, rad(t1), Tail, if i == 0 { 7.0 } else { 1.5 }, v3(-1.0, 0.0, 0.0), [t0, t1, 0.0]);
                tp = q; tail.push(q);
                // Curls more towards the tip, with a slow wave running down it.
                let w = i as f32 / (N - 1) as f32; let share = 7.0 / N as f32 * (0.55 + 0.9 * w);
                el += pose.tail_curl * 1.16 * share; sd += (pose.tail_side_curl + pose.tail_wave * sin(time * 3.2 - w * 3.4)) * share;
            }
        }

        // Accessories
        match s.accessory {
            Accessory::Collar | Accessory::Bow => {
                let r = 12.6 * s.chub.max(hs); let (n, f, fw) = self.collar(0.42, r, 2.6);
                let c = n + fw * (r + 2.5) - f;
                if s.accessory == Accessory::Collar { self.add(c - f * 2.5, 4.0, c - f * 3.0, 4.0, White, 0.0, Z, T); }
                else {
                    for y in [1.0, -1.0] { self.add(c + v3(0.0, y, 0.0), 1.6, c + v3(0.0, y * 8.5, 0.0) + f * 0.5, 5.0, Acc, 0.0, Z, T); }
                    self.add(c + fw * 2.0, 2.6, c + fw * 2.0, 2.5, White, 0.0, Z, T);
                }
            }
            Accessory::Cape => {    // Three soft strands from the shoulders, close enough to read as one cloth.
                let rear = (pose.hip - pose.chest).unit(); let n = pose.chest.mix(pose.head, 0.3);
                for y in [0.0, -1.0, 1.0] {
                    let flap = sin(time * (4.0 + 13.0 * wind) + y * 1.3) * (0.6 + 4.4 * wind);
                    let a = n + v3(-3.0, y * 7.0, 3.0); let b = pose.chest.mix(pose.hip, 0.55) + dorsal * (hr + 1.5 + 5.0 * wind) + v3(0.0, y * 9.0, flap * 0.4);
                    let mut c = pose.hip + dorsal * (hr + 0.5 + 9.0 * wind) + rear * (6.0 + 10.0 * wind) + v3(0.0, y * 12.0, flap);
                    let mut d = c + v3(-5.0, y * 2.0, -14.0).mix(v3(-19.0, y * 3.0, 3.0 - flap * 1.7), wind);
                    if !self.rolling { c.z = c.z.max(7.0); d.z = d.z.max(5.0); }
                    self.add(a, 5.0, b, 5.5, Acc, 3.0, Z, T); self.add(b, 5.5, c, 6.0, Acc, 3.0, Z, T); self.add(c, 6.0, d, 5.0, Acc, 3.0, Z, T);
                }
                self.collar(0.4, 12.4 * s.chub.max(hs), 2.8);
            }
            Accessory::Santa => {
                let tilt = sin(time * 2.0) * 2.0; let mut prev = self.h(1.0, 12.5, 14.5);
                for (c, s) in ring() { let q = self.h(1.0 - 10.0 * s, 12.5 * c, 14.5); self.add(prev, 3.6, q, 3.6, White, 0.0, Z, T); prev = q; }
                self.add(self.h(0.0, 0.0, 17.0), 11.5, self.h(-5.0, 4.0, 33.0), 5.5, Acc, 0.0, Z, T);
                self.add(self.h(-5.0, 4.0, 33.0), 5.5, self.h(-12.0, 14.0 + tilt, 34.0), 2.6, Acc, 1.0, Z, T);
                self.add(self.h(-13.0, 18.0 + tilt, 30.0), 4.8, self.h(-13.0, 18.0 + tilt, 30.1), 4.8, White, 0.0, Z, T);
            }
            Accessory::None => {}
        }

        let fur = s.fur.vec(); let dark = fur[0] * 0.3 + fur[1] * 0.59 + fur[2] * 0.11 < 0.25;
        let line = |x: f32| if dark { x + (1.0 - x) * 0.26 } else { x * 0.72 };
        let hc = self.uniforms(self.h(1.2, 0.0, 0.0), 19.0 * hs, [line(fur[0]), line(fur[1]), line(fur[2]), 1.0], s.pattern as i32 as f32, s.nose);
        self.o.ear_top = v2(hc.x, self.flat(self.h(-4.0, 13.0, 38.0)).y.max(self.flat(self.h(-4.0, -13.0, 38.0)).y));
        self.o.paw = self.flat(self.reach() + v3(5.0, 0.0, -4.0));
        self.bones(&tail);
        self.bones(&[pose.hip, pose.hip.mix(pose.chest, 0.5), pose.chest, neck_end, pose.head]);
        for y in [1.0, -1.0] { self.bones(&[pose.head, self.h(-2.0, y * 9.0, 14.0), self.h(-4.0, y * 13.0, 36.0)]); }
    }
}
pub(crate) fn rgb(c: u32) -> V4 { Rgb(c).vec() }
