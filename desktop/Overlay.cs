using System;
using System.Collections.Concurrent;
using System.Collections.Generic;
using System.Diagnostics;
using System.Threading;

/// The cat on the screen. Runs on its own thread, so a busy window never makes it stutter.
sealed class Overlay
{
    readonly Model model; Thread thread, last; volatile object run;
    readonly ConcurrentQueue<Action> todo = new ConcurrentQueue<Action>(); readonly List<(double at, Action go)> later = new List<(double, Action)>();
    public Follower follower; public Yarn yarn; double now, busyUntil, extraScroll; public double scale = 1; float? said;
    public const double LoadTime = 3.6;                 // how long the "Load" demo waits
    // What the window shows of the live cat
    public volatile bool HasYarn, Hidden; public volatile Act Doing; volatile Box<float> loud; public float? Loud => loud?.v;
    sealed class Box<T> { public T v; }
    /// Self-test only: replaces the real mouse, and sees every finished frame.
    public Func<double, MouseSample?> script; public Action<double, Surface, Follower> watch; public Action done;
    public Exception failed;
    public event Action Changed;                        // any of the three above, called on the cat's thread

    public Overlay(Model m) { model = m; }
    public void Start()
    {
        if (thread != null) return;
        var me = run = new object(); var old = last; todo.Clear();      // one that is slow to end is waited for, never joined by a second
        thread = last = new Thread(() => { old?.Join(); old = null; if (run != me) return; later.Clear(); try { Loop(me); } catch (Exception e) { failed = e; Program.Oops(e); } }) { IsBackground = true, Name = "cat" };
        if (OperatingSystem.IsWindows()) thread.SetApartmentState(ApartmentState.STA);
        thread.Start();
    }
    public void Stop() { if (thread == null) return; run = null; if (Thread.CurrentThread != thread) thread.Join(3000); thread = null; HasYarn = false; loud = null; Doing = Act.idle; Changed?.Invoke(); }
    public void ToggleYarn() => todo.Enqueue(() => { if (yarn.Present) yarn.Remove(); else yarn.Toss(); });
    public void TossYarn() => todo.Enqueue(() => yarn.Toss());
    /// Picked up from the playground: already in the hand.
    public void TakeYarn() => todo.Enqueue(() => yarn.Take());

    /// Shows a reaction without doing the real thing. Waits for the tap of the click that asked for it.
    public void Demo(Act a) => todo.Enqueue(() => later.Add((now + 0.6, () =>
    {
        switch (a)
        {
            case Act.loading: busyUntil = now + LoadTime; break;
            case Act.sleep: follower.rest(); break;
            case Act.meow: said = volume ?? 0.6f; break;
            case Act.roll: extraScroll = 1; break;
            default: follower.demo = a; break;
        }
    })));
    float? volume;

    void Loop(object me)
    {
        using var desk = Desktop.Open(); desk.Listen(true); double S = desk.Scale, before = 0, slow = 1, raise = 0, fade = 1, scripted = 0, loudAt = 0; bool typing = false; (Act, bool, float?) told = default;
        using var trail = desk.Layer(); using var win = desk.Layer(); yarn = new Yarn(desk); follower = new Follower(); var powers = new Powers(); bool lit = false, blank = false;
        follower.jump(new P2(desk.x / S + 60, -desk.y / S + 30)); win.Canvas(8, 8).Clear(); win.Present(desk.x, desk.y, 0); win.Show(true);
        volume = desk.Volume; said = null; busyUntil = extraScroll = 0; desk.Forget(); var pointer = (Arrow)(-1); var clock = Stopwatch.StartNew();
        void Stack() { yarn.Stack(win); if (lit) trail.Under(win); }
        try
        {
            while (run == me)
            {
                now = clock.Elapsed.TotalSeconds; double dt = Math.Clamp(now - before, 0.001, 0.05); before = now; slow += dt; raise += dt;
                while (todo.TryDequeue(out var job)) job();
                for (int i = later.Count - 1; i >= 0; i--) if (later[i].at <= now) { var go = later[i].go; later.RemoveAt(i); go(); }
                desk.Listen(slow > 0.2);
                if (slow > 0.2)
                {
                    slow = 0; double s2 = desk.Scale; if (s2 != S) { follower.jump(new P2(follower.pos.x * S / s2, follower.pos.y * S / s2)); S = s2; }     // moved to a screen with another zoom level
                    var v = desk.Volume; if (v is float a && volume is float b && Math.Abs(a - b) > 0.004f) said = a; volume = v;
                }
                MouseSample m;
                if (script != null) { scripted += dt; if (!(script(scripted) is MouseSample x)) { done?.Invoke(); return; } m = x; }
                else
                {
                    m = new MouseSample { p = new P2(desk.x / S, -desk.y / S), left = desk.left, right = desk.right, other = desk.other, leftClicks = desk.leftClicks, rightClicks = desk.rightClicks, otherClicks = desk.otherClicks, scroll = desk.scroll, volume = said, busy = desk.busy || now < busyUntil, small = desk.menu };
                    if (extraScroll > 0) { extraScroll -= dt; m.scroll += 300 * dt; }
                    said = null; if (desk.typed && model.set.hideTyping && follower.idle > 0.3) typing = true;
                }
                desk.Forget();

                double k = model.set.size / 100; follower.size = k; follower.allowSleep = model.set.naps;
                var was = follower.pos; follower.step(dt, m); var style = model.Current; var act = follower.anim.act;
                if (script == null && follower.cue is Act cue) model.Sound(cue);
                if (follower.idle < 0.05) typing = false;
                if (m.volume is float now2) { loud = new Box<float> { v = now2 }; loudAt = now; } else if (loud != null && now - loudAt > 1.4) loud = null;
                bool away = desk.away && script == null;

                // Asked again now and then, because the system reloads its pointers when the theme changes.
                var want = script != null || !model.set.hidePointer || away ? Arrow.own : model.set.showDot && !typing ? Arrow.dot : Arrow.none;
                if (want != pointer || raise > 2) desk.Point(pointer = want);
                if (raise > 2) { raise = 0; Stack(); }

                Hidden = typing; scale = S; fade += ((typing || away ? 0 : 1) - fade) * (1 - Math.Exp(-10 * dt)); double alpha = fade * model.set.opacity;
                bool heavy = false; double z = S * k * follower.shrink, x0 = follower.pos.x * S - Rig.OriginX * z, y0 = -follower.pos.y * S + Rig.OriginY * z;
                int l = (int)Math.Floor(x0), bottom = (int)Math.Ceiling(y0), w = (int)Math.Ceiling(Rig.CanvasW * z) + 1, h = (int)Math.Ceiling(Rig.CanvasH * z) + 1;
                if (fade > 0.01 || script != null)
                {
                    var c = win.Canvas(w, h); Still.Live(c, follower.anim, style, (float)z, (float)((l - x0) / z), (float)((y0 - bottom) / z));
                    heavy = c.Heavy; blank = false; win.Present(l, bottom - h, alpha); watch?.Invoke(scripted, c, follower);
                }
                else if (!blank) { blank = true; win.Canvas(8, 8).Clear(); win.Present(l, bottom - h, 0); }

                // The trail lies behind the hero, in a window just large enough for it.
                double q = k * follower.shrink, g = follower.anim.heading; powers.Step(dt, style, follower.pos, q, act, follower.cue, new P2(follower.pos.x + Math.Cos(g) * 33 * q, follower.pos.y + Math.Sin(g) * 33 * 0.42 * q), quiet: alpha < 0.25);
                var sparks = powers.Empty ? null : powers.Sparks(style, q); bool show = sparks != null && sparks.Count > 0;
                if (show)
                {
                    var box = Powers.Bounds(sparks); int tx = (int)Math.Floor(box.l * S), ty = (int)Math.Floor(-box.t * S);
                    int tw = Math.Min(4096, (int)((box.r - box.l) * S) / 128 * 128 + 256), th = Math.Min(4096, (int)((box.t - box.b) * S) / 128 * 128 + 256); var c = trail.Canvas(tw, th); c.Clear();
                    c.g.ResetMatrix(); c.g.Translate(-tx, -ty); c.g.Scale((float)S, -(float)S); Powers.Draw(c.g, sparks); trail.Present(tx, ty, alpha);
                    if (!lit) { trail.Show(true); lit = true; Stack(); }
                }
                else if (lit) trail.Show(false);
                lit = show;

                yarn.Step(dt, m.left, S); if (yarn.Sort((-yarn.At.y / S - follower.pos.y) / q)) Stack();
                var news = (act, yarn.Present, loud?.v); if (news != told) { told = news; Doing = act; HasYarn = yarn.Present; Changed?.Invoke(); }

                // Napping costs next to nothing: drop the frame rate when little is happening.
                bool quiet = follower.idle > 1.5 && M.hypot(follower.pos.x - was.x, follower.pos.y - was.y) < 0.05 && !yarn.Moving && !lit;
                if (script != null) Thread.Sleep(8);
                else if (act == Act.sleep && follower.idle > 45 || fade < 0.01) Thread.Sleep(55);
                else if (quiet) Thread.Sleep(heavy ? 60 : 30);
                    else if (heavy) Thread.Sleep(20);
                else desk.NextFrame();
            }
        }
        finally { yarn.Remove(); desk.Point(Arrow.own); }
    }
}

/// A ball of yarn that lives on the screen. Drag it, throw it, or let the cat bump into it. Real pixels, y down.
sealed class Yarn
{
    readonly Desktop desk; Layer win; double x, y, vx, vy, spin, lx, ly, S = 1; bool grabbed, gone;
    const double R = 17;
    public bool Present => win != null;
    public bool Behind { get; private set; }
    public bool Moving => win != null && (grabbed || M.hypot(vx, vy) > 3);
    public (double x, double y) At => (x, y);
    public Yarn(Desktop d) { desk = d; }

    void Appear()
    {
        S = desk.Scale; gone = Behind = false; win ??= desk.Layer(true); win.grab = Grab; win.putAway = () => gone = true;
        x = lx = desk.x; y = ly = desk.y; vx = vy = 0; Paint(); win.Show(true); win.Raise();
    }
    /// Farther up the screen than the cat's feet is farther away, so the cat hides it. True when that changed; the two limits keep it from flickering.
    public bool Sort(double up) { bool was = Behind; Behind = win != null && up > (was ? 2 : 5); return was != Behind; }
    public void Stack(Layer cat) { if (win == null || Behind) { cat.Raise(); win?.Under(cat); } else { win.Raise(); cat.Under(win); } }
    void Grab() { grabbed = true; vx = vy = 0; }
    public void Toss() { Appear(); vx = M.random(380, 620) * (M.random(0, 1) < 0.5 ? 1 : -1) * S; vy = M.random(-300, 300) * S; }
    public void Take() { Appear(); Grab(); }
    public void Remove() { win?.Dispose(); win = null; grabbed = false; }

    public void Step(double dt, bool held, double scale)
    {
        if (win == null) return;
        if (gone) { Remove(); return; }
        double px = (desk.x - lx) / dt, py = (desk.y - ly) / dt, r = R * S; lx = desk.x; ly = desk.y; bool was = Moving; var at = (x, y);
        if (grabbed)
        {
            if (held) { vx += (px - vx) * 0.35; vy += (py - vy) * 0.35; spin += (desk.x - x) / r; x = desk.x; y = desk.y; }
            else { grabbed = false; double s = M.hypot(vx, vy), top = 1600 * S; if (s > top) { vx *= top / s; vy *= top / s; } }
        }
        else
        {
            double ox = x - desk.x, oy = y - desk.y, d = M.hypot(ox, oy), sp = M.hypot(px, py);
            if (!held && d < r + 4 && sp > 420 * S) { double n = Math.Max(d, 1), push = Math.Min(700 * S, sp * 0.45); vx = ox / n * push * 0.4 + px / sp * push; vy = oy / n * push * 0.4 + py / sp * push; }
            x += vx * dt; y += vy * dt; spin += vx * dt / r; double f = Math.Exp(-1.5 * dt); vx *= f; vy *= f;
            if (M.hypot(vx, vy) < 3) vx = vy = 0;
            var b = desk.Room((int)x, (int)y);
            if (x < b.l + r) { x = b.l + r; vx = Math.Abs(vx) * 0.7; } if (x > b.r - r) { x = b.r - r; vx = -Math.Abs(vx) * 0.7; }
            if (y < b.t + r) { y = b.t + r; vy = Math.Abs(vy) * 0.7; } if (y > b.b - r) { y = b.b - r; vy = -Math.Abs(vy) * 0.7; }
        }
        if (Moving || was || at != (x, y)) Paint();
    }
    void Paint() { int n = (int)(64 * S); var c = win.Canvas(n, n); c.Clear(); Draw(c, (float)S, spin); win.Present((int)(x - n / 2.0), (int)(y - n / 2.0), 1); }

    public static void Draw(Surface to, float scale, double spin)
    {
        var g = to.g; Effects.Setup(g, to.h, scale); const float r = 16; var color = Style.Rgb("E5B437");
        using var ground = Effects.Brush(new SkiaSharp.SKColor(0, 0, 0, 36)); using var white = Effects.Pen(SkiaSharp.SKColors.White, 4.6f); using var paper = Effects.Brush(SkiaSharp.SKColors.White); using var thread = Effects.Pen(color, 2); using var gold = Effects.Brush(color); using var dark = Effects.Pen(Style.Rgb("B98A1E"), 1.1f);
        using var tail = new SkiaSharp.SKPath(); tail.MoveTo(38, 18); tail.CubicTo(48, 8, 52, 22, 61, 15); using var ball = new SkiaSharp.SKPath(); ball.AddCircle(0, 0, r);
        g.DrawOval(SkiaSharp.SKRect.Create(20, 11, 34, 11), ground); g.DrawPath(tail, white); g.DrawCircle(32, 32, r + 1.8f, paper); g.DrawPath(tail, thread);
        g.Save(); g.Translate(32, 32); g.DrawPath(ball, gold); g.ClipPath(ball, SkiaSharp.SKClipOperation.Intersect, true);
        foreach (var (turn, lines) in new[] { (0.5, 5), (-1.0, 4), (2.2, 4) })
        {
            g.Save(); g.RotateRadians((float)(turn - spin));
            for (int i = 0; i < lines; i++) { float q = 3 + i * 3.2f; using var p = new SkiaSharp.SKPath(); p.MoveTo(-r, q - 5); p.QuadTo(0, q + 7, r * 0.7f, q - 3); g.DrawPath(p, dark); }
            g.Restore();
        }
        g.Restore();
    }
}
