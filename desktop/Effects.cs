using System;
using System.Linq;
using SkiaSharp;

/// Hand-drawn extras around the character: speech bubble, Zzz, hearts, stars, tap marks. Canvas units, y up.
static class Effects
{
    static readonly SKColor White = Style.Rgb("FAFAF7");
    static readonly SKTypeface Bubble = Font();
    static SKTypeface Font()
    {
        foreach (var n in new[] { "Comic Sans MS", "Segoe Print" }) { var f = SKTypeface.FromFamilyName(n, SKFontStyle.Bold); if (f != null && f.FamilyName == n) return f; f?.Dispose(); }
        return SKTypeface.FromStream(System.Reflection.Assembly.GetExecutingAssembly().GetManifestResourceStream("Figtree-Bold.ttf"));
    }

    public static bool Active(Animator a) => a.act == Act.leftPaw || a.act == Act.rightPaw || a.act == Act.bothPaws || a.act == Act.sleep || a.act == Act.meow || a.act == Act.purr || a.act == Act.fall;

    /// Sets up `g` so that canvas units, y up, land on the picture.
    public static void Setup(SKCanvas g, int h, float scale, float ox = 0, float oy = 0) { g.ResetMatrix(); g.Translate(-ox * scale, h + oy * scale); g.Scale(scale, -scale); }
    static float Sin(double x) => (float)Math.Sin(x);
    static float Cos(double x) => (float)Math.Cos(x);
    static SKColor Fade(SKColor c, double k) => c.WithAlpha((byte)(c.Alpha * Math.Clamp(k, 0, 1)));
    static SKColor Grey(double w, double k) { byte v = (byte)(w * 255); return Fade(new SKColor(v, v, v), k); }

    public static void Draw(SKCanvas g, Animator a, RigFrame f, Style s, bool bones = false)
    {
        float t = a.t, hx = f.head.x, hy = f.head.y, top = f.earTop.y; var accent = Style.Rgb(s.accent);
        switch (a.act)
        {
            case Act.leftPaw: case Act.rightPaw: case Act.bothPaws:
            {
                float k = (t - Acts.Hit - 0.02f) / 0.3f; if (k <= 0 || k >= 1) break;
                double way = Math.Atan2(Math.Sin(a.heading) * 0.42, Math.Cos(a.heading));
                for (int i = -2; i <= 2; i++)
                {
                    double q = way + i * 0.5; float r0 = 9 + 7 * k, r1 = r0 + 7 * (1 - k * 0.6f), ux = Cos(q), uy = Sin(q) * 0.75f;
                    Line(g, new[] { new SKPoint(f.paw.x + ux * r0, f.paw.y + uy * r0), new SKPoint(f.paw.x + ux * r1, f.paw.y + uy * r1) }, Grey(0.1, 1 - k), 1.7f, Fade(White, 0.8 * (1 - k)));
                }
                break;
            }
            case Act.sleep when t > 1.2f:
                for (int i = 0; i < 3; i++)
                {
                    float k = ((t - 1.2f) / 2.7f + i / 3f) % 1;
                    Text(g, "Z", hx + 12 + 17 * k + Sin(k * 7) * 2, top + 2 + 36 * k, 9 + 9 * k, Grey(0.15, Math.Min(1, k * 6) * (1 - k)), White, 0.15f);
                }
                break;
            case Act.meow:
            {
                float pop = Math.Min(1, t / 0.13f), fade = Math.Max(0, (t - 0.88f) / 0.22f), size = (0.62f + 0.5f * a.loudness) * (pop < 1 ? pop * 1.12f : 1) * (1 - fade * 0.35f), al = 1 - fade;
                if (size <= 0.05f) break;
                float left = Math.Cos(a.heading) > 0.2 ? 1 : -1, w = Math.Max(60, Width(s.word, 23) + 28), half = w / 2 * size;
                float x = Math.Min(Math.Max(hx + left * 26, half + 4), Rig.CanvasW - half - 4), y = Math.Min(top + 24, Rig.CanvasH - 21);
                g.Save(); g.Translate(x, y); g.Scale(size, size);
                foreach (var (dx, dy, r) in new[] { (-left * 14, -24f, 4.2f), (-left * 18, -32f, 2.6f) }) Oval(g, SKRect.Create(dx - r, dy - r * 0.85f, 2 * r, 1.7f * r), 2, al);
                g.RotateRadians(Sin(t * 18) * 0.02f + 0.02f);
                Oval(g, SKRect.Create(-w / 2, -17, w, 34), 3, al);
                Text(g, s.word, 0, 0, 23, Grey(0.04, al), null, 0.03f); g.Restore();
                break;
            }
            case Act.purr:
            {
                for (int i = 0; i < 4; i++)
                {
                    float k = t / 1.5f - i * 0.16f; if (k <= 0 || k >= 1) continue;
                    Heart(g, hx + (i % 2 == 0 ? 1 : -1) * (17 + i * 4) + Sin(k * 8) * 2, top - 8 + 34 * k, 5.5f + i % 3 * 1.6f, Fade(accent, 1 - k * k), Fade(White, 1 - k * k));
                }
                float v = Sin(t * 45);
                foreach (int side in new[] { -1, 1 }) for (int i = 0; i < 2; i++)
                    {
                        float x = 120 + side * ((i == 0 ? 46 : 51) + v);
                        using var p = Pen(Grey(0.45, i == 0 ? 0.75 : 0.35), 1.6f); using var q = new SKPath(); q.MoveTo(x, 82); q.QuadTo(x + side * 5, 93, x, 104); g.DrawPath(q, p);
                    }
                break;
            }
            case Act.fall when t > 0.8f:
            {
                double fade = Math.Min(1, (t - 0.8) * 5) * Math.Min(1, Math.Max(0, (2.6 - t) * 4));
                for (int i = 0; i < 5; i++) { double q = i / 5.0 * 2 * Math.PI + t * 4; Star(g, hx + Cos(q) * 23, hy + 27 + Sin(q) * 7, 4.2f - Sin(q), Fade(accent, fade), Fade(White, fade)); }
                break;
            }
        }
        if (!bones) return;
        var cols = new[] { "E8536B", "4FB3E0", "E8536B", "4FB3E0", "9A6BE8", "E5B437", "62D08C", "62D08C" };
        for (int i = 0; i < f.bones.Count; i++)
        {
            var col = Style.Rgb(cols[i % 8]); var pts = f.bones[i].Select(p => new SKPoint(p.x, p.y)).ToArray(); Line(g, pts, col, 1.3f, null);
            using var fill = Brush(SKColors.White); using var pen = Pen(col, 0.7f); foreach (var q in pts) { g.DrawCircle(q, 1.5f, fill); g.DrawCircle(q, 1.5f, pen); }
        }
    }

    public static SKPaint Pen(SKColor c, float w) => new SKPaint { Color = c, StrokeWidth = w, IsStroke = true, IsAntialias = true, StrokeCap = SKStrokeCap.Round, StrokeJoin = SKStrokeJoin.Round };
    public static SKPaint Brush(SKColor c) => new SKPaint { Color = c, IsAntialias = true };
    static void Line(SKCanvas g, SKPoint[] p, SKColor c, float w, SKColor? halo)
    {
        using var path = new SKPath(); path.AddPoly(p, false);
        if (halo is SKColor h) using (var q = Pen(h, w + 2.4f)) g.DrawPath(path, q);
        using (var q = Pen(c, w)) g.DrawPath(path, q);
    }
    static void Oval(SKCanvas g, SKRect r, float w, float al)
    {
        using (var b = Brush(Fade(SKColors.White, al))) g.DrawOval(r, b);
        using (var p = Pen(Grey(0.04, al), w)) g.DrawOval(r, p);
        if (r.Width > 30) using (var p = Pen(Grey(0.04, al), w * 0.55f)) { r.Inflate(0.6f, -1); r.Offset(1.1f, -0.8f); g.DrawOval(r, p); }
    }
    static SKPath Outline(string s, float size)
    {
        var face = s.All(c => Bubble.ContainsGlyph(c)) ? Bubble : SKFontManager.Default.MatchCharacter(null, SKFontStyle.Bold, null, s.First(c => !Bubble.ContainsGlyph(c))) ?? Bubble; using var p = new SKPaint { Typeface = face, TextSize = size, FakeBoldText = !face.IsBold }; return p.GetTextPath(s, 0, 0);
    }
    static float Width(string s, float size) { using var p = Outline(s, size); return p.TightBounds.Width; }
    static void Text(SKCanvas g, string s, float x, float y, float size, SKColor c, SKColor? halo, float tilt)
    {
        if (string.IsNullOrEmpty(s) || c.Alpha == 0) return;
        using var p = Outline(s, size); var b = p.TightBounds;
        g.Save(); g.Translate(x, y); g.RotateRadians(tilt); g.Scale(1, -1); g.Translate(-b.MidX, -b.MidY);
        if (halo is SKColor h) using (var q = Pen(Fade(h, c.Alpha / 255.0 * 0.9), size * 0.2f)) g.DrawPath(p, q);
        using (var q = Brush(c)) g.DrawPath(p, q);
        g.Restore();
    }
    static void Shape(SKCanvas g, SKPath p, SKColor c, SKColor halo) { using (var q = Pen(halo, 2.4f)) g.DrawPath(p, q); using (var b = Brush(c)) g.DrawPath(p, b); }
    static void Heart(SKCanvas g, float x, float y, float r, SKColor c, SKColor halo)
    {
        SKPoint Q(float a, float b) => new SKPoint(x + a * r, y + b * r);
        using var p = new SKPath(); p.MoveTo(Q(0, -0.9f)); p.CubicTo(Q(-1.5f, 0.1f), Q(-0.8f, 1.25f), Q(0, 0.5f)); p.CubicTo(Q(0.8f, 1.25f), Q(1.5f, 0.1f), Q(0, -0.9f)); p.Close(); Shape(g, p, c, halo);
    }
    static void Star(SKCanvas g, float x, float y, float r, SKColor c, SKColor halo)
    {
        using var p = new SKPath();
        p.AddPoly(Enumerable.Range(0, 10).Select(i => { double q = i / 10.0 * 2 * Math.PI + Math.PI / 2; float k = i % 2 == 0 ? r : r * 0.48f; return new SKPoint(x + Cos(q) * k, y + Sin(q) * k); }).ToArray(), true); Shape(g, p, c, halo);
    }
}
