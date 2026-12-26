//! The cat's shader for each kind of graphics card, and what a frame needs before it can be drawn.
use crate::maths::*;
use crate::rig::{Frame, MOST, Prim, Uniforms};

#[cfg(not(windows))]
pub const HLSL: &str = include_str!("cat.hlsl");
/// The three languages are close enough that swapping some words does it. All leave smoothstep undefined when the edges run downwards, which HLSL's compiler happens to do right.
#[cfg(not(windows))]
fn swap(words: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(HLSL.len() + 2000);
    let body = HLSL.lines().filter(|l| !l.starts_with("float4 vs(") && !l.starts_with("cbuffer")).collect::<Vec<_>>().join("\n");
    let mut rest = body.as_str();
    while !rest.is_empty() {
        let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
        let n = if rest.starts_with(word) { rest.find(|c| !word(c)) } else { rest.find(word) }.unwrap_or(rest.len());
        let (w, r) = rest.split_at(n);
        out.push_str(words.iter().find(|x| x.0 == w).map_or(w, |x| x.1)); rest = r;
    }
    for hint in ["[loop]", "[unroll]", "[branch]"] { out = out.replace(hint, ""); }
    out.replace(" : SV_Position", "").replace(" : SV_Target", "")
}
#[cfg(target_os = "linux")]
pub fn glsl() -> String {
    let s = swap(&[("float2", "vec2"), ("float3", "vec3"), ("float4", "vec4"), ("lerp", "mix"), ("frac", "fract"), ("atan2", "atan"), ("smoothstep", "ramp")]);
    let (types, code) = s.split_at(s.find("float cross2").unwrap());
    format!("#version 330 core\nfloat ramp(float a, float b, float x) {{ float t = clamp((x - a) / (b - a), 0.0, 1.0); return t * t * (3 - 2 * t); }}\n{types}
layout(std140) uniform C0 {{ U u; }};\nlayout(std140) uniform C1 {{ Prim pr[{MOST}]; }};\n{code}\nuniform float high;\nout vec4 result;\nvoid main() {{ result = fs(vec4(gl_FragCoord.x, high - gl_FragCoord.y, 0, 1)); }}\n")
}
#[cfg(target_os = "macos")]
pub fn msl() -> String {
    let s = swap(&[("lerp", "mix"), ("frac", "fract"), ("smoothstep", "ramp")]).replace("out float3 ", "thread float3& ").replace("out float ", "thread float& ");
    let (types, code) = s.split_at(s.find("float cross2").unwrap());
    format!("#include <metal_stdlib>\nusing namespace metal;\n{types}
static float ramp(float a, float b, float x) {{ float t = clamp((x - a) / (b - a), 0.0, 1.0); return t * t * (3 - 2 * t); }}
struct Cat {{ constant U& u; constant Prim* pr;\n{code}\n}};
struct V {{ float4 at [[position]]; float2 uv; float4 color; }};
vertex float4 cat_v(uint i [[vertex_id]]) {{ float2 p = float2(i & 2, (i << 1) & 2); return float4(p * 2 - 1, 0, 1); }}
fragment float4 cat_f(float4 at [[position]], constant U& u [[buffer(0)]], constant Prim* pr [[buffer(1)]]) {{ Cat c{{u, pr}}; return c.fs(at); }}
struct In {{ packed_float2 at, uv; uchar4 color; }};
vertex V flat_v(uint i [[vertex_id]], constant In* in [[buffer(0)]], constant float2& size [[buffer(1)]]) {{ V v; v.at = float4(in[i].at.x / size.x * 2 - 1, 1 - in[i].at.y / size.y * 2, 0, 1); v.uv = in[i].uv; v.color = float4(in[i].color) / 255; return v; }}
fragment float4 flat_f(V v [[stage_in]], texture2d<float> t [[texture(0)]], sampler s [[sampler(0)]]) {{ return v.color * t.sample(s, v.uv); }}\n")
}

/// One corner of a flat triangle: pixels, place in the texture, and a colour that is already multiplied by its alpha. Laid out like egui's.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vertex { pub at: [f32; 2], pub uv: [f32; 2], pub color: [u8; 4] }
pub fn quad(x: f32, y: f32, w: f32, h: f32, alpha: f32) -> ([Vertex; 4], [u32; 6]) {
    let color = [(clamp01(alpha) * 255.0).round() as u8; 4];
    ([(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)].map(|(u, v)| Vertex { at: [x + w * u, y + h * v], uv: [u, v], color }), [0, 1, 2, 2, 1, 3])
}

/// A rectangle of pixels, y down: left, top, width, height.
pub type Area = [i32; 4];
pub fn overlap(a: Area, b: Area) -> Area { let (l, t) = (a[0].max(b[0]), a[1].max(b[1])); [l, t, ((a[0] + a[2]).min(b[0] + b[2]) - l).max(0), ((a[1] + a[3]).min(b[1] + b[3]) - t).max(0)] }

/// One cat, ready to be drawn.
pub struct Shot { pub u: Uniforms, pub prims: Vec<Prim>, pub area: Area }
/// `to` is where the picture goes, `ox`, `oy` the canvas point at its bottom left corner. None: nothing of it can be seen.
pub fn shot(f: Frame, to: Area, scale: f32, ox: f32, oy: f32, fade: f32) -> Option<Shot> {
    let Frame { mut prims, mut u, .. } = f;
    prims.truncate(MOST);
    let (dx, dy, base) = (to[0] as f32 / scale - ox, -oy, (to[1] + to[3]) as f32);
    u.view = [scale, base, prims.len() as f32, u.view[3]]; u.head_c[0] += dx; u.head_c[1] += dy; u.p3[3] = fade;
    // Only the part with something in it is drawn. 20 units are enough for the outline, its glow and the shadow.
    let (mut l, mut r, mut b, mut t) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
    for q in &mut prims {
        for v in [&mut q.a, &mut q.b] { v[0] += dx; v[1] += dy; }
        q.sh = [q.sh[0] + dx, q.sh[1] + dy, q.sh[2] + dx, q.sh[3] + dy];
        let w = q.a[3].max(q.b[3]) + 20.0;
        l = l.min(q.a[0].min(q.b[0]).min(q.sh[0]).min(q.sh[2]) - w); r = r.max(q.a[0].max(q.b[0]).max(q.sh[0]).max(q.sh[2]) + w);
        b = b.min((q.a[1].min(q.b[1]) - w).min(q.sh[1].min(q.sh[3]) - w / 2.1)); t = t.max((q.a[1].max(q.b[1]) + w).max(q.sh[1].max(q.sh[3]) + w / 2.1));
    }
    let (x, y) = ((l * scale) as i32, (base - t * scale) as i32);
    let area = overlap(to, [x, y, (r * scale) as i32 + 1 - x, (base - b * scale) as i32 + 1 - y]);
    (area[2] > 0 && area[3] > 0).then_some(Shot { u, prims, area })
}
