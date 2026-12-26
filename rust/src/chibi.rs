//! A little person: big head, short legs, long hair and a hat. Uses the same joints as the animals (fl and fr are hands, hl and hr are feet).
use crate::maths::*;
use crate::pose::{Act, Act::*, Animator, Pose, HIT, foot};
use crate::rig::{Part, Rig, T, Z, proj, rgb};

#[derive(Clone, Copy)]
enum Paint { Plain, Sock, Cuff, Crown, Under }

impl Rig<'_> {
    /// Colour and piece for the bones that follow.
    fn piece(&mut self, n: i32, c: V4) { self.tint = [c[0], c[1], c[2], n as f32]; }
    fn bone(&mut self, a: V3, ra: f32, b: V3, rb: f32) { self.add(a, ra, b, rb, Part::Body, 0.0, Z, T); }
    fn painted(&mut self, a: V3, ra: f32, b: V3, rb: f32, part: Part, k: f32, [t0, t1]: [f32; 2], p: Paint) { self.add(a, ra, b, rb, part, k, Z, [t0, t1, p as i32 as f32]); }
    fn floor(&self, mut v: V3, r: f32) -> V3 { if !self.rolling { v.z = v.z.max(r); } v }

    pub(crate) fn chibi(&mut self) {
        let (pose, s, time) = (self.pose, self.s, self.at.time);
        self.pivot = 36.0; self.hs = s.head; let hs = s.head; let (ink, navy, glove, gold) = (rgb(0x2B1B20), rgb(0x1E2A5A), rgb(0x4B2E28), rgb(0xF0BE4A));
        self.face(); let (f, u) = (self.f, self.u);
        const R: f32 = 24.0; let shut = 1.0 - pose.tuck * 0.4;

        // Head and hair are one piece. The hair hangs straight down, sways, and flies back when running.
        self.piece(1, s.fur.vec()); self.add(self.h(-1.0, 0.0, 0.0), R * hs, self.h(1.0, 0.0, -2.0), R * 0.98 * hs, Part::Head, 0.0, u, T);
        let len = 46.0 * s.tail * shut; let blow = self.at.wind.min(1.0);
        for i in -2..=2 {
            let wave = sin(time * (2.0 + 9.0 * blow) + i as f32 * 0.9); let side = i as f32 * 0.5; let root = self.h(-9.0 + 5.0 * side.abs(), side * 19.0, 0.0);
            let fall = v3(-0.10, side * 0.10 + pose.tail_side * 0.12, -1.0).mix(v3(-1.0, side * 0.25, -0.35), blow * 0.8).unit();
            let mid = self.floor(root + fall * (len * 0.5) + v3(-2.0, side * 5.0 + wave * 0.8, 0.0), 9.0);
            let end = self.floor(mid + (fall + v3(-0.05, side * 0.08, 0.18 * blow * wave)).unit() * (len * 0.5) + v3(0.0, wave * 1.6, 0.0), 7.0);
            let paint = if i > -2 && i < 2 { Paint::Under } else { Paint::Plain };
            self.painted(root, 13.0 * hs, mid, 11.0, Part::Tail, 9.0, [0.0, 1.0], paint); self.painted(mid, 11.0, end, 8.0, Part::Tail, 9.0, [0.0, 1.0], paint);
        }
        self.piece(2, s.fur.vec());
        for y in [1.0, -1.0] {
            let a = self.h(14.0, y * 18.0, 3.0); let b = self.floor(self.h(13.0, y * 20.5, -9.0), 5.0); let c = self.floor(b + v3(-1.0 - 7.0 * blow, y * -0.5, -11.0), 3.0);
            self.add(a, 2.4, b, 3.8, Part::Ear, 3.0, Z, T); self.add(b, 3.8, c, 0.8, Part::Ear, 3.0, Z, T);
        }
        self.piece(3, s.fur.vec()); self.add(self.h(9.0, -22.0, 13.0), 3.6, self.h(7.0, -27.0, 8.0), 2.6, Part::Ear, 0.0, Z, T);

        // A straw hat. It is pushed back further when the face is towards us, so that the brim frames it.
        let axis = (u - f * (0.12 + 0.56 * smooth(self.view_dir(f).z + 0.1))).unit(); let seat = self.h(0.0, 0.0, -1.0) + axis * (17.0 * hs); let brim = 35.0 * s.ears * hs * shut;
        self.piece(4, rgb(0xFBFAFF)); self.add(seat, brim, seat, brim, Part::Disc, 0.0, axis, T);
        self.piece(5, rgb(0xFFFFFF)); self.add(seat - axis * 3.0, 20.0 * hs, seat - axis * 2.0, 20.0 * hs, Part::Acc, 0.0, axis, [0.0, 1.0, Paint::Crown as i32 as f32]);

        // Dress: a small top and eight panels that make the skirt
        let up = (pose.chest - pose.hip).unit(); let fw = v3(0.0, 1.0, 0.0).cross(up).unit(); let g = s.chub;
        self.piece(6, s.fur2.vec()); self.bone(pose.chest, pose.chest_r * g, pose.hip, pose.hip_r * g);
        for i in 0..8 {
            let a = (i as f32 + 0.5) / 8.0 * 2.0 * PI; let sway = sin(time * 3.0 + i as f32) * 0.5 + 5.0 * blow * (-cos(a)).max(0.0); let dir = fw * cos(a) + v3(0.0, sin(a), 0.0);
            let hem = self.floor(pose.hip - up * (6.0 - sway * 0.7) + dir * (12.5 * g + sway), 4.2);
            self.add(pose.hip + up * 6.0 + dir * 5.0 * g, 5.0, hem, 4.2, Part::Body, 5.0, Z, T);
        }
        let front = fw * (pose.chest_r * g);
        self.piece(7, s.accessory_color.vec());
        self.bone(pose.chest + front * 0.75 + v3(0.0, -2.5, 0.0) + up * 3.0, 3.0, pose.hip + fw * (13.5 * g) + v3(0.0, -3.5, 0.0) - up * 0.5, 3.6);
        self.bone(pose.chest + v3(0.0, -7.0, 0.0) - fw * 2.0 + up * 4.0, 4.0, pose.hip - fw * (9.0 + 6.0 * blow) + v3(0.0, -13.0 * g, 0.0) + up * (2.0 + 5.0 * blow), 4.5);
        self.piece(8, navy); self.bone(pose.chest + front * 0.8 + v3(0.0, 3.0, 0.0) + up * 3.0, 2.0, pose.hip + fw * 9.0 * g + v3(0.0, 10.0 * g, 0.0) + up * 4.0, 1.8);
        self.piece(9, gold); let pin = pose.chest + front + up * 4.0 + fw; self.bone(pin, 2.3, pin, 2.2);
        let purse = pose.hip + fw * 11.5 * g + v3(0.0, 9.0 * g, 0.0) + up * 2.0; self.bone(purse, 1.9, purse - up * 1.5, 1.8);

        // Arms: a wide sleeve and a glove. Legs: a striped sock and a shoe.
        for (n, y, hand, foot) in [(10, 1.0, pose.fl, pose.hl), (14, -1.0, pose.fr, pose.hr)] {
            let sh = pose.chest + v3(0.0, y * 6.5 * g, 0.0) + up * 2.0; let elbow = sh.mix(hand, 0.5) + v3(-1.5, y * 1.5, 0.0); let wrist = elbow.mix(hand, 0.72);
            self.piece(n, s.fur2.vec()); self.painted(sh, 4.8, elbow, 5.6, Part::Foreleg, 2.0, [0.0, 0.5], Paint::Cuff); self.painted(elbow, 5.6, wrist, 6.2, Part::Forelow, 2.0, [0.5, 1.0], Paint::Cuff);
            self.piece(n + 1, glove); self.add(hand, 4.6, hand + (hand - elbow).unit() * 1.5, 4.2, Part::Foreleg, 0.0, Z, T);
            let root = pose.hip + v3(0.0, y * 5.2 * g, 0.0) - up * 3.0; let toe = foot + v3(4.0, 0.0, 0.0);
            self.piece(n + 2, rgb(0xFFFFFF)); self.painted(root, 5.6, foot + v3(0.0, 0.0, 1.5), 5.0, Part::Hindleg, 0.0, [0.0, 1.0], Paint::Sock);
            self.piece(n + 3, ink); self.add(foot, 5.0, toe, 4.8, Part::Paw, 0.0, Z, T);
            self.bones(&[sh, elbow, hand]); self.bones(&[root, foot, toe]);
        }

        let hc = proj(self.world(self.h(0.0, 0.0, -1.0)));
        self.uniforms(self.h(0.0, 0.0, -1.0), R * hs, ink, 0.0, false);
        self.o.ear_top = v2(hc.x, self.flat(seat + axis * 24.0).y.max(hc.y + 20.0)); self.o.paw = self.flat(self.reach() + v3(3.0, 0.0, -4.0));
        self.bones(&[pose.hip, pose.chest, pose.head, seat + axis * 20.0]);
    }
}

impl Animator {
    /// The chibi's version of every move.
    pub(crate) fn person(&self) -> Pose {
        let (act, t, time, phase) = (self.act, self.t, self.time, self.phase);
        let (b, w) = (sin(time * 2.4), phase * 2.0 * PI);
        let mut p = Pose {
            hip: v3(0.0, 0.0, 21.0), chest: v3(0.0, 0.0, 34.0 + b * 0.3), head: v3(1.0, 0.0, 62.0 + b * 0.7), fl: v3(3.0, 16.0, 20.0 + b * 0.5), fr: v3(3.0, -16.0, 20.0 + b * 0.5), hl: v3(0.0, 6.0, 4.8), hr: v3(0.0, -6.0, 4.8),
            head_pitch: 0.12, hip_r: 10.5, chest_r: 8.5, eye_open: 1.0, tail_side: sin(time * 1.3) * 0.5, ..Default::default() };
        let sit = |p: &mut Pose| { p.hip = v3(-3.0, 0.0, 12.0); p.chest = v3(-1.0, 0.0, 25.0 + b * 0.3); p.head = v3(2.0, 0.0, 52.5 + b * 0.7); p.hl = v3(17.0, 7.0, 5.0); p.hr = v3(17.0, -7.0, 5.0); p.fl = v3(13.0, 8.0, 15.0); p.fr = v3(13.0, -8.0, 15.0); };
        // On the tummy: chin on the hands and feet in the air when awake, flat out when asleep.
        let down = |p: &mut Pose, nap: bool| {
            let c = sin(time * 1.6); let n = |a: f32, b: f32| if nap { a } else { b }; let kick = 7.0 * sin(time * 3.4);
            p.hip = v3(-20.0, 0.0, 11.0); p.chest = v3(-7.0, 0.0, 13.0 + c * 0.4); p.head = v3(9.0, 0.0, n(24.0, 32.0) + c * 0.6); p.head_pitch = n(-0.05, 0.1); p.head_roll = n(0.32, 0.06); p.fl = v3(22.0, 13.0, n(5.0, 9.0)); p.fr = v3(22.0, -13.0, n(5.0, 9.0));
            p.hl = v3(-36.0, 6.0, n(5.0, 19.0 + kick)); p.hr = v3(-36.0, -6.0, n(5.0, 19.0 - kick)); p.hip_r = 10.0; p.tail_side = 0.0;
        };
        let reach = |p: &mut Pose| { p.fl = v3(16.0, 29.0, 60.0); p.fr = v3(16.0, -29.0, 60.0); p.head_pitch = 0.3; };
        let walk = |p: &mut Pose, a: f32| {
            p.hl += foot(phase, a, 5.0); p.hr += foot(phase + 0.5, a, 5.0); p.lift = sin(w).abs() * 1.6; p.hip.y = sin(w) * 1.3; p.head.y = -sin(w) * 1.2; p.head_roll = sin(w) * 0.07;
            p.fl.x -= cos(w) * a * 0.8; p.fr.x += cos(w) * a * 0.8; p.squash = sin(w * 2.0) * 0.025; p.tail_side = sin(w) * 0.8;
        };
        match act {
            Idle => {}
            Walk => walk(&mut p, 9.0),
            Run => {    // leaning in, arms flung back
                p.hip = v3(-3.0, 0.0, 22.0); p.chest = v3(4.0, 0.0, 34.0); p.head = v3(10.0, 0.0, 60.0 - cos(w * 2.0)); p.head_pitch = 0.05; p.hl += foot(phase, 17.0, 10.0); p.hr += foot(phase + 0.5, 17.0, 10.0); p.lift = sin(w).abs() * 5.0; p.squash = sin(w * 2.0) * 0.045;
                p.fl = v3(-17.0, 15.0, 34.0 + sin(w * 2.0) * 2.5); p.fr = v3(-17.0, -15.0, 34.0 - sin(w * 2.0) * 2.5); p.head_roll = sin(w) * 0.06;
            }
            Drag => { walk(&mut p, 8.0); p.chest.x = 6.0; p.head.x = 12.0; p.head.z = 58.0; p.fl = v3(28.0, 5.0, 16.0); p.fr = v3(28.0, -5.0, 16.0); }
            Sit => sit(&mut p),
            Loading => { sit(&mut p); p.head_roll = sin(time * 2.6) * 0.17; p.head.y = -sin(time * 2.6) * 2.0; p.fr = v3(17.0, -9.0, 32.0); }
            Lie | Sleep => if if act == Lie { t < 0.6 } else { t < 0.4 && self.from != Lie } { sit(&mut p) } else { down(&mut p, act == Sleep) },
            Wake => if t < 0.12 { down(&mut p, true) } else if t < 0.6 { sit(&mut p); reach(&mut p); p.fl.z -= 9.0; p.fr.z -= 9.0; },
            Stretch => if t < 1.05 { reach(&mut p); p.lift = 2.0; p.squash = 0.07; p.head.y = sin(time * 6.0) * 1.5; },
            Purr => { p.fl = v3(21.0, 12.0, 47.0); p.fr = v3(21.0, -12.0, 47.0); p.lift = sin(time * 9.0).abs() * 4.0; p.head_roll = sin(time * 9.0) * 0.1; }     // hands on the cheeks, little hops
            Meow => {
                let k = smooth(t / 0.12) * (1.0 - smooth((t - 0.8) / 0.25));
                p.fl = p.fl.mix(v3(19.0, 27.0, 50.0), k); p.fr = p.fr.mix(v3(19.0, -27.0, 50.0), k); p.mouth = k; p.squash = 0.06 * k; p.head_pitch += 0.16 * k; p.lift = k * sin(t * 11.0).abs() * 3.0;
            }
            Roll => {   // a ball with a hat
                p.hip = v3(4.0, 0.0, 27.0); p.chest = v3(6.0, 0.0, 33.0); p.head = v3(3.0, 0.0, 40.0); p.head_pitch = -0.3; p.fl = v3(17.0, 12.0, 21.0); p.fr = v3(17.0, -12.0, 21.0); p.hl = v3(14.0, 7.0, 13.0); p.hr = v3(14.0, -7.0, 13.0); p.tuck = 1.0; p.roll_y = self.roll_angle;
            }
            Fall => {
                if t < 0.8 { p.fl = v3(0.0, 29.0, 42.0); p.fr = v3(0.0, -29.0, 42.0); p.hl.z += sin(t * 20.0).max(0.0) * 6.0; p.hr.z += (-sin(t * 20.0)).max(0.0) * 6.0; }
                else if t < 2.15 { let q = sin(time * 9.0) * 1.5; p.roll_y = -PI * 0.5; p.roll_x = 0.55 * self.view_side(); p.lift = -11.0; p.fl = v3(3.0, 27.0, 44.0 + q); p.fr = v3(3.0, -27.0, 44.0 - q); p.hl.x += 7.0 + q; p.hr.x += 5.0 - q; }
                else { sit(&mut p); }
            }
            LeftPaw | RightPaw | BothPaws => {
                let both = act == Act::BothPaws; let (l, r) = (both || act == LeftPaw, both || act == RightPaw);
                if t < HIT { p.squash = 0.05; p.lift = if both { 9.0 } else { 1.0 }; if l { p.fl = v3(21.0, 27.0, 60.0); } if r { p.fr = v3(21.0, -27.0, 60.0); } p.head_pitch = 0.2; }
                else if t < HIT + 0.23 { p.hip = v3(0.0, 0.0, 19.0); p.chest = v3(11.0, 0.0, 28.0); p.head = v3(18.0, 0.0, 52.0); p.head_pitch = -0.1; if l { p.fl = v3(32.0, 5.0, 7.0); } if r { p.fr = v3(32.0, -5.0, 7.0); } p.squash = if both { -0.1 } else { -0.06 }; }
            }
        }
        p
    }
}
