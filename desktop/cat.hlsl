// The Mac shader, in HLSL. Renderer.cs rewrites it into GLSL for Linux, so keep to what both understand.
struct Prim { float4 a, b, sh, up, info, tint; };
struct U { float4 view, headC, headF, headL, headU, fur, fur2, eye, pupil, outline, lineC, inner, acc, p1, p2, p3; };
cbuffer C0 : register(b0) { U u; };
cbuffer C1 : register(b1) { Prim pr[100]; };
float4 vs(uint i : SV_VertexID) : SV_Position { float2 p = float2(i & 2, (i << 1) & 2); return float4(p * 2 - 1, 0, 1); }

float cross2(float2 a, float2 b) { return a.x * b.y - a.y * b.x; }
// Exact distance to a capsule whose ends have different radii.
float cone(float2 p, float2 a, float2 b, float ra, float rb) {
    float2 ba = b - a; float l2 = dot(ba, ba), dr = ra - rb;
    if (l2 <= dr * dr + 1e-4) return min(length(p - a) - ra, length(p - b) - rb);
    float l = sqrt(l2); float2 d = ba / l, q = p - a; float2 w = float2(abs(cross2(d, q)), dot(d, q));
    float s = dr / l, c = sqrt(1 - s * s), k = dot(w, float2(-s, c));
    if (k < 0) return length(w) - ra;
    if (k > c * l) return length(w - float2(0, l)) - rb;
    return dot(w, float2(c, s)) - ra;
}
float smin(float a, float b, float k) { if (k < .01) return min(a, b); float h = max(k - abs(a - b), 0.0) / k; return min(a, b) - h * h * k * .25; }
float cover(float d, float aa) { return clamp(.5 - d / aa, 0.0, 1.0); }
// How far outside the box around a bone a point is. Cheaper than the distance, and never more than it.
float outside(float2 p, float2 a, float2 b, float r) { float2 d = max(min(a, b) - p, p - max(a, b)); return max(d.x, d.y) - r; }
// Distance to an ellipse: a few steps towards the nearest point, by way of the circle that fits the curve there.
float ellipse(float2 p, float a, float b) {
    p = abs(p); float2 t = float2(.7071, .7071);
    [unroll] for (int i = 0; i < 4; i++) { float2 e = float2((a * a - b * b) * t.x * t.x * t.x / a, (b * b - a * a) * t.y * t.y * t.y / b), q = p - e; t = clamp((q * length(float2(a, b) * t - e) / max(length(q), 1e-4) + e) / float2(a, b), 0.0, 1.0); t = t / max(length(t), 1e-4); }
    return length(p - float2(a, b) * t) * (length(p / float2(a, b)) < 1 ? -1.0 : 1.0);
}
// Distance to one bone, and there: how far along it (t), its depth (z) and which way it faces (n). A disc (part 13) is flat and faces `up`.
float shape(Prim q, float2 p, out float t, out float z, out float3 n) {
    if (int(q.info.x) == 13) {
        float2 v = p - q.a.xy, ax = normalize(q.up.xy + float2(1e-4, 0)); float flatness = max(abs(q.up.z), .07), front = q.up.z < 0 ? -1.0 : 1.0;
        float2 e = float2(dot(v, float2(-ax.y, ax.x)), dot(v, ax) / flatness); float le = max(length(e), 1e-3);
        t = le / q.a.w; float tip = q.a.w * length(q.up.xy); z = q.a.z + 1 + clamp(-dot(v, q.up.xy) / (flatness * front), -tip, tip); n = q.up.xyz * front;
        return ellipse(float2(e.x, e.y * flatness), q.a.w, q.a.w * flatness) - 1.3;
    }
    float2 ba = q.b.xy - q.a.xy; t = clamp(dot(p - q.a.xy, ba) / max(dot(ba, ba), 1e-3), 0.0, 1.0);
    float r = lerp(q.a.w, q.b.w, t); float2 off = p - lerp(q.a.xy, q.b.xy, t); float h = sqrt(max(r * r - dot(off, off), 0.0)); z = lerp(q.a.z, q.b.z, t) + h; n = float3(off, h) / r;
    return cone(p, q.a.xy, q.b.xy, q.a.w, q.b.w);
}
float line2(float2 p, float2 a, float2 b) { float2 q = p - a, d = b - a; return length(q - d * clamp(dot(q, d) / dot(d, d), 0.0, 1.0)); }

// The little person. Every bone has its own colour, and there is an ink line wherever one piece lies in front of another.
float4 person(float2 at) {
    float s = u.view.x, aa = 1.3 / s; float2 p = float2(at.x, u.view.y - at.y) / s; int count = int(u.view.z);
    float D = 1e3, S = 1e3, contact = 1e3, best = -1e4, nearest = 1e3, T = 0; float3 N = float3(0, 0, 1); int win = 0;
    [loop] for (int i = 0; i < count; i++) {
        Prim q = pr[i]; float r0 = max(q.a.w, q.b.w); float2 gy = float2(1, 2.1); bool disc = int(q.info.x) == 13;
        [branch] if (!disc && outside(p * gy, q.sh.xy * gy, q.sh.zw * gy, r0) < 20) { float ds = cone(p * gy, q.sh.xy * gy, q.sh.zw * gy, q.a.w * .85, q.b.w * .85); S = smin(S, ds, 6); if (int(q.info.x) == 7) contact = min(contact, ds); }
        [branch] if (outside(p, q.a.xy, q.b.xy, r0) < 20) {
            float t, z; float3 n; float d = shape(q, p, t, z, n); D = smin(D, d, disc ? 0.0 : q.up.w);
            if (d < 0 ? z > best : (best < -9e3 && d < nearest)) { win = i; T = t; N = n; if (d < 0) best = z; }
            nearest = min(nearest, d);
        }
    }
    Prim w = pr[win]; int part = int(w.info.x), paint = int(w.info.w); float along = lerp(w.info.y, w.info.z, T); float3 ink = u.lineC.rgb, col = w.tint.rgb;
    float ia = 1e3;
    [loop] for (int j = 0; j < count; j++) {
        Prim q = pr[j];
        [branch] if (q.tint.w != w.tint.w && outside(p, q.a.xy, q.b.xy, max(q.a.w, q.b.w)) < 3) { float t, z; float3 n; float d = shape(q, p, t, z, n); if (d > 0 && z + 2 > best) ia = min(ia, d); }
    }
    float3 navy = float3(.13, .20, .42);
    if (part == 13) { if (w.up.z < 0) col *= float3(.91, .90, .96); col = lerp(col, col * .9, smoothstep(.90, .93, T) * (1 - smoothstep(.95, .97, T))); }
    else if (part != 2 && part != 9) col *= lerp(float3(.87, .84, .90), float3(1, 1, 1), smoothstep(-.75, .1, N.y + N.x * -.25));            // soft shade below
    if (paint == 1 && part == 5) { float k = (along - .50) * 5.2; col = along < .44 ? u.inner.rgb : lerp(col, ink, step(.62, frac(k)) * step(0.0, k)); }
    if (paint == 2) col = lerp(col, navy, smoothstep(.80, .82, along) * (1 - smoothstep(.89, .91, along)));
    if (paint == 3) {                                                          // crown: a ribbon under a scalloped edge
        float3 c = w.up.xyz, sx = normalize(cross(c, float3(0, 0, 1)) + float3(1e-4, 0, 0)), sy = cross(sx, c); float h = dot(N, c), a = atan2(dot(N, sx), dot(N, sy));
        float edge = h - .42 - .07 * abs(sin(a * 5)); col = lerp(col, u.acc.rgb * .55, cover(edge * 17, aa)); col = lerp(col, ink, cover(abs(edge * 17) - .45, aa));
    }
    if (paint == 4) col *= lerp(float3(1, 1, 1), float3(.91, .82, .74), smoothstep(0.0, .5, u.headF.z));   // the inside of the hair, behind the body
    if (part == 2) {
        float R = u.headC.w, fa = aa / R; float2 hq = (p - u.headC.xy) / R; float hh = 1 - dot(hq, hq); float3 hv = float3(hq, sqrt(max(hh, 0.0)));
        float f = dot(hv, u.headF.xyz), l = dot(hv, u.headL.xyz), v = dot(hv, u.headU.xyz); float3 hair = u.fur.rgb, dark = hair * float3(.80, .66, .50);
        col = lerp(hair * float3(.93, .88, .84), hair, smoothstep(-.8, .2, v));
        if (hh > 0 && f > -.1) {
            float fringe = .20 - .30 * l * l - .05 * abs(sin(l * 9 + .6));      // where the hair ends
            float face = max(max(v - fringe, abs(l) - .83 + .12 * max(0.0, -v - .4)), .12 - f), se = fa * 1.2;
            float3 skin = lerp(u.inner.rgb, float3(1, .62, .60), .55 * smoothstep(.24, .02, length(float2(abs(l) - .64, (v + .50) * 1.25))));
            skin = lerp(skin, skin * float3(.95, .84, .82), smoothstep(-.14, 0.0, v - fringe));
            col = lerp(col, dark, cover(min(line2(float2(l, v), float2(-.38, .13), float2(-.30, .50)), min(line2(float2(l, v), float2(-.02, .17), float2(.02, .46)), line2(float2(l, v), float2(.33, .13), float2(.29, .42)))) - .012, se));
            col = lerp(col, skin, cover(face, se)); col = lerp(col, dark * .8, cover(abs(face) - .018, se));
            float2 c = float2(l - .52, v - .40); c = float2(c.x * .94 + c.y * .34, c.y * .94 - c.x * .34);    // the clip in the hair
            float clip = min(max(abs(c.x) - .045, abs(c.y) - .15), max(abs(c.x) - .13, abs(c.y + .01) - .045)); col = lerp(col, ink, cover(clip - .035, se)); col = lerp(col, u.acc.rgb, cover(clip, se));

            if (face < 0) {
                float es = u.p2.w; float2 e = float2((abs(l) - .43) / (.24 * es), (v + .25) / (.29 * es)); float side = l > 0 ? 1.0 : -1.0, fw = max(fa / (.24 * es) / max(.35, abs(f)), .02); int mode = int(u.p1.z); float open = u.p1.w; if (mode == 0 && open < .25) mode = 2;
                if (mode == 0) {
                    float2 g = float2(e.x, e.y / lerp(.35, 1.0, open)); float r = length(g);
                    col = lerp(col, ink, cover(max(r - 1.16, -g.y + .05), fw)); col = lerp(col, ink, cover(line2(g, float2(.85, .62), float2(1.38, .92)) - .12, fw));      // lashes
                    col = lerp(col, u.pupil.rgb, cover(r - 1, fw));
                    float3 iris = lerp(lerp(u.eye.rgb, float3(1, 1, 1), .28), u.eye.rgb * float3(.62, .52, .70), smoothstep(-.55, .45, g.y)); col = lerp(col, iris, cover(r - .86, fw));
                    col = lerp(col, u.pupil.rgb, cover(length((g - float2(0, .12)) / float2(.8, 1)) - u.p3.y * .62, fw) * .85);
                    float2 k = float2(g.x * side, g.y); col = lerp(col, float3(1, 1, 1), cover(length((k - float2(-.16, .48)) / float2(1.35, 1)) - .27, fw)); col = lerp(col, float3(1, 1, 1), .85 * cover(length(k - float2(.32, -.42)) - .14, fw));
                } else if (mode == 3) {
                    float r = length(e), a = atan2(e.y, e.x) / 6.28318 * side; col = lerp(col, ink, cover(r - 1, fw) * smoothstep(.35, .6, abs(frac(r * 2.1 - a - u.view.w * 1.5) - .5) * 2));
                } else {
                    float sg = mode == 1 ? 1 : -1; float2 g = float2(e.x, e.y * sg + .45); col = lerp(col, ink, cover(max(abs(length(g) - .95) - .13, -(g.y - .2)), fw));
                }
                float2 m = float2(l, v + .60); float k2 = u.p2.x;
                if (k2 > .03) { float mth = max(length(m / float2(.15, .20 * k2)) - 1, (m.y - .09 * k2) / .15) * .15; col = lerp(col, ink, cover(mth - .02, fa)); col = lerp(col, float3(.72, .20, .26), cover(mth, fa)); col = lerp(col, float3(.97, .56, .58), cover(max(mth, (length((m + float2(0, .15 * k2)) / float2(.10, .09)) - 1) * .09), fa)); }
                else col = lerp(col, float3(.72, .28, .30), cover(max(abs(length(m - float2(0, .055)) - .07) - .013, m.y - .02), fa * 1.1));
            }
            if (u.p2.y >= 0) {                                                  // the loading spinner sits on the fringe
                float2 g = float2(l, v - .42); float a = atan2(g.x, g.y) / 6.28318, cell = floor(a * 8 + .5), ca = cell / 8 * 6.28318, on = frac(cell / 8 - u.p2.y);
                col = lerp(col, ink, cover(length(g - float2(sin(ca), cos(ca)) * .155) - .036, fa * 1.2) * lerp(.15, 1.0, on * on));
            }
        }
    }
    col = lerp(col, ink, max(cover(ia - .75, aa) * .92, cover(-D - 1.1, aa)));
    float inside = cover(D, aa), ow = u.p1.y, rim = cover(D - ow, aa), shadow = u.p3.x * (.85 * smoothstep(9.0, -12.0, S) + .75 * smoothstep(8.0, -5.0, contact)), halo = .10 * smoothstep(ow + 3.5, ow, D);
    float4 c = float4(0, 0, 0, max(shadow, halo)); c = c * (1 - rim) + float4(u.outline.rgb, 1) * rim; return c * (1 - inside) + float4(col, 1) * inside;
}
float hash(float2 p) { return frac(sin(dot(p, float2(41.3, 289.1))) * 43758.5); }

float4 shade(float2 at) {
    [branch] if (u.p3.z == 6) return person(at);
    float s = u.view.x, aa = 1.3 / s;
    float2 p = float2(at.x, u.view.y - at.y) / s;
    int n = int(u.view.z);
    float D = 1e3, best = -1e4, nearest = 1e3, S = 1e3, dh = 1e3, headZ = -1e4, dl = 1e3, legZ = -1e4;
    float dEar = 1e3, dEar2 = 1e3, contact = 1e3; int win = 0, near = 0; float wt = 0, nt = 0; float3 nrm = float3(0, 0, 1);
    [loop] for (int i = 0; i < n; i++) {
        Prim q = pr[i]; float r0 = max(q.a.w, q.b.w);
        // The shadow lies on the ground, so it is as squashed as the ground is.
        float2 gy = float2(1, 2.1);
        [branch] if (outside(p * gy, q.sh.xy * gy, q.sh.zw * gy, r0) < 20) { float ds = cone(p * gy, q.sh.xy * gy, q.sh.zw * gy, q.a.w * .85, q.b.w * .85); S = smin(S, ds, 6); if (int(q.info.x) == 7) contact = min(contact, ds); }
        [branch] if (outside(p, q.a.xy, q.b.xy, r0) < 20) {
        float d = cone(p, q.a.xy, q.b.xy, q.a.w, q.b.w);
        D = smin(D, d, q.up.w);
        float2 ba = q.b.xy - q.a.xy; float t = clamp(dot(p - q.a.xy, ba) / max(dot(ba, ba), 1e-3), 0.0, 1.0);
        float r = lerp(q.a.w, q.b.w, t), z = lerp(q.a.z, q.b.z, t);
        int part = int(q.info.x);
        if (d < nearest) { nearest = d; near = i; nt = t; }
        if (d < 0) {
            float2 off = p - lerp(q.a.xy, q.b.xy, t); float h = sqrt(max(r * r - dot(off, off), 0.0));
            float zz = z + h;
            if (zz > best) { best = zz; win = i; wt = t; nrm = float3(off, h) / r; }
        }
        if (part == 2) { if (d < dh) { dh = d; headZ = z; } }
        if ((part == 4 || part == 6) && d > 0 && d < dl) { dl = d; legZ = z; }
        if (part == 8) { if (q.info.w > 0) dEar = min(dEar, d); else dEar2 = min(dEar2, d); }
        }
    }
    if (best < -9e3) { win = near; wt = nt; }
    Prim w = pr[win];
    int part = int(w.info.x), pat = int(u.p1.x);
    float T = lerp(w.info.y, w.info.z, wt), dorsal = dot(nrm, w.up.xyz);
    float3 vF = u.headF.xyz, vL = u.headL.xyz, vU = u.headU.xyz;
    float2 hq = (p - u.headC.xy) / u.headC.w; float hh = 1 - dot(hq, hq);
    float3 hv = float3(hq, sqrt(max(hh, 0.0)));
    float f = dot(hv, vF), l = dot(hv, vL), uu = dot(hv, vU);
    bool isHead = part == 2 || part == 12;

    float3 col = u.fur.rgb; float m = 0;
    if (part <= 9 || part == 12) {
        if (pat == 1) {
            float wv = .04 * sin(dorsal * 5);
            if (part == 0 || part == 1) { float b = abs(frac((T + (part == 1 ? .1 : 0.0) + wv) * 3.4) - .5) * 2; m = smoothstep(0.0, .12, b - lerp(1.02, .60, clamp(dorsal * .75 + .55, 0.0, 1.0))); }
            else if (part == 9) { float b = abs(frac(T * 5.5) - .5) * 2; m = smoothstep(.0, .15, b - .5); }
            else if (part >= 3 && part <= 6) { float b = abs(frac(T * 4 + .2) - .5) * 2; m = smoothstep(.0, .15, b - .72) * step(.2, T); }
            else if (part == 2 && hh > 0) {
                float a = max(0.0, 1 - smoothstep(.35, .95, uu));
                [unroll] for (int k = -1; k <= 1; k++) { float len = k == 0 ? .30 : .42; m = max(m, (1 - smoothstep(.03, .065, abs(l - k * .2))) * smoothstep(len, len + .08, uu)); }
                if (abs(l) > .72) m = max(m, 1 - smoothstep(.03, .06, min(abs(uu - .02), abs(uu + .24))));
                
            }
        } else if (pat == 2) {
            if (part == 0) m = smoothstep(.12, .2, -dorsal - .1);
            if (part == 1) m = smoothstep(.0, .1, -dorsal - .15);
            if (part == 7) m = 1;
            if (part == 4 || part == 6) m = smoothstep(.72, .76, T);
            if (part == 9) m = smoothstep(.74, .76, T);
            if (part == 2 && hh > 0 && f > 0) m = max(smoothstep(.0, .06, .50 - length(float2(l * .95, uu + .52))), smoothstep(0.0, .03, .10 - abs(l) - max(0.0, uu) * .12) * step(uu, .7) * step(-.5, uu) * (u.p3.z == 1 ? 0.0 : 1.0));
            if (part == 12) m = step(dorsal, .25);
        } else if (pat == 3) {
            if (part == 0) m = step(.42, sin(T * 6.5 + 1.2) * .7 + dorsal * .75);
            if (part == 2 && hh > 0) m = step(.0, l * 1.1 + uu * .55 - .28 + .06 * sin(uu * 9));
            if (part == 8) m = w.info.w > 0 ? 1 : 0;
            if (part == 9) m = step(.35, T);
            if (part == 5) m = step(T, .3);
            if (u.p3.z == 4 && part == 8) m = 1;
        } else if (pat == 4) {
            if (part >= 7 && part <= 9) m = 1;
            if (part == 4 || part == 6) m = smoothstep(.45, 1.0, T);
            if (part == 2 && hh > 0) m = 1 - smoothstep(.45, .95, length(float2(l, uu + .22)) + (f < 0 ? 1.0 : 0.0));
            if (part == 12) m = 1;
        } else if (pat == 5) {
            float2 g = part == 2 ? float2(l, uu) * 2.6 + 7 : float2(T * 4 + part * 3.1, dorsal * 2.1 + 9);
            float2 c = floor(g), o = frac(g) - .5; float r = hash(c);
            m = r > .3 ? 1 - smoothstep(.2, .28, length(o - (r - .5) * .3)) : 0;
            if (part == 2 && f > .3 && uu < .25) m = 0;
            if (part == 7) m = 0;
        } else if (pat >= 6) {                                                 // hero suit
            if (part <= 1 || (part >= 3 && part <= 7)) m = 1;
            if (part == 2 && hh > 0 && f > 0) {
                float se = aa / u.headC.w;
                if (pat == 6) m = cover(max(abs(uu - .03) - .27 + .10 * abs(l) - .05 * (1 - smoothstep(.0, .12, abs(l))), abs(l) - .93), se * 1.5);   // eye mask
                else m = 1 - cover(length(float2(l * .92, uu + .62)) - .46, se * 1.5);                       // hood, open around the mouth
            } else if (part == 2 && pat == 7) m = 1;
            if (part == 2 && pat == 6 && hh > 0 && f <= 0) m = 1 - smoothstep(.08, .12, abs(uu - .03));       // the mask's band goes round
            if (part == 8 && pat == 7) m = 1;
        }
        col = lerp(col, u.fur2.rgb, clamp(m, 0.0, 1.0));
        if (pat >= 6) {                                                        // boots and belt in the cape's colour
            float ac = part == 7 ? 1.0 : (part == 4 || part == 6) ? smoothstep(.70, .74, T) : part == 0 ? 1 - smoothstep(.055, .075, abs(T - .30)) : 0.0;
            col = lerp(col, u.acc.rgb, ac);
        }
        if (u.p3.z == 1 && part == 7 && pat < 6) col = u.inner.rgb;                       // fox socks
        if (u.p3.z == 3 && part == 12) col = u.fur2.rgb;                       // bear muzzle
        if (part == 8 && u.p3.z != 4) {                                        // inside of the ear
            float d = w.info.w > 0 ? dEar : dEar2, low = u.p3.z == 3 ? 1.0 : smoothstep(.12, .5, T);
            col = lerp(col, u.inner.rgb, cover(d + 2.9, aa * 2) * smoothstep(.15, .4, vF.z) * low);
        }
    } else if (part == 10) col = u.acc.rgb * lerp(.86, 1.0, clamp(nrm.y + .7, 0.0, 1.0));
    else if (part == 11) col = float3(.985, .98, .96) * lerp(.9, 1.0, clamp(nrm.y + .8, 0.0, 1.0));
    if (part == 11 && u.p2.z < 5 && u.p3.w == 1) col = float3(.95, .75, .25) * lerp(.8, 1.05, clamp(nrm.y + .7, 0.0, 1.0));

    // Gently darker towards the ground, which gives light coats some volume
    col *= lerp(float3(.945, .925, .90), float3(1, 1, 1), smoothstep(-3.0, -.6, (p.y - u.headC.y) / u.headC.w));

    // Soft crease where the head or a leg overlaps the body
    if (!isHead && part != 8 && part < 10 && headZ > best && dh > 0) col = lerp(col, u.lineC.rgb, cover(abs(dh - .5) - .3, aa) * .85 * smoothstep(.12, .4, vF.z) * smoothstep(-.35, .75, dot(normalize(p - u.headC.xy), normalize(float2(-vF.x, -.45)))));
    if (part < 8 && !isHead && legZ + 2 > best && dl < 2) col = lerp(col, u.lineC.rgb, cover(abs(dl - .4) - .25, aa) * .55);

    // Face
    if (isHead && hh > 0 && f > 0) {
        float es = .245 * u.p2.w, ex = .43;
        float2 e = float2(abs(l) - ex, uu - .03) / es; float fw = max(aa / u.headC.w / es * 1.1 / max(.3, abs(f)), .02);
        if (abs(l) < 1) {
            int mode = int(u.p1.z); float open = u.p1.w;
            if (mode == 0 && open < .25) mode = 2;
            if (mode == 0) {
                float2 g = float2(e.x, e.y / lerp(.4, 1.0, open)); float r = length(g);
                col = lerp(col, u.eye.rgb, cover(r - 1, fw));
                col = lerp(col, u.pupil.rgb, cover(r - u.p3.y, fw));
                float gl = u.p3.y > .8 ? .24 : .15;                              // a glint, on the same side in both eyes
                col = lerp(col, float3(1, 1, 1), cover(length(g - float2(-.24, .30)) - gl, fw));
            } else if (mode == 3) {
                float r = length(e), a = atan2(e.y, e.x) / 6.28318 * (l > 0 ? 1 : -1);
                float sp = abs(frac(r * 2.1 - a - u.view.w * 1.5) - .5) * 2;
                col = lerp(col, u.eye.rgb, cover(r - 1.05, fw) * smoothstep(.35, .6, sp));
            } else {
                float sg = mode == 1 ? 1 : -1; float2 g = float2(e.x, (e.y * sg + .45));
                float arc = max(abs(length(g) - 1) - .17, -(g.y - .25));
                float3 ec = dot(abs(u.eye.rgb - u.fur.rgb), float3(1, 1, 1)) > .5 && u.p3.y < .8 ? u.eye.rgb : u.pupil.rgb;
                if (dot(abs(ec - u.fur.rgb), float3(1, 1, 1)) < .3) ec = u.eye.rgb;
                col = lerp(col, ec, cover(arc, fw));
            }
        }
        float fa = aa / u.headC.w * 1.2;
        if (u.p2.x > .03) {                                                     // open mouth
            float k = u.p2.x; float2 g = float2(l, uu + .42);
            float mth = max(length(g / float2(.20, .30 * k)) - 1, (g.y - .12 * k) / .2) * .2;
            col = lerp(col, float3(.66, .13, .18), cover(mth, fa));
            col = lerp(col, float3(.95, .50, .52), cover(max(mth, (length((g + float2(0, .22 * k)) / float2(.13, .12)) - 1) * .12), fa));
            float tooth = max(abs(abs(l) - .09) - .035 * clamp((g.y + .02) / (.12 * k) , 0.0, 1.0), -g.y - .02);
            col = lerp(col, float3(1, 1, 1), cover(max(tooth, mth), fa) * step(.4, k));
        }
        if (u.p2.y >= 0) {                                                      // loading spinner on the forehead
            float2 g = float2(l, uu - .52); float r = length(g), a = atan2(g.x, g.y) / 6.28318;
            float cell = floor(a * 8 + .5), ca = cell / 8 * 6.28318; float2 c = float2(sin(ca), cos(ca)) * .155;
            float on = frac(cell / 8 - u.p2.y);
            float3 sc = dot(u.fur.rgb, float3(.33, .33, .33)) > .5 ? float3(.1, .1, .1) : float3(1, 1, 1);
            col = lerp(col, sc, cover(length(g - c) - .036, fa) * lerp(.15, 1.0, on * on) * step(r, .3));
        }
    }
    if ((u.p2.z > 0 || u.p3.z == 1 || u.p3.z == 4) && isHead && vF.z > -.25) { // nose, sits on the muzzle tip
        float reach = u.p3.z == 1 ? 1.34 : (u.p3.z == 4 ? 1.36 : (u.p3.z == 3 ? 1.12 : .97));
        float2 c = u.headC.xy + (vF.xy * reach - vU.xy * (reach > 1.05 ? .24 : .26)) * u.headC.w;
        float2 g = (p - c) / u.headC.w; float3 nc = reach > 1.05 ? float3(.1, .07, .07) : float3(.93, .50, .55);
        float w2 = (reach > 1.05 ? .15 : .085) * max(.55, abs(vF.z)), h2 = reach > 1.05 ? .11 : .06;
        col = lerp(col, nc, cover((length(g / float2(w2, h2)) - 1) * h2, aa / u.headC.w));
    }

    float inside = cover(D, aa), ow = u.p1.y, rim = cover(D - ow, aa);
    float shadow = u.p3.x * (.85 * smoothstep(9.0, -12.0, S) + .75 * smoothstep(8.0, -5.0, contact));
    float halo = .10 * smoothstep(ow + 3.5, ow, D);                             // keeps the white edge readable on white pages
    float4 c = float4(0, 0, 0, max(shadow, halo));
    c = c * (1 - rim) + float4(u.outline.rgb, 1) * rim;
    c = c * (1 - inside) + float4(col, 1) * inside;
    return c;
}
// Coat markings have hard edges, so pixels where the colour changes are drawn from four samples.
float4 fs(float4 pos : SV_Position) : SV_Target {
    float4 c = shade(pos.xy); float3 e = fwidth(c.rgb);
    if (max(e.x, max(e.y, e.z)) < .06) return c;
    return (shade(pos.xy + float2(-.125, -.375)) + shade(pos.xy + float2(.375, -.125)) + shade(pos.xy + float2(-.375, .125)) + shade(pos.xy + float2(.125, .375))) * .25;
}
