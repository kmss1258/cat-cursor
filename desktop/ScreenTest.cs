using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using System.Threading;
using System.Threading.Tasks;
using System.Linq;
using Avalonia;
using Avalonia.Controls;
using Avalonia.VisualTree;

/// Moves the real pointer and presses real buttons, so run it only on a machine nobody is using.
abstract class Hands
{
    public static Hands Make() => OperatingSystem.IsWindows() ? new WindowsHands() : new LinuxHands();
    public int w, h;
    public abstract void Move(int x, int y);
    public abstract void Press(int button, bool down);      // 1 left, 2 middle, 3 right
    public abstract void Scroll();
    public abstract void Type();
    public abstract (int x, int y) At();
    public abstract long Pointer();                         // changes when the arrow is swapped
    public virtual bool Dotted => true;                     // the middle of the dot is really on the screen
    public abstract void Shot(string path);
}
sealed class WindowsHands : Hands
{
    public WindowsHands() { w = Native.GetSystemMetrics(0); h = Native.GetSystemMetrics(1); }
    public override void Move(int x, int y) => WindowsDesktop.Send((x * 65536 + 32768) / w, (y * 65536 + 32768) / h, 0, 0x8001);
    public override void Press(int b, bool down) => WindowsDesktop.Send(0, 0, 0, b == 1 ? down ? 2 : 4 : b == 3 ? down ? 8 : 0x10 : down ? 0x20 : 0x40);
    public override void Scroll() => WindowsDesktop.Send(0, 0, -120, 0x800);
    [DllImport("user32.dll")] static extern void keybd_event(byte key, byte scan, int flags, IntPtr extra);
    public override void Type() { keybd_event(0x41, 0, 0, 0); keybd_event(0x41, 0, 2, 0); }
    public override (int x, int y) At() { Native.GetCursorPos(out var p); return (p.x, p.y); }
    public override long Pointer() => WindowsPointer.Fingerprint();
    public override void Shot(string path) => WindowsDesktop.Shot(path);
}
sealed unsafe class LinuxHands : Hands
{
    [DllImport("libX11.so.6")] static extern int* XGetImage(IntPtr d, nint w, int x, int y, uint ww, uint h, nuint planes, int format);
    [DllImport("libX11.so.6")] static extern nint XCreateFontCursor(IntPtr d, uint shape);
    [DllImport("libX11.so.6")] static extern int XDefineCursor(IntPtr d, nint w, nint c);
    [DllImport("libXfixes.so.3")] static extern void XFixesSetCursorName(IntPtr d, nint c, string n);
    readonly IntPtr d = X.XOpenDisplay(IntPtr.Zero); readonly nint root;
    public LinuxHands() { root = X.XDefaultRootWindow(d); w = X.XDisplayWidth(d, 0); h = X.XDisplayHeight(d, 0); nint c = XCreateFontCursor(d, 68); XFixesSetCursorName(d, c, "left_ptr"); XDefineCursor(d, root, c); X.XSync(d, 0); }
    public override void Move(int x, int y) { X.XTestFakeMotionEvent(d, -1, x, y, 0); X.XFlush(d); }
    public override void Press(int b, bool down) { X.XTestFakeButtonEvent(d, (uint)b, down ? 1 : 0, 0); X.XFlush(d); }
    public override void Scroll() { Press(5, true); Press(5, false); }
    public override void Type() { uint k = X.XKeysymToKeycode(d, 'a'); X.XTestFakeKeyEvent(d, k, 1, 0); X.XTestFakeKeyEvent(d, k, 0, 0); X.XFlush(d); }
    public override (int x, int y) At() { X.XQueryPointer(d, root, out _, out _, out int x, out int y, out _, out _, out _); return (x, y); }
    /// The dot is a window here, so what counts is the picture around the pointer.
    public override long Pointer() { var (x, y) = At(); using var s = Grab(x - 5, y - 5, 10, 10); long n = 0; for (int i = 0; i < 100; i++) n = n * 31 + ((uint*)s.bits)[i]; return n; }
    public override bool Dotted { get { var (x, y) = At(); using var s = Grab(x, y, 1, 1); return *(uint*)s.bits == 0xFF404040; } }
    Surface Grab(int x, int y, int ww, int hh)
    {
        X.XSync(d, 0); var i = XGetImage(d, root, x, y, (uint)ww, (uint)hh, unchecked((nuint)(-1)), 2); var s = new Surface(ww, hh); if (i == null) return s; var from = *(byte**)(i + 4); int row = i[11];
        for (int q = 0; q < hh; q++) for (int p = 0; p < ww; p++) ((uint*)s.bits)[q * ww + p] = ((uint*)(from + q * row))[p] | 0xFF000000; X.XFree((IntPtr)from); X.XFree((IntPtr)i); return s;
    }
    public override void Shot(string path) { using var s = Grab(0, 0, w, h); using var i = s.Image(); Still.Save(i, path); }
}

static partial class SelfTest
{
    /// Puts the real overlay on the real screen, first with a scripted pointer, then with simulated mouse input.
    public static bool Screen(string dir)
    {
        Directory.CreateDirectory(dir); var hand = Hands.Make(); hand.Move(hand.w / 2, hand.h / 2); double cx = hand.w / 2.0, cy = -hand.h / 2.0; var seen = new HashSet<Act>(); int n = 0, frames = 0; double next = 0; var end = new ManualResetEvent(false);
        var model = new Model(); model.set.sounds = false; model.set.hidePointer = model.set.showDot = true; model.Select("voltpaw"); var o = new Overlay(model) { done = () => end.Set() };
        o.script = t =>
        {
            var m = At(cx, cy);
            if (t < 1.5) m.p = new P2(cx + 300 * Math.Cos(t * 3), cy + 160 * Math.Sin(t * 3));
            else if (t < 3) m.leftClicks = t > 2.2 && !seen.Contains(Act.leftPaw) ? 1 : 0;
            else if (t < 4) m.scroll = 5;
            else if (t < 5.5) m.volume = t > 4.4 && !seen.Contains(Act.meow) ? 0.8f : null;
            else if (t < 7) m.p = new P2(cx + 160 * Math.Sin(t * 25), cy);
            else if (t > 10) return null;
            return m;
        };
        o.watch = (t, s, f) => { frames++; seen.Add(f.anim.act); if (t > next) { next = t + 0.5; using var i = s.Image(); Still.Save(i, Path.Combine(dir, $"frame{++n:00}.png")); } };
        var w = Stopwatch.StartNew(); o.Start(); Thread.Sleep(1200); hand.Shot(Path.Combine(dir, "trail.png")); Thread.Sleep(3600); hand.Shot(Path.Combine(dir, "screen.png")); end.WaitOne(20000); double secs = w.Elapsed.TotalSeconds; o.Stop();
        Check("the cat runs on screen", o.failed == null && frames > 50, $"{frames} frames in {secs:0.0} s, drawn by {Renderer.Shared.Name} {o.failed}");
        foreach (var a in new[] { Act.run, Act.leftPaw, Act.roll, Act.meow, Act.fall }) Check("shows " + a, seen.Contains(a));

        // Real input, sent through the system itself
        model.Select("marmalade"); model.set.size = 40; long arrow = hand.Pointer(); seen.Clear(); o = new Overlay(model) { watch = (t, s, f) => { lock (seen) seen.Add(f.anim.act); } };
        o.Start(); Thread.Sleep(1500); long dot = hand.Pointer(); Check("the arrow turns into a dot", dot != arrow && hand.Dotted);
        bool Saw(Act a) { lock (seen) return seen.Contains(a); }
        void Click(int b) { hand.Press(b, true); Thread.Sleep(60); hand.Press(b, false); Thread.Sleep(700); }
        for (int i = 0; i < 40; i++) { hand.Move((int)(hand.w * (0.3 + i * 0.01)), hand.h / 2); Thread.Sleep(15); } Thread.Sleep(900); var at = hand.At(); Check("simulated mouse moves the pointer", Math.Abs(at.x - 0.69 * hand.w) < 5, at.x); Check("follows the real pointer", Saw(Act.run) || Saw(Act.walk)); double S = o.scale;
        Check("stands at the real pointer", M.hypot(o.follower.pos.x - at.x / S, o.follower.pos.y + at.y / S) < 45, $"{o.follower.pos.x:0},{o.follower.pos.y:0} pointer {at.x},{at.y}"); hand.Shot(Path.Combine(dir, "live.png"));
        Click(1); Check("hears a left click", Saw(Act.leftPaw)); Click(3); Check("hears a right click", Saw(Act.rightPaw)); Click(2); Check("hears a middle click", Saw(Act.bothPaws));
        for (int i = 0; i < 6; i++) { hand.Scroll(); Thread.Sleep(60); } Thread.Sleep(300); Check("hears scrolling", Saw(Act.roll));
        Thread.Sleep(900); for (int i = 0; i < 6; i++) { hand.Type(); Thread.Sleep(80); } Thread.Sleep(400); Check("steps aside while typing", o.Hidden); for (int i = 1; i <= 5; i++) { hand.Move(at.x - i, at.y); Thread.Sleep(100); } Check("and comes back", !o.Hidden && hand.Dotted);
        o.TossYarn(); Thread.Sleep(500); Check("throws the yarn", o.HasYarn && o.failed == null); hand.Shot(Path.Combine(dir, "yarn.png")); o.ToggleYarn(); Thread.Sleep(300); Check("puts the yarn away", !o.HasYarn);
        hand.Move(200, 300); Thread.Sleep(300); o.TakeYarn(); hand.Press(1, true); Thread.Sleep(200); for (int i = 0; i < 20; i++) { hand.Move(200 + i * 10, 300); Thread.Sleep(15); } Thread.Sleep(100); var held = o.yarn.At; hand.Press(1, false); Check("the yarn can be carried", Math.Abs(held.x - 390) < 30 * S, held); o.ToggleYarn();
        foreach (var (side, way) in new[] { ("up", -1), ("down", 1) })
        {
            hand.Move(600, 400 - way * 150); Thread.Sleep(900); o.TakeYarn(); hand.Press(1, true); Thread.Sleep(200); for (int i = 0; i < 40; i++) { hand.Move(600, 400 - way * 150 + way * i * 6); Thread.Sleep(15); }
            Check(way < 0 ? "the cat hides the yarn on the way up" : "the yarn is in front on the way down", o.yarn.Behind == way < 0); hand.Shot(Path.Combine(dir, $"yarn-{side}.png")); hand.Press(1, false); Thread.Sleep(100); o.ToggleYarn(); Thread.Sleep(200);
        }
        model.set.hidePointer = false; Thread.Sleep(900); hand.Move(500, 500); Thread.Sleep(900); hand.Shot(Path.Combine(dir, "arrow.png"));
        if (OperatingSystem.IsWindows()) Check("shows the arrow when asked", hand.Pointer() == arrow); model.set.hidePointer = true; Thread.Sleep(500);

        // Turned off and on while the graphics driver hangs: the old cat must be gone before the new one draws.
        var who = new HashSet<int>(); int jam = 1; var hang = new Overlay(model) { watch = (t, s, f) => { if (Interlocked.Exchange(ref jam, 0) == 1) Thread.Sleep(4500); else lock (who) who.Add(Environment.CurrentManagedThreadId); } };
        o.Stop(); hang.Start(); Thread.Sleep(400); hang.Stop(); hang.Start(); Thread.Sleep(2500); lock (who) Check("one cat at a time", who.Count == 1 && hang.failed == null, who.Count); hang.Stop(); o.Start(); Thread.Sleep(500);

        // What it costs, resting and running
        using var me = Process.GetCurrentProcess(); double Cost(double s, Action move) { me.Refresh(); var c = me.TotalProcessorTime; var c0 = Stopwatch.StartNew(); while (c0.Elapsed.TotalSeconds < s) { move(); Thread.Sleep(16); } me.Refresh(); return (me.TotalProcessorTime - c).TotalSeconds / c0.Elapsed.TotalSeconds * 100; }
        double run = Cost(4, () => { double t = w.Elapsed.TotalSeconds; hand.Move((int)(cx + 300 * Math.Cos(t * 3)), (int)(-cy + 160 * Math.Sin(t * 3))); }); Thread.Sleep(2000); double rest = Cost(4, () => { }); me.Refresh(); Check("costs little", rest < 100, $"running {run:0.0}% of one core, resting {rest:0.0}%, memory {me.WorkingSet64 >> 20} MB");
        o.Stop(); Thread.Sleep(200); if (OperatingSystem.IsWindows()) Check("gives the arrow back", hand.Pointer() == arrow); Check("no errors", o.failed == null, o.failed);
        File.WriteAllText(Path.Combine(dir, "screen.txt"), log.ToString()); Console.Write(log); return ok;
    }

    /// Presses everything in the real window with the real pointer, and checks that the live cat answers.
    public static async void Window(App a, string dir)
    {
        Directory.CreateDirectory(dir); var hand = Hands.Make(); var m = a.model; var o = a.overlay; var seen = new HashSet<Act>(); o.Changed += () => { lock (seen) seen.Add(o.Doing); };
        try
        {
            if (Environment.GetEnvironmentVariable("CATCURSOR_DIR") == null) throw new InvalidOperationException("The window test needs CATCURSOR_DIR, so it cannot touch your own styles");
            m.set.sounds = false; m.Select("midnight"); m.Toggle(true); await Task.Delay(1500); var w = (MainWindow)a.window; w.Activate();
            (int x, int y) On(double x, double y) { var p = w.page.PointToScreen(new Point(x, y)); return (p.X, p.Y); }
            void Go(double x, double y) { var p = On(x, y); hand.Move(p.x, p.y); }
            async Task Click(double x, double y, int b = 1) { Go(x, y); await Task.Delay(60); hand.Press(b, true); await Task.Delay(60); hand.Press(b, false); await Task.Delay(60); }
            async Task Drag(double x, double y, double tx, double ty) { Go(x, y); await Task.Delay(60); hand.Press(1, true); for (int i = 1; i <= 12; i++) { Go(x + (tx - x) * i / 12, y + (ty - y) * i / 12); await Task.Delay(16); } hand.Press(1, false); await Task.Delay(100); }
            async Task Shot(string n) { await Task.Delay(500); hand.Shot(Path.Combine(dir, $"ui-{n}.png")); }
            foreach (var (i, x) in new[] { (1, 635.0), (2, 730), (3, 820), (0, 540) }) { await Click(x, 28); await Task.Delay(700); Check($"tab {i} opens", a.tab == i, a.tab); await Shot("tab" + i); }
            await Click(797, 780); await Task.Delay(300); Check("next cat", m.Current.id == "marmalade", m.Current.id); m.Select("midnight");
            foreach (var (n, x, y, act) in new[] { ("left", 224.0, 680.0, Act.leftPaw), ("right", 367, 680, Act.rightPaw), ("middle", 511, 680, Act.bothPaws), ("load", 797, 680, Act.loading), ("scroll", 80, 780, Act.roll), ("volume", 224, 780, Act.meow), ("gently", 367, 780, Act.purr), ("hard", 511, 780, Act.fall), ("rest", 654, 780, Act.sleep) })
            { lock (seen) seen.Clear(); await Click(x, y); await Task.Delay(900); if (n is "load" or "hard" or "volume") await Shot(n); await Task.Delay(n == "load" ? 3800 : 2800); lock (seen) Check($"{n} shows {act.Label()}", seen.Contains(act), string.Join(" ", seen)); Go(300 + x / 10, 300); await Task.Delay(700); }
            await Drag(834, 87, 234, 207); await Click(234, 207); await Task.Delay(40); await Click(234, 207); await Task.Delay(400); Check("a file opens", w.desk.panes.Count == 1, w.desk.docs[0].x); await Click(234, 207, 3); await Shot("menu"); await Click(20, 600); await Task.Delay(300);
            w.desk.Open(w.desk.docs[0], true); w.desk.renaming = w.desk.docs[0]; w.desk.Tell(); await Shot("desk"); w.desk.Done();
            await Drag(650, 480, 500, 200); await Task.Delay(300); Check("the yarn goes out", o.HasYarn); await Shot("yarn"); o.ToggleYarn();
            await Click(635, 28); await Task.Delay(400); await Click(650, 410); await Shot("frames"); await Click(730, 28); await Task.Delay(300); await Click(685, 804); await Click(360, 620); await Click(271, 749); await Task.Delay(700); await Click(413, 694); await Shot("bones"); await Drag(420, 747, 700, 747); await Shot("slider");
            await Click(820, 28); await Task.Delay(400); m.Select("voltpaw"); await Click(150, 460); await Shot("hero"); m.Select("fibi"); await Shot("chibi"); m.Select("frog"); await Shot("emoji"); m.Select("fox"); m.Edit(x => x.fur = "3366FF"); m.Edit(x => x.name = "Blue"); var pet = Style.Surprise(); m.Add(pet); await Shot("own"); Check("own styles appear", m.custom.Count == 2 && m.Current.Key == pet.Key && m.custom[0].name == "Blue", m.Current.name);
            m.Select("fox"); await Task.Delay(300); var box = w.page.GetVisualDescendants().OfType<TextBox>().First(); box.Focus(); for (int i = 0; i < 3; i++) { hand.Type(); await Task.Delay(150); } Check("typing a name keeps going", m.Current.name.ToLower().Count(c => c == 'a') >= 3 && box.IsKeyboardFocusWithin, m.Current.name);
            ((Studio)w.page).Side(1); await Shot("cursor"); foreach (var s in Style.Builtins) { m.Select(s.id); await Task.Delay(30); } await Task.Delay(500);
            using var me = Process.GetCurrentProcess(); for (int t = 0; t < 4; t++) { w.Go(t); Go(5, 860); await Task.Delay(2500); me.Refresh(); var c = me.TotalProcessorTime; await Task.Delay(3000); me.Refresh(); Check($"cost of tab {t}", true, $"{(me.TotalProcessorTime - c).TotalSeconds / 3 * 100:0}% of one core, {me.WorkingSet64 >> 20} MB"); }
            w.Close(); await Task.Delay(300); a.OpenWindow(); await Task.Delay(300); Check("opens again after closing", a.window != null); m.Toggle(false); await Task.Delay(300); m.Toggle(true); await Task.Delay(500); Check("turns off and on", o.failed == null, o.failed);
        }
        catch (Exception e) { Check("the window works", false, e); }
        File.WriteAllText(Path.Combine(dir, "window.txt"), log.ToString()); Console.Write(log); o.Stop(); Environment.Exit(ok ? 0 : 1);
    }
}
