using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using SkiaSharp;

/// Draws one live character, or a still picture of one: gallery, icons, test sheets.
static class Still
{
    static readonly SKRect Whole = new SKRect(0, 0, Rig.CanvasW, Rig.CanvasH);

    /// Draws the character as it is right now. (ox, oy) is the canvas point at the bottom left corner of the picture.
    public static void Live(Surface to, Animator a, Style s, float scale, float ox = 0, float oy = 0, bool bones = false, float shadow = 1, Func<Pose, Pose> tweak = null)
    {
        bool pic = s.animal == Animal.picture; a.biped = s.animal == Animal.chibi;
        var f = Rig.Build(tweak == null ? a.pose : tweak(a.pose), s, a.heading + a.spin, a.eyes, a.act == Act.loading ? M.frac(a.time * 1.1f) : -1, a.time, shadow, a.wind);
        if (pic) to.Clear(); else Renderer.Shared.Draw(f, to, scale, ox, oy);
        if (!pic && !bones && !Effects.Active(a)) return;
        Effects.Setup(to.g, to.h, scale, ox, oy); if (pic) Sticker.Draw(to.g, a, s); Effects.Draw(to.g, a, f, s, bones && !pic);
    }

    public static SKImage Image(Style s, Act act = Act.idle, float t = 0, float heading = -2.3f, float scale = 2, SKRect? crop = null, float shadow = 1, bool bones = false, Func<Pose, Pose> tweak = null)
    {
        var a = new Animator { heading = heading, biped = s.animal == Animal.chibi }; if (act == Act.walk) a.gait = 1.6f; else if (act == Act.run) a.gait = 2.6f;
        a.play(act); a.seek(t); return Paint(s, a, scale, crop ?? Whole, shadow, bones, tweak);
    }
    /// One frame of a move, just as the window plays it.
    public static SKImage Frame(Style s, Act act, int n, float scale)
    {
        var a = new Animator { heading = act == Act.fall ? Clip.Flat : Clip.Facing, loudness = Clip.Quiet }; a.cel = Clip.Of(act, a.heading, s.animal == Animal.chibi).At(n); return Paint(s, a, scale, Whole, 1, false, null);
    }
    static SKImage Paint(Style s, Animator a, float scale, SKRect r, float shadow, bool bones, Func<Pose, Pose> tweak)
    {
        using var to = new Surface(Math.Max(1, (int)(r.Width * scale)), Math.Max(1, (int)(r.Height * scale)));
        if (s.animal == Animal.picture) { Effects.Setup(to.g, to.h, scale, r.Left, r.Top); Sticker.Put(to.g, s, 60, 46, 120, 120); }
        else Live(to, a, s, scale, r.Left, r.Top, bones, shadow, tweak);
        return to.Image();
    }

    /// Just the head, for the icon in the corner of the screen.
    public static SKImage Head(Style s, int px)
    {
        bool chibi = s.animal == Animal.chibi; float side = chibi ? 92 : s.animal == Animal.bunny ? 106 : 78; if (s.animal == Animal.picture) return Fit(Sticker.Image(s), px);
        return Image(s, Act.sit, 0, -1.75f, px / side + 0.0001f, SKRect.Create(120 - side / 2, chibi ? 66 : 92, side, side), 0, false, p => { p.headPitch = 0.3f; p.headRoll = 0.1f; p.eyeOpen = 1; p.earBack = 0; return p; });
    }
    /// The mark in the window's header: the cat lying down, so there is a head and a tail.
    public static SKImage Logo(Style s, int px)
    {
        if (s.animal == Animal.chibi) return Head(s, px); float side = s.animal == Animal.bunny ? 100 : 76; if (s.animal == Animal.picture) return Fit(Sticker.Image(s), px);
        return Image(s, Act.lie, 2, -1.95f, px / side + 0.0001f, SKRect.Create(126 - side / 2, 49, side, side), 0);
    }
    static SKImage Fit(SKImage i, int px) { using var to = new Surface(px, px); using var p = Smooth(); to.g.DrawImage(i, new SKRect(0, 0, px, px), p); return to.Image(); }
    public static SKPaint Smooth() => new SKPaint { FilterQuality = SKFilterQuality.High, IsAntialias = true };

    public static SKImage AppIcon(Style s, int px)
    {
        using var to = new Surface(px, px); float m = px * 0.02f, w = px - 2 * m; var r = SKRect.Create(m, m, w, w);
        using var shape = new SKRoundRect(r, w * 0.225f); to.g.ClipRoundRect(shape, SKClipOperation.Intersect, true);
        using (var q = new SKPaint { Shader = SKShader.CreateLinearGradient(new SKPoint(0, 0), new SKPoint(0, px), new[] { Style.Rgb("F3CB57"), Style.Rgb("DDA526") }, SKShaderTileMode.Clamp) }) to.g.DrawPaint(q);
        using var p = Smooth();
        if (s.animal == Animal.picture) { r.Inflate(-w * 0.11f, -w * 0.11f); to.g.DrawImage(Sticker.Image(s), r, p); return to.Image(); }
        bool chibi = s.animal == Animal.chibi; float side = chibi ? 104 : s.animal == Animal.bunny ? 132 : 95;
        using (var i = Image(s, Act.sit, 0, -1.85f, px / side + 0.0001f, SKRect.Create(120 - side / 2, chibi ? 58 : 80, side, side), 0, false, x => { x.headRoll = 0.1f; x.headPitch = 0.3f; x.tailSide = 0; x.tailUp = 0; x.eyeOpen = 1; x.earBack = 0; return x; })) to.g.DrawImage(i, r, p);
        return to.Image();
    }

    static byte[] Png(SKImage i) { using var d = i.Encode(SKEncodedImageFormat.Png, 100); return d.ToArray(); }
    public static void Save(SKImage i, string path) => File.WriteAllBytes(path, Png(i));

    /// Writes an .ico with the usual sizes.
    public static void Ico(Style s, string path)
    {
        var sizes = new[] { 16, 20, 24, 32, 40, 48, 64, 128, 256 }; var parts = sizes.Select(n => { using var big = AppIcon(s, n * 4); using var i = Fit(big, n); return Png(i); }).ToArray();
        using var o = new BinaryWriter(File.Create(path)); o.Write((short)0); o.Write((short)1); o.Write((short)sizes.Length); int at = 6 + 16 * sizes.Length;
        for (int i = 0; i < sizes.Length; i++) { o.Write((byte)sizes[i]); o.Write((byte)sizes[i]); o.Write((short)0); o.Write((short)1); o.Write((short)32); o.Write(parts[i].Length); o.Write(at); at += parts[i].Length; }
        foreach (var p in parts) o.Write(p);
    }

    /// The same contact sheet as the Mac app's --sheet, so the two can be compared side by side.
    public static void Sheet(string path, string id = null, float zoom = 1)
    {
        var acts = new (Act a, float[] t)[] { (Act.idle, new[] { 0, 0.6f, 1.2f, 1.7f }), (Act.walk, new[] { 0, 0.15f, 0.3f, 0.45f }), (Act.run, new[] { 0, 0.1f, 0.2f, 0.3f }), (Act.sit, new[] { 0, 0.8f, 1.6f, 2.4f }), (Act.loading, new[] { 0, 0.4f, 0.9f, 1.3f }), (Act.sleep, new[] { 0.6f, 1.5f, 2.4f, 3.3f }),
            (Act.leftPaw, new[] { 0.03f, 0.12f, 0.2f, 0.4f }), (Act.rightPaw, new[] { 0.03f, 0.12f, 0.2f, 0.4f }), (Act.bothPaws, new[] { 0.03f, 0.12f, 0.2f, 0.4f }), (Act.fall, new[] { 0.2f, 0.5f, 1.4f, 2.4f }), (Act.purr, new[] { 0.2f, 0.7f, 1.0f, 1.5f }), (Act.stretch, new[] { 0.1f, 0.3f, 0.6f, 1.0f }),
            (Act.meow, new[] { 0.08f, 0.3f, 0.6f, 1.0f }), (Act.roll, new[] { 0, 0.3f, 0.7f, 1.0f }), (Act.drag, new[] { 0, 0.2f, 0.4f, 0.6f }), (Act.wake, new[] { 0.05f, 0.3f, 0.5f, 0.8f }) };
        int cw = (int)(200 * zoom), chh = (int)(184 * zoom); var B = Style.Builtins.ToArray(); if (B.FirstOrDefault(s => s.id == id) is Style first) B[0] = B[1] = first; int rows = 10 + (B.Length + 7) / 8;
        using var sheet = new Surface(cw * 8, chh * rows); using var p = Smooth(); sheet.g.Clear(Style.Rgb("E8E8E8"));
        void Put(SKImage i, int col, int row) { using (i) sheet.g.DrawImage(i, SKRect.Create(col * cw, row * chh, cw, chh), p); }
        for (int n = 0; n < acts.Length; n++) for (int k = 0; k < 4; k++) Put(Image(B[0], acts[n].a, acts[n].t[k], scale: zoom, bones: n == 0 && k == 3), n % 2 * 4 + k, n / 2);
        for (int k = 0; k < 8; k++) { Put(Image(B[0], Act.walk, 0.2f, k * M.PI / 4, zoom), k, 8); Put(Image(B[1], Act.walk, 0.2f, k * M.PI / 4, zoom), k, 9); }
        for (int k = 0; k < B.Length; k++) Put(Image(B[k], new[] { Act.idle, Act.sit, Act.run }[k / 9 % 3], scale: zoom), k % 8, 10 + k / 8);
        using var o = sheet.Image(); Save(o, path);
    }

    /// Test sheet: every hero running, tapping and turning, on light and dark.
    public static void Heroes(string path)
    {
        var list = Style.Builtins.Where(s => s.hero != Power.none).ToArray(); const float k = 0.9f; const int H = 260; using var all = new Surface(1560, H * list.Length);
        for (int n = 0; n < list.Length; n++) for (int col = 0; col < 3; col++)
            {
                var s = list[n]; var f = new Follower { size = k }; var p = new Powers(); f.jump(new P2(col == 1 ? 230 : 60, 90));
                for (int i = 0, end = col == 1 ? 70 : 34; i < end; i++)
                {
                    var m = new MouseSample { p = col == 1 ? new P2(260, 90) : new P2(60 + i * 12.5, 95 + 45 * Math.Sin(i * 0.12)), leftClicks = col == 1 && i == 60 ? 1 : 0 };
                    f.step(1 / 60.0, m); double h = f.anim.heading; p.Step(1 / 60.0, s, f.pos, k, f.anim.act, f.cue, new P2(f.pos.x + Math.Cos(h) * 33 * k, f.pos.y + Math.Sin(h) * 14 * k));
                }
                using var one = new Surface(520, H); one.g.Clear(Style.Rgb(col < 2 ? "F4F4F2" : "23252B")); Effects.Setup(one.g, H, 1); Powers.Draw(one.g, p.Sparks(s, k));
                using var cat = new Surface((int)(240 * k), (int)(220 * k)); Live(cat, f.anim, s, k); using var c = cat.Image();
                one.g.ResetMatrix(); one.g.DrawImage(c, (float)f.pos.x - 120 * k, H - ((float)f.pos.y - 58 * k) - cat.h); using var o = one.Image(); all.g.DrawImage(o, col * 520, n * H);
            }
        using var i2 = all.Image(); Save(i2, path);
    }
}

/// "Picture" characters: an emoji or the user's own image with a sticker edge.
static class Sticker
{
    static readonly Dictionary<string, SKImage> cache = new Dictionary<string, SKImage>();
    const int N = 360;

    public static SKImage Image(Style s)
    {
        string key = $"{s.emoji}|{s.imageFile}|{s.outline}|{s.outlineWidth}";
        lock (cache) { if (cache.TryGetValue(key, out var hit)) return hit; if (cache.Count > 30) cache.Clear(); return cache[key] = Make(s); }
    }
    static SKImage Make(Style s)
    {
        using var art = new Surface(N, N); using var o = new Surface(N, N); using var p = Still.Smooth(); bool done = false;
        if (s.imageFile != null) using (var i = SKImage.FromEncodedData(Path.Combine(Store.Folder, Path.GetFileName(s.imageFile))))
                if (i != null) { float k = Math.Min(300f / i.Width, 300f / i.Height), w = i.Width * k, h = i.Height * k; art.g.DrawImage(i, SKRect.Create(180 - w / 2, 330 - h, w, h), p); done = true; }      // null: the picture was removed or is damaged
        if (!done) Emoji(art.g, string.IsNullOrEmpty(s.emoji) ? "\U0001F43E" : s.emoji);
        using var a = art.Image(); float width = 10 * s.outlineWidth;
        using (var tint = new SKPaint { ColorFilter = SKColorFilter.CreateBlendMode(Style.Rgb(s.outline), SKBlendMode.SrcIn), IsAntialias = true })
            for (int i = 0; i < 32; i++) { double q = i / 32.0 * 2 * Math.PI; o.g.DrawImage(a, (float)Math.Cos(q) * width, (float)Math.Sin(q) * width, tint); }
        o.g.DrawImage(a, 0, 0); return o.Image();
    }
    /// Centred in the picture. Families and flags are several characters that a font joins into one drawing, which is HarfBuzz' work.
    static void Emoji(SKCanvas g, string s)
    {
        using var face = SKFontManager.Default.MatchCharacter(null, SKFontStyle.Normal, new[] { "und-Zsye" }, char.ConvertToUtf32(s, 0)) ?? SKTypeface.CreateDefault();
        using var stream = face.OpenStream(out int index); using var data = SKData.Create(stream); using var blob = new HarfBuzzSharp.Blob(data.Data, (int)data.Size, HarfBuzzSharp.MemoryMode.ReadOnly);
        using var hf = new HarfBuzzSharp.Face(blob, index); using var hb = new HarfBuzzSharp.Font(hf); using var b = new HarfBuzzSharp.Buffer(); b.AddUtf16(s); b.GuessSegmentProperties(); hb.Shape(b);
        using var font = new SKFont(face, 230); var ids = b.GlyphInfos.Select(i => (ushort)i.Codepoint).ToArray(); var box = new SKRect(); float x = 0; var rects = new SKRect[ids.Length]; var wide = new float[ids.Length]; using var p = Still.Smooth(); font.GetGlyphWidths(ids, wide, rects, p); var at = new SKPoint[ids.Length];
        for (int i = 0; i < ids.Length; i++) { at[i] = new SKPoint(x, 0); var r = rects[i]; r.Offset(x, 0); if (!r.IsEmpty) { if (box.IsEmpty) box = r; else box.Union(r); } x += wide[i]; }
        if (box.IsEmpty) return; using var make = new SKTextBlobBuilder(); make.AddPositionedRun(ids, font, at); using var text = make.Build();
        float k = Math.Min(1.15f, Math.Min(300 / box.Width, 300 / box.Height)); g.Save(); g.Translate(180, 180); g.Scale(k); g.DrawText(text, -box.MidX, -box.MidY, p); g.Restore();
    }
    /// Draws into y-up canvas units.
    public static void Put(SKCanvas g, Style s, float x, float y, float w, float h) { using var p = new SKPaint { FilterQuality = SKFilterQuality.Medium, IsAntialias = true }; g.Save(); g.Translate(x, y + h); g.Scale(1, -1); g.DrawImage(Image(s), new SKRect(0, 0, w, h), p); g.Restore(); }

    public static void Draw(SKCanvas g, Animator a, Style s)
    {
        double t = a.t, T = a.time, w = a.phase * 2 * Math.PI, left = Math.Cos(a.heading) <= 0 ? 1 : -1, x = 0, y = 0, rot = 0, sx = 1, sy = 1;
        switch (a.act)
        {
            case Act.walk: case Act.drag: y = Math.Abs(Math.Sin(w)) * 9; rot = Math.Sin(w) * 0.12; sy = 1 + Math.Sin(w * 2) * 0.05; sx = 2 - sy; break;
            case Act.run: y = Math.Abs(Math.Sin(w)) * 16; rot = left * 0.2 + Math.Sin(w) * 0.08; sy = 1 + Math.Abs(Math.Sin(w)) * 0.1; sx = 2 - sy; break;
            case Act.leftPaw: case Act.rightPaw: case Act.bothPaws: { double k = t < Acts.Hit ? -0.5 * Math.Sin(t / Acts.Hit * Math.PI) : Math.Max(0, 1 - (t - Acts.Hit) / 0.3); sy = 1 - 0.25 * k; sx = 1 + 0.2 * k; rot = left * 0.18 * k; break; }      // up, then down
            case Act.fall: rot = t < 0.8 ? t / 0.8 * 4 * Math.PI : Math.PI * 0.5 * left * Math.Min(1, Math.Max(0, (2.6 - t) * 3)); y = t < 0.8 ? 8 : 0; break;
            case Act.purr: rot = Math.Sin(T * 12) * 0.12; x = Math.Sin(T * 40) * 0.8; break;
            case Act.roll: rot = a.rollAngle * left; break;
            case Act.sleep: case Act.lie: { double k = Math.Min(1, t * 2); sy = 1 - 0.28 * k + Math.Sin(T * 1.6) * 0.03; sx = 1 + 0.14 * k; break; }
            case Act.meow: sy = 1 + Math.Sin(Math.Min(1, t) * Math.PI) * 0.14; sx = 2 - sy; break;
            case Act.stretch: case Act.wake: sx = 1 + Math.Sin(Math.Min(1, t) * Math.PI) * 0.22; sy = 2 - sx; break;
            case Act.loading: rot = Math.Sin(T * 3) * 0.15; break;
            default: sy = 1 + Math.Sin(T * 2.4) * 0.025; sx = 2 - sy; break;
        }
        const float D = 78; bool spin = a.act == Act.roll || a.act == Act.fall; float foot = spin ? 0.5f : s.imageFile == null ? 0.2f : 0.08f;
        using (var b = Effects.Brush(new SKColor(0, 0, 0, 33))) g.DrawOval(SKRect.Create(122 - 28 * (float)sx, 50, 60 * (float)sx, 16), b);
        g.Save(); g.Translate(120 + (float)x, 58 + (float)y + (spin ? D * 0.42f : 0)); g.RotateRadians((float)rot); g.Scale((float)sx, (float)sy); Put(g, s, -D / 2, -D * foot, D, D); g.Restore();
    }
}
