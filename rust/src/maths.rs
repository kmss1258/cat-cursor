use std::cell::Cell;
use std::ops::{Add, AddAssign, Mul, Sub};

pub use std::f32::consts::PI;

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct V3 { pub x: f32, pub y: f32, pub z: f32 }
pub const fn v3(x: f32, y: f32, z: f32) -> V3 { V3 { x, y, z } }
impl Add for V3 { type Output = V3; fn add(self, b: V3) -> V3 { v3(self.x + b.x, self.y + b.y, self.z + b.z) } }
impl Sub for V3 { type Output = V3; fn sub(self, b: V3) -> V3 { v3(self.x - b.x, self.y - b.y, self.z - b.z) } }
impl Mul<f32> for V3 { type Output = V3; fn mul(self, k: f32) -> V3 { v3(self.x * k, self.y * k, self.z * k) } }
impl AddAssign for V3 { fn add_assign(&mut self, b: V3) { *self = *self + b; } }
impl V3 {
    pub fn len(self) -> f32 { (self.x * self.x + self.y * self.y + self.z * self.z).sqrt() }
    pub fn unit(self) -> V3 { self * (1.0 / self.len()) }
    pub fn cross(self, b: V3) -> V3 { v3(self.y * b.z - self.z * b.y, self.z * b.x - self.x * b.z, self.x * b.y - self.y * b.x) }
    pub fn mix(self, b: V3, t: f32) -> V3 { self + (b - self) * t }
}

pub type V4 = [f32; 4];
pub const fn v4(v: V3, w: f32) -> V4 { [v.x, v.y, v.z, w] }

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct V2 { pub x: f32, pub y: f32 }
pub const fn v2(x: f32, y: f32) -> V2 { V2 { x, y } }

/// A place on the desktop, y up.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct P2 { pub x: f64, pub y: f64 }
pub const fn p2(x: f64, y: f64) -> P2 { P2 { x, y } }

pub fn sin(a: f32) -> f32 { a.sin() }
pub fn cos(a: f32) -> f32 { a.cos() }
/// Never panics, whichever way round the ends are.
pub fn clamp(x: f32, a: f32, b: f32) -> f32 { x.min(b).max(a) }
pub fn clamp01(x: f32) -> f32 { clamp(x, 0.0, 1.0) }
pub fn smooth(x: f32) -> f32 { let t = clamp01(x); t * t * (3.0 - 2.0 * t) }
pub fn frac(x: f32) -> f32 { x - x.floor() }
pub fn wrap_angle(a: f32) -> f32 { let x = a % (2.0 * PI); if x > PI { x - 2.0 * PI } else if x < -PI { x + 2.0 * PI } else { x } }

thread_local!(static SEED: Cell<u64> = Cell::new(std::time::UNIX_EPOCH.elapsed().map_or(1, |d| d.as_nanos() as u64) | 1));
fn next() -> u64 { SEED.with(|s| { let mut x = s.get(); x ^= x << 13; x ^= x >> 7; x ^= x << 17; s.set(x); x.wrapping_mul(0x2545F4914F6CDD1D) }) }
pub fn random(a: f64, b: f64) -> f64 { a + (b - a) * (next() >> 11) as f64 / (1u64 << 53) as f64 }
pub fn below(n: usize) -> usize { (next() >> 32) as usize % n }
pub fn pick<T: Copy>(l: &[T]) -> T { l[below(l.len())] }
