using System;
using System.Collections.Generic;
using System.Linq;
using SkiaSharp;

enum Glow { bolt, flame, flake, star, ring, smoke, rock, core }
/// One glowing or solid thing: a line between two points with a radius at each end.
struct Spark { public P2 a, b; public double ra, rb, turn; public V4 color; public Glow kind; }

/// What a hero leaves behind: lightning, flames, snow, stones, smoke or stars. Works in points, y up.
sealed class Powers
{
    sealed class Bit { public P2 p, v; public double age, life, r, grow, turn, spin, fall, floor = double.NegativeInfinity; public Glow kind; public V4 color; }
    sealed class Arc { public P2[] pts; public double age, life, w; public V4 color; }
    readonly List<Bit> bits = new List<Bit>(); readonly List<Arc> arcs = new List<Arc>(); readonly List<(P2 p, double t, bool on)> trail = new List<(P2, double, bool)>();
    double clock, owed, nextIdle = 1.5, strandAt; double[][] strands = Array.Empty<double[]>(); Power kind;
    public bool Empty => bits.Count == 0 && arcs.Count == 0 && !trail.Any(t => t.on);
    public void Clear() { bits.Clear(); arcs.Clear(); trail.Clear(); }

    static V4 C(string h, float a = 1) { var x = Style.Vec(h); x.w = a; return x; }
    static double R(double a, double b) => M.random(a, b);

    /// `feet` is where the hero stands, `k` points per rig unit, `drift` moves everything (the preview runs on the spot).
    public void Step(double dt, Style s, P2 feet, double k, Act act, Act? cue, P2 paw, P2 drift = default, bool quiet = false)
    {
        var power = s.animal == Animal.picture ? Power.none : s.hero;
        if (power != kind) { Clear(); kind = power; }
        clock += dt; V4 main = C(s.accent), second = C(s.accessoryColor);
        foreach (var b in bits)
        {
            b.age += dt; b.v.y -= b.fall * k * dt; b.p.x += (b.v.x + drift.x) * dt; b.p.y += (b.v.y + drift.y) * dt;
            if (b.fall > 0 && b.p.y < b.floor) { b.p.y = b.floor; b.v.y *= -0.35; b.v.x *= 0.6; }
            double f = Math.Exp(-2.2 * dt); b.v.x *= f; if (b.fall == 0) b.v.y *= f;
            b.r += b.grow * k * dt; b.turn += b.spin * dt;
        }
        bits.RemoveAll(b => b.age >= b.life || b.r <= 0);
        foreach (var a in arcs) { a.age += dt; for (int j = 0; j < a.pts.Length; j++) { a.pts[j].x += drift.x * dt; a.pts[j].y += drift.y * dt; } }
        arcs.RemoveAll(a => a.age >= a.life);
        for (int i = 0; i < trail.Count; i++) { var t = trail[i]; t.p.x += drift.x * dt; t.p.y += drift.y * dt; trail[i] = t; }
        trail.RemoveAll(t => clock - t.t > 0.34);
        if (power == Power.none || quiet) return;

        var last = trail.Count > 0 ? trail[trail.Count - 1].p : feet; double dx = feet.x - last.x, dy = feet.y - last.y, dist = M.hypot(dx, dy), speed = dist / Math.Max(dt, 0.001) / k;
        bool fast = act == Act.run || (act == Act.drag || act == Act.walk) && speed > 170;
        trail.Add((feet, clock, fast)); var body = new P2(feet.x, feet.y + 30 * k);

        if (fast && power != Power.lightning && dist < 600)
        {
            owed += Math.Min(16, dist / k / (power == Power.fire ? 3.2 : power == Power.shadow ? 4.5 : 6) + 0.25);
            for (; owed >= 1; owed--)
            {
                double u = R(0, 1); var at = new P2(last.x + dx * u + R(-9, 9) * k, last.y + dy * u + R(8, 48) * k);
                switch (power)
                {
                    case Power.fire: Flame(at, k, main, second); break;
                    case Power.ice:
                        if (R(0, 1) < 0.55) bits.Add(new Bit { p = at, v = new P2(R(-20, 20) * k, R(-25, 15) * k), life = R(0.6, 1.1), r = R(3, 6.5) * k, grow = -1, turn = R(0, 3), spin = R(-2, 2), kind = Glow.flake, color = main });
                        else bits.Add(new Bit { p = new P2(at.x, feet.y + R(-2, 5) * k), life = 0.9, r = R(4, 8) * k, grow = -4, kind = Glow.smoke, color = C("EAF8FF", 0.55f) });
                        break;
                    case Power.quake:
                        if (R(0, 1) < 0.35) Rock(new P2(at.x, feet.y + 3 * k), k, new P2(R(-60, 60) * k, R(60, 150) * k), feet.y + R(-6, 4) * k);
                        else bits.Add(new Bit { p = new P2(at.x, feet.y + R(0, 6) * k), v = new P2(R(-14, 14) * k, R(5, 24) * k), life = 0.55, r = R(4, 8) * k, grow = 12, kind = Glow.smoke, color = C("CBB79C", 0.5f) });
                        break;
                    case Power.shadow: Smoke(at, k, main, second); break;
                    case Power.stars: bits.Add(new Bit { p = at, v = new P2(R(-18, 18) * k, R(-18, 18) * k), life = R(0.5, 1), r = R(6, 13) * k, grow = -7, turn = R(-0.4, 0.4), spin = R(-1, 1), kind = Glow.star, color = R(0, 1) < 0.65 ? main : second }); break;
                }
            }
        }
        // Lightning: the path just run, redrawn with new kinks many times a second.
        if (power == Power.lightning && clock - strandAt > 0.045) { strandAt = clock; strands = Enumerable.Range(0, 4).Select(_ => Enumerable.Range(0, 64).Select(i => R(-1, 1)).ToArray()).ToArray(); }

        // Tapping lets the power out.
        if (cue == Act.leftPaw || cue == Act.rightPaw || cue == Act.bothPaws) Burst(paw, k, main, second, cue == Act.bothPaws ? 1.5 : 1, feet.y);
        if (cue == Act.meow || cue == Act.fall) Burst(body, k, main, second, 1.3, feet.y);

        // Standing still, a little of it leaks out now and then.
        if ((act == Act.idle || act == Act.sit) && clock > nextIdle)
        {
            nextIdle = clock + R(0.35, 1.1); double side = R(0, 1) < 0.5 ? 1 : -1; var at = new P2(body.x + side * R(16, 34) * k, body.y + R(-18, 26) * k);
            switch (power)
            {
                case Power.lightning: Bolt(at, new P2(at.x + side * R(8, 20) * k, at.y + R(-20, 20) * k), 1 * k, 0.16, R(0, 1) < 0.5 ? main : second, k); break;
                case Power.fire: Flame(at, k * 0.7, main, second); break;
                case Power.ice: bits.Add(new Bit { p = new P2(at.x, at.y + 26 * k), v = new P2(R(-6, 6) * k, -22 * k), life = 1.6, r = 4 * k, grow = -1.5, spin = 1, kind = Glow.flake, color = main }); break;
                case Power.shadow: Smoke(new P2(at.x, feet.y + 6 * k), k * 0.8, main, second); break;
                case Power.stars: bits.Add(new Bit { p = at, v = new P2(0, 9 * k), life = 0.9, r = 9 * k, grow = -5, spin = 0.8, kind = Glow.star, color = main }); break;
            }
        }
    }

    Bit Flame(P2 p, double k, V4 a, V4 b) { var x = new Bit { p = p, v = new P2(R(-14, 14) * k, R(28, 85) * k), life = R(0.3, 0.62), r = R(9, 17) * k, grow = -20, kind = Glow.flame, color = R(0, 1) < 0.6 ? a : b }; bits.Add(x); return x; }
    Bit Smoke(P2 p, double k, V4 a, V4 b) { var c = R(0, 1) < 0.7 ? b : a; c.w = 0.55f; var x = new Bit { p = p, v = new P2(R(-16, 16) * k, R(2, 26) * k), life = R(0.5, 0.95), r = R(9, 16) * k, grow = 12, turn = R(0, 6), spin = R(-2, 2), kind = Glow.smoke, color = c }; bits.Add(x); return x; }
    void Rock(P2 p, double k, P2 v, double floor) => bits.Add(new Bit { p = p, v = v, life = R(0.55, 0.9), r = R(4, 8) * k, grow = -1, turn = R(0, 6), spin = R(-9, 9), kind = Glow.rock, color = C("8B7B6B"), fall = 620, floor = floor });
    void Bolt(P2 a, P2 b, double w, double life, V4 c, double k)
    {
        const int n = 7; double dx = b.x - a.x, dy = b.y - a.y, l = Math.Max(M.hypot(dx, dy), 1);
        arcs.Add(new Arc { life = life, w = w, color = c, pts = Enumerable.Range(0, n + 1).Select(i => { double u = i / (double)n, j = i == 0 || i == n ? 0 : R(-1, 1) * Math.Min(9 * k, l * 0.2); return new P2(a.x + dx * u - dy / l * j, a.y + dy * u + dx / l * j); }).ToArray() });
    }
    void Burst(P2 p, double k, V4 a, V4 b, double big, double floor)
    {
        void Around(double count, Action<double, double, int> f) { int n = (int)count; double off = R(0, 6); for (int i = 0; i < n; i++) { double g = off + i / (double)n * 2 * Math.PI + R(-0.2, 0.2); f(Math.Cos(g), Math.Sin(g), i); } }
        switch (kind)
        {
            case Power.lightning:
                Around(7 * big, (c, s, i) => { double l = R(26, 52) * k * big; Bolt(p, new P2(p.x + c * l, p.y + s * l * 0.75), 1.5 * k, R(0.14, 0.3), i % 2 == 0 ? a : b, k); });
                bits.Add(new Bit { p = p, life = 0.22, r = 6 * k, grow = 130 * big, kind = Glow.ring, color = a }); break;
            case Power.fire: Around(16 * big, (c, s, i) => Flame(p, k, a, b).v = new P2(c * R(50, 130) * k * big, s * R(30, 80) * k * big + 35 * k)); break;
            case Power.ice:
                Around(8 * big, (c, s, i) => { double l = R(16, 30) * k * big; arcs.Add(new Arc { pts = new[] { p, new P2(p.x + c * l, p.y + s * l * 0.7) }, life = 0.4, w = 2.6 * k, color = a }); });
                Around(8 * big, (c, s, i) => bits.Add(new Bit { p = p, v = new P2(c * R(40, 110) * k, s * R(30, 80) * k + 20 * k), life = 0.75, r = R(4, 7) * k, grow = -3, spin = R(-4, 4), kind = Glow.flake, color = a })); break;
            case Power.quake:
                for (int i = 0; i < 2; i++) bits.Add(new Bit { p = p, life = 0.42 + i * 0.14, r = (4 - i * 2) * k + 1, grow = (120 - i * 35) * big, kind = Glow.ring, color = i == 0 ? a : b });
                Around(9 * big, (c, s, i) => Rock(p, k, new P2(c * R(50, 130) * k, R(110, 230) * k * big), floor + R(-10, 4) * k)); break;
            case Power.shadow: Around(12 * big, (c, s, i) => Smoke(p, k, a, b).v = new P2(c * R(40, 100) * k * big, s * R(25, 60) * k * big)); break;
            case Power.stars: Around(12 * big, (c, s, i) => bits.Add(new Bit { p = p, v = new P2(c * R(60, 150) * k * big, s * R(50, 110) * k * big), life = R(0.45, 0.8), r = R(8, 15) * k, grow = -9, turn = R(-0.5, 0.5), spin = R(-2, 2), kind = Glow.star, color = i % 3 == 0 ? b : a })); break;
        }
    }

    /// Everything to draw, furthest back first.
    public List<Spark> Sparks(Style s, double k)
    {
        var all = new List<Spark>(); var cores = new List<Spark>(); V4 main = C(s.accent), second = C(s.accessoryColor);
        void Seg(P2 a, P2 b, double ra, double rb, V4 c, Glow g, double turn = 0)
        {
            var q = new Spark { a = a, b = b, ra = ra, rb = rb, color = c, kind = g, turn = turn }; all.Add(q);
            if (g == Glow.bolt) { q.kind = Glow.core; cores.Add(q); }       // white middles go on last, so they never break at a kink
        }
        if (kind == Power.lightning && trail.Count > 2 && strands.Length == 4)
        {   // Points along the path at even distances, so the kinks are the same size at every speed.
            var path = new List<(P2 p, double age)>(); double carry = 0, gap = 13 * k;
            for (int i = trail.Count - 1; i > 0; i--)
            {
                P2 a = trail[i].p, b = trail[i - 1].p; double l = M.hypot(b.x - a.x, b.y - a.y); if (!trail[i].on || l <= 0.01 || l >= 900) continue;
                while (carry <= l && path.Count < 62) { double u = carry / l; path.Add((new P2(a.x + (b.x - a.x) * u, a.y + (b.y - a.y) * u), clock - trail[i].t)); carry += gap; }
                carry -= l;
            }
            var high = new[] { 50.0, 34, 20, 8 };
            for (int n = 0; n < 4 && path.Count > 1; n++)
            {
                P2 At(int i) { double o = Math.Min(1, i / 3.0); return new P2(path[i].p.x + strands[(n + 1) % 4][i] * 6 * k * o, path[i].p.y + (high[n] + strands[n][i] * 11 * o) * k); }
                for (int i = 0; i < path.Count - 1; i++)
                {
                    double f = Math.Max(0, 1 - path[i].age / 0.34), g = Math.Max(0, 1 - path[i + 1].age / 0.34), w = n == 1 ? 3 : 2; if (f <= 0.02) break;
                    var c = n % 2 == 0 ? main : second; c.w = (float)Math.Min(1, f * 1.6); Seg(At(i), At(i + 1), w * k * f, w * k * g, c, Glow.bolt);
                    if (i > 1 && Math.Abs(strands[(n + 2) % 4][i]) > 0.86) { var q = At(i); Seg(q, new P2(q.x + strands[n][i + 1] * 18 * k, q.y + strands[(n + 3) % 4][i] * 20 * k), 1.1 * k * f, 0.3 * k, c, Glow.bolt); }
                }
            }
        }
        foreach (var b in bits) { var c = b.color; c.w *= (float)Math.Min(1, (1 - b.age / b.life) * (b.kind == Glow.smoke ? 1.2 : 2.2)); Seg(b.p, b.p, b.r, b.r, c, b.kind, b.turn); }
        foreach (var a in arcs)
        {
            var c = a.color; c.w = (float)Math.Min(1, (1 - a.age / a.life) * 1.8); double n = a.pts.Length - 1;
            for (int i = 0; i < n; i++) Seg(a.pts[i], a.pts[i + 1], a.w * (1 - i / n * 0.8), a.w * (1 - (i + 1) / n * 0.8), c, Glow.bolt);
        }
        all.AddRange(cores); return all;
    }

    // Drawing. Every shape is worked out once per colour and then only scaled and turned, so the processor can do it.
    static double Reach(Spark s) => Math.Max(s.ra, s.rb) * (s.kind == Glow.bolt ? 4 : 1.5) + 3;
    public static (double l, double b, double r, double t) Bounds(List<Spark> l)
    {
        double x0 = double.MaxValue, y0 = x0, x1 = double.MinValue, y1 = x1;
        foreach (var s in l) { double e = Reach(s); x0 = Math.Min(x0, Math.Min(s.a.x, s.b.x) - e); x1 = Math.Max(x1, Math.Max(s.a.x, s.b.x) + e); y0 = Math.Min(y0, Math.Min(s.a.y, s.b.y) - e); y1 = Math.Max(y1, Math.Max(s.a.y, s.b.y) + e); }
        return (x0, y0, x1, y1);
    }
    /// `g` is set up with y pointing up.
    public static void Draw(SKCanvas g, List<Spark> l)
    {
        using var pen = Effects.Pen(SKColors.White, 1); using var soft = new SKPaint { FilterQuality = SKFilterQuality.Medium, IsAntialias = true };
        foreach (var s in l)
        {
            if (s.kind == Glow.bolt || s.kind == Glow.core)
            {
                SKPoint a = new SKPoint((float)s.a.x, (float)s.a.y), b = new SKPoint((float)s.b.x, (float)s.b.y); float w = (float)(s.ra + s.rb) / 2;
                void Line(float wide, SKColor c) { pen.StrokeWidth = wide; pen.Color = c; g.DrawLine(a, b, pen); }
                if (s.kind == Glow.core) { Line(w * 1.1f, SKColors.White.WithAlpha((byte)(255 * s.color.w))); continue; }
                Line(w * 6.5f + 2, Col(s.color, 0.07f)); Line(w * 4.4f + 1.5f, Col(s.color, 0.11f)); Line(w * 2.5f + 1, Col(s.color, 1));
                continue;
            }
            var i = Sprite(s.kind, s.color); float r = (float)s.ra * Pad; soft.Color = SKColors.White.WithAlpha((byte)(255 * Math.Clamp(s.color.w, 0, 1)));
            g.Save(); g.Translate((float)s.a.x, (float)s.a.y); g.RotateRadians((float)s.turn); g.DrawImage(i, new SKRect(-r, -r, r, r), soft); g.Restore();
        }
    }
    static SKColor Col(V4 c, float k) => new SKColor((byte)(c.x * 255), (byte)(c.y * 255), (byte)(c.z * 255), (byte)(255 * Math.Clamp(c.w * k, 0, 1)));

    const float Pad = 1.5f; const int N = 96;
    static readonly Dictionary<(Glow, int), SKImage> sprites = new Dictionary<(Glow, int), SKImage>();
    static SKImage Sprite(Glow k, V4 c)
    {
        var key = (k, (int)(c.x * 255) << 16 | (int)(c.y * 255) << 8 | (int)(c.z * 255));
        lock (sprites)
        {
            if (sprites.TryGetValue(key, out var i)) return i;
            if (sprites.Count > 60) sprites.Clear();
            using var s = new Surface(N, N);
            unsafe { var p = (byte*)s.bits; for (int y = 0; y < N; y++) for (int x = 0; x < N; x++, p += 4) { var v = Shade(k, c, ((x + 0.5f) / N * 2 - 1) * Pad, ((y + 0.5f) / N * 2 - 1) * Pad); p[0] = (byte)(255 * v.z); p[1] = (byte)(255 * v.y); p[2] = (byte)(255 * v.x); p[3] = (byte)(255 * v.w); } }
            return sprites[key] = s.Image();
        }
    }
    /// The Mac's spark shader, for one point of a shape with radius 1. Premultiplied.
    static V4 Shade(Glow kind, V4 c, float x, float y)
    {
        const float e = Pad * 2 / N; var col = new V3(c.x, c.y, c.z);
        static float Step(float a, float b, float v) => M.smooth((v - a) / (b - a));
        static float Len(float a, float b) => M.hypot(a, b);
        static V4 Out(V3 v, float a) => new V4(v * a, a);
        switch (kind)
        {
            case Glow.flame:        // a drop with a hot middle
            {
                float d = Len(x * (1 + Math.Max(0, y) * .55f), y * (y > 0 ? .78f : 1)); return Out(V3.Mix(col, new V3(1, .96f, .72f), Step(.62f, .1f, Len(x, y + .22f))), Step(1, .72f, d));
            }
            case Glow.flake:        // six arms with a dark enough edge for white pages
            {
                float s6 = M.PI / 3, an = Math.Abs(M.frac((float)Math.Atan2(y, x) / s6 + .5f) - .5f) * s6, l = Len(x, y), hx = l * M.cos(an), hy = l * M.sin(an), nx = hx - .52f;
                float d = Math.Min(Math.Max(hy - .09f, hx - 1), Math.Max(Math.Abs(hy - nx) - .09f, Math.Max(nx - .26f, -nx)));
                float inside = M.clamp01(.5f - d / e), rim = M.clamp01(.5f - (d - .13f) / e) * .85f; return Out(V3.Mix(col, new V3(1, 1, 1), inside), Math.Max(inside, rim));
            }
            case Glow.star:         // four points
            {
                float d = (float)(Math.Sqrt(Math.Abs(x)) + Math.Sqrt(Math.Abs(y))) - 1, k = Math.Max(M.clamp01(.5f - d / (e * 1.5f + .02f)), .25f * (float)Math.Exp(-(x * x + y * y) * 5)); return Out(V3.Mix(col, new V3(1, 1, 1), Step(-.35f, -.75f, d)), k);
            }
            case Glow.ring: return Out(col, M.clamp01(.5f - (Math.Abs(Len(x, y * 2) - .86f) - .09f) / (e * 1.6f)) * .9f);
            case Glow.smoke: return Out(col, Step(1, .55f, Math.Min(Len(x - .25f, y - .1f) / .72f, Math.Min(Len(x + .32f, y - .08f) / .62f, Len(x, y + .28f) / .66f))));
            default:                // stone
            {
                float ax = Math.Abs(x), ay = Math.Abs(y), d = Math.Max(Math.Max(ax, ay), (ax + ay) * .72f) - .8f, k = y > 0 ? 1.12f : .85f;
                return Out(V3.Mix(new V3(.98f, .97f, .95f), new V3(Math.Min(1, col.x * k), Math.Min(1, col.y * k), Math.Min(1, col.z * k)), M.clamp01(.5f - (d + .16f) / e)), M.clamp01(.5f - d / e));
            }
        }
    }
}
