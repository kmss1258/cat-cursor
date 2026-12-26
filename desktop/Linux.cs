using System;
using System.Collections.Generic;
using System.ComponentModel;
using System.Diagnostics;
using System.Globalization;
using System.Linq;
using System.Runtime.InteropServices;
using System.Text.RegularExpressions;
using System.Threading;

static unsafe class X
{
    const string L = "libX11.so.6", F = "libXfixes.so.3", I = "libXi.so.6", S = "libXss.so.1", T = "libXtst.so.6";
    [StructLayout(LayoutKind.Sequential)] public struct VISUAL { public IntPtr visual; public nint id; public int screen, depth, cls; public nuint red, green, blue; public int colormap, bits; }
    [StructLayout(LayoutKind.Sequential)] public struct ATTRS { public nint backPixmap; public nuint back; public nint borderPixmap; public nuint border; public int bitGravity, winGravity, store; public nuint planes, pixel; public int saveUnder; public nint events, dont; public int overrideRedirect; public nint colormap, cursor; }
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public short x, y; public ushort w, h; }
    [StructLayout(LayoutKind.Sequential)] public struct COOKIE { public int type; public nuint serial; public int sent; public IntPtr display; public int extension, evtype; public uint cookie; public IntPtr data; }
    [StructLayout(LayoutKind.Sequential)] public struct RAW { public int type; public nuint serial; public int sent; public IntPtr display; public int extension, evtype; public nuint time; public int device, source, detail, flags; }
    [StructLayout(LayoutKind.Sequential)] public struct MASK { public int device, length; public byte* mask; }
    [StructLayout(LayoutKind.Sequential)] public struct CURSOR { public short x, y; public ushort w, h, hotX, hotY; public nuint serial; public nuint* pixels; public nint atom; public byte* name; }
    [StructLayout(LayoutKind.Sequential)] public struct IDLE { public nint window; public int state, kind; public nuint til, idle, mask; }

    [DllImport(L)] public static extern int XInitThreads();
    [DllImport(L)] public static extern IntPtr XOpenDisplay(IntPtr name);
    [DllImport(L)] public static extern int XCloseDisplay(IntPtr d);
    [DllImport(L)] public static extern nint XDefaultRootWindow(IntPtr d);
    [DllImport(L)] public static extern int XDefaultScreen(IntPtr d);
    [DllImport(L)] public static extern int XDisplayWidth(IntPtr d, int s);
    [DllImport(L)] public static extern int XDisplayHeight(IntPtr d, int s);
    [DllImport(L)] public static extern int XMatchVisualInfo(IntPtr d, int s, int depth, int cls, out VISUAL v);
    [DllImport(L)] public static extern nint XCreateColormap(IntPtr d, nint w, IntPtr visual, int alloc);
    [DllImport(L)] public static extern nint XCreateWindow(IntPtr d, nint parent, int x, int y, uint w, uint h, uint border, int depth, uint cls, IntPtr visual, nuint mask, ref ATTRS a);
    [DllImport(L)] public static extern int XDestroyWindow(IntPtr d, nint w);
    [DllImport(L)] public static extern int XStoreName(IntPtr d, nint w, string n);
    [DllImport(L)] public static extern int XMapWindow(IntPtr d, nint w);
    [DllImport(L)] public static extern int XUnmapWindow(IntPtr d, nint w);
    [DllImport(L)] public static extern int XRaiseWindow(IntPtr d, nint w);
    [DllImport(L)] public static extern int XRestackWindows(IntPtr d, nint[] w, int n);
    [DllImport(L)] public static extern int XMoveWindow(IntPtr d, nint w, int x, int y);
    [DllImport(L)] public static extern int XMoveResizeWindow(IntPtr d, nint w, int x, int y, uint ww, uint h);
    [DllImport(L)] public static extern IntPtr XCreateGC(IntPtr d, nint w, nuint mask, IntPtr v);
    [DllImport(L)] public static extern int XFreeGC(IntPtr d, IntPtr gc);
    [DllImport(L)] public static extern IntPtr XCreateImage(IntPtr d, IntPtr visual, uint depth, int format, int offset, IntPtr data, uint w, uint h, int pad, int row);
    [DllImport(L)] public static extern int XPutImage(IntPtr d, nint w, IntPtr gc, IntPtr image, int sx, int sy, int x, int y, uint ww, uint h);
    [DllImport(L)] public static extern int XFree(IntPtr p);
    [DllImport(L)] public static extern int XFlush(IntPtr d);
    [DllImport(L)] public static extern int XSync(IntPtr d, int discard);
    [DllImport(L)] public static extern int XPending(IntPtr d);
    [DllImport(L)] public static extern int XNextEvent(IntPtr d, void* e);
    [DllImport(L)] public static extern int XGetEventData(IntPtr d, void* e);
    [DllImport(L)] public static extern void XFreeEventData(IntPtr d, void* e);
    [DllImport(L)] public static extern int XQueryPointer(IntPtr d, nint w, out nint root, out nint child, out int x, out int y, out int wx, out int wy, out uint mask);
    [DllImport(L)] public static extern int XQueryExtension(IntPtr d, string n, out int op, out int ev, out int err);
    [DllImport(L)] public static extern nint XInternAtom(IntPtr d, string n, int only);
    [DllImport(L)] public static extern nint XGetSelectionOwner(IntPtr d, nint atom);
    [DllImport(L)] public static extern int XGetWindowProperty(IntPtr d, nint w, nint prop, nint offset, nint length, int delete, nint type, out nint real, out int format, out nuint n, out nuint after, out nint* data);
    [DllImport(L)] public static extern IntPtr XResourceManagerString(IntPtr d);
    [DllImport(L)] public static extern int XSelectInput(IntPtr d, nint w, nint mask);
    [DllImport(L)] public static extern int XGrabKey(IntPtr d, int code, uint mods, nint w, int owner, int pointer, int keyboard);
    [DllImport(L)] public static extern byte XKeysymToKeycode(IntPtr d, nint sym);
    [DllImport(L)] public static extern IntPtr XSetErrorHandler(delegate* unmanaged<IntPtr, IntPtr, int> h);
    [DllImport(F)] public static extern int XFixesQueryVersion(IntPtr d, ref int major, ref int minor);
    [DllImport(F)] public static extern void XFixesHideCursor(IntPtr d, nint w);
    [DllImport(F)] public static extern void XFixesShowCursor(IntPtr d, nint w);
    [DllImport(F)] public static extern CURSOR* XFixesGetCursorImage(IntPtr d);
    [DllImport(F)] public static extern void XFixesSelectCursorInput(IntPtr d, nint w, nuint mask);
    [DllImport(F)] public static extern nint XFixesCreateRegion(IntPtr d, RECT* r, int n);
    [DllImport(F)] public static extern void XFixesDestroyRegion(IntPtr d, nint r);
    [DllImport(F)] public static extern void XFixesSetWindowShapeRegion(IntPtr d, nint w, int kind, int x, int y, nint r);
    [DllImport(I)] public static extern int XIQueryVersion(IntPtr d, ref int major, ref int minor);
    [DllImport(I)] public static extern int XISelectEvents(IntPtr d, nint w, MASK* m, int n);
    [DllImport(S)] public static extern int XScreenSaverQueryInfo(IntPtr d, nint w, IDLE* i);
    [DllImport(T)] public static extern int XTestFakeMotionEvent(IntPtr d, int screen, int x, int y, nuint delay);
    [DllImport(T)] public static extern int XTestFakeButtonEvent(IntPtr d, uint b, int press, nuint delay);
    [DllImport(T)] public static extern int XTestFakeKeyEvent(IntPtr d, uint code, int press, nuint delay);

    [UnmanagedCallersOnly] static int Ignore(IntPtr d, IntPtr e) => 0;
    /// Xlib ends the program at the first error by default, for instance when a window closes just before it is asked about.
    public static void Setup()
    {
        setenv("__GL_YIELD", "USLEEP", 0);      // otherwise NVIDIA's driver keeps a whole core busy while the window waits for the next picture
        XInitThreads(); XSetErrorHandler(&Ignore);
    }
    [DllImport("libc")] static extern int setenv(string name, string value, int replace);       // .NET's own only changes its copy, which the driver never sees
}

/// Linux with an X11 session.
sealed unsafe class LinuxDesktop : Desktop
{
    readonly IntPtr d; readonly nint root, area, menuType, popupType, windowType; readonly int screen, xi, fixes; readonly X.VISUAL deep; readonly nint colormap; readonly Dictionary<nint, LinuxLayer> layers = new(); readonly LinuxVolume volume = new();
    readonly bool composited; bool hidden, isArrow = true, idleWorks = true; double scale = 1; ulong idle; int events; Arrow want; LinuxLayer dot; readonly HashSet<long> arrows = new(); readonly HashSet<nint> menus = new();
    static readonly string[] ArrowNames = { "left_ptr", "default", "arrow", "top_left_arrow" }, BusyNames = { "watch", "wait", "left_ptr_watch", "progress", "half-busy" };

    public LinuxDesktop()
    {
        d = X.XOpenDisplay(IntPtr.Zero); if (d == IntPtr.Zero) throw new InvalidOperationException("There is no X11 display to draw on");
        root = X.XDefaultRootWindow(d); screen = X.XDefaultScreen(d);
        if (X.XMatchVisualInfo(d, screen, 32, 4, out deep) == 0) throw new InvalidOperationException("This screen cannot show see-through windows");
        colormap = X.XCreateColormap(d, root, deep.visual, 0); area = X.XInternAtom(d, "_NET_WORKAREA", 0); windowType = X.XInternAtom(d, "_NET_WM_WINDOW_TYPE", 0); menuType = X.XInternAtom(d, "_NET_WM_WINDOW_TYPE_DROPDOWN_MENU", 0); popupType = X.XInternAtom(d, "_NET_WM_WINDOW_TYPE_POPUP_MENU", 0);
        composited = X.XGetSelectionOwner(d, X.XInternAtom(d, "_NET_WM_CM_S" + screen, 0)) != 0;
        int major = 5, minor = 0; X.XFixesQueryVersion(d, ref major, ref minor); X.XQueryExtension(d, "XFIXES", out _, out fixes, out _); X.XFixesSelectCursorInput(d, root, 1);
        major = 2; minor = 2; if (X.XQueryExtension(d, "XInputExtension", out xi, out _, out _) == 0 || X.XIQueryVersion(d, ref major, ref minor) != 0) throw new InvalidOperationException("The X server is too old: it has no XInput 2");
        // Raw button presses and movement of the mouse, wherever it is. Keys are not asked for.
        X.XSelectInput(d, root, 1 << 19); byte* mask = stackalloc byte[4]; mask[1] = 1 << 7; mask[2] = 1 << 1; var m = new X.MASK { device = 1, length = 4, mask = mask }; X.XISelectEvents(d, root, &m, 1);
        Match(IntPtr.Zero != X.XResourceManagerString(d) ? Marshal.PtrToStringUTF8(X.XResourceManagerString(d)) : ""); Look();
    }
    void Match(string res) { var m = Regex.Match(res, @"Xft\.dpi:\s*([\d.]+)"); if (m.Success && double.TryParse(m.Groups[1].Value, NumberStyles.Float, CultureInfo.InvariantCulture, out var v) && v >= 48) scale = v / 96; }

    sealed class LinuxLayer : Layer
    {
        readonly LinuxDesktop o; public readonly nint w; IntPtr gc; int ww, wh, px = int.MinValue, py; double shown; byte[] faded = Array.Empty<byte>();
        public LinuxLayer(LinuxDesktop o, bool clickable)
        {
            this.o = o; var a = new X.ATTRS { colormap = o.colormap, overrideRedirect = 1, events = 0x8000 | (clickable ? 4 : 0) };
            w = X.XCreateWindow(o.d, o.root, 0, 0, 1, 1, 0, 32, 1, o.deep.visual, 1 << 1 | 1 << 3 | 1 << 9 | 1 << 11 | 1 << 13, ref a); gc = X.XCreateGC(o.d, w, 0, IntPtr.Zero); X.XStoreName(o.d, w, "Cat Cursor layer");
            if (!clickable) { nint none = X.XFixesCreateRegion(o.d, null, 0); X.XFixesSetWindowShapeRegion(o.d, w, 2, 0, 0, none); X.XFixesDestroyRegion(o.d, none); }       // clicks fall through
            o.layers[w] = this;
        }
        public override void Present(int x, int y, double alpha)
        {
            if (s.w != ww || s.h != wh) { X.XMoveResizeWindow(o.d, w, x, y, (uint)(ww = s.w), (uint)(wh = s.h)); px = x; py = y; }
            else if (x != px || y != py) X.XMoveWindow(o.d, w, px = x, py = y);
            var bits = s.bits; int n = s.w * s.h * 4, k = (int)Math.Round(Math.Clamp(shown = alpha, 0, 1) * 256);
            if (!o.composited) Cut();
            if (k < 256)
            {
                if (faded.Length < n) faded = new byte[n];
                byte* f = (byte*)bits; for (int i = 0; i < n; i++) faded[i] = (byte)(f[i] * k >> 8);
            }
            fixed (byte* p = faded)
            {
                var image = X.XCreateImage(o.d, o.deep.visual, 32, 2, 0, k < 256 ? (IntPtr)p : bits, (uint)s.w, (uint)s.h, 32, s.w * 4);
                X.XPutImage(o.d, w, gc, image, 0, 0, 0, 0, (uint)s.w, (uint)s.h); X.XFree(image); X.XFlush(o.d);
            }
        }
        /// It has just appeared, or something no longer covers it: the X server does not remember what was there.
        public void Again() { if (s != null && px != int.MinValue) Present(px, py, shown); }
        /// Desktops that cannot blend windows get a hard edge instead of a black box.
        void Cut()
        {
            var l = new List<X.RECT>(); var p = (uint*)s.bits;
            for (int y = 0; y < s.h; y++) for (int x = 0; x < s.w; x++) { if (p[y * s.w + x] >> 24 < 128) continue; int from = x; while (x < s.w && p[y * s.w + x] >> 24 >= 128) x++; l.Add(new X.RECT { x = (short)from, y = (short)y, w = (ushort)(x - from), h = 1 }); }
            fixed (X.RECT* r = l.ToArray()) { nint g = X.XFixesCreateRegion(o.d, r, l.Count); X.XFixesSetWindowShapeRegion(o.d, w, 0, 0, 0, g); X.XFixesDestroyRegion(o.d, g); }
        }
        public override void Show(bool on) { if (on) X.XMapWindow(o.d, w); else X.XUnmapWindow(o.d, w); }
        public override void Raise() { X.XRaiseWindow(o.d, w); if (o.dot != null && o.dot != this) X.XRaiseWindow(o.d, o.dot.w); }       // the dot stays above the cat, as a pointer would
        public override void Under(Layer top) => X.XRestackWindows(o.d, new[] { ((LinuxLayer)top).w, w }, 2);
        public override void Dispose() { o.layers.Remove(w); X.XFreeGC(o.d, gc); X.XDestroyWindow(o.d, w); X.XFlush(o.d); base.Dispose(); }
    }

    public override void Listen(bool slow)
    {
        nint* e = stackalloc nint[24];
        while (X.XPending(d) > 0)
        {
            X.XNextEvent(d, e); int type = *(int*)e; var c = (X.COOKIE*)e;
            if (type == 35 && c->extension == xi && X.XGetEventData(d, e) != 0)
            {
                events++; int b = ((X.RAW*)c->data)->detail;
                if (c->evtype == 15) switch (b) { case 1: leftClicks++; break; case 2: otherClicks++; break; case 3: rightClicks++; break; case 4: case 6: scroll += 6; break; case 5: case 7: scroll -= 6; break; }
                X.XFreeEventData(d, e);
            }
            else if (type == fixes + 1) Look();
            else if (type == 12 && layers.TryGetValue(e[4], out var seen)) seen.Again();
            else if (type == 19 && (int)e[6] != 0 && !layers.ContainsKey(e[5])) { var t = Property(e[5], windowType, 4, 1); if (t.Length > 0 && (t[0] == menuType || t[0] == popupType)) menus.Add(e[5]); }       // a menu opened
            else if (type is 17 or 18) menus.Remove(e[5]);
            else if (type == 4 && layers.TryGetValue(e[4], out var l)) { uint b = ((uint*)e)[21]; if (b == 1) l.grab?.Invoke(); else if (b == 3) l.putAway?.Invoke(); }
        }
        X.XQueryPointer(d, root, out _, out _, out x, out y, out _, out _, out uint mask); left = (mask & 1 << 8) != 0; other = (mask & 1 << 9) != 0; right = (mask & 1 << 10) != 0;
        if (dot != null) Dot();
        if (idleWorks) try
            {   // Something was typed if there was input and the mouse did nothing.
                X.IDLE i; if (X.XScreenSaverQueryInfo(d, root, &i) != 0) { ulong now = i.idle; typed = now + 5 < idle && events == 0 || typed; idle = now; }
            }
            catch (DllNotFoundException) { idleWorks = false; }
        events = 0; menu = menus.Count > 0;
    }
    nint[] Property(nint w, nint name, nint type, int n)
    {
        if (X.XGetWindowProperty(d, w, name, 0, n, 0, type, out _, out int format, out nuint got, out _, out var p) != 0 || p == null) return Array.Empty<nint>();
        var r = format == 32 ? new Span<nint>(p, (int)got).ToArray() : Array.Empty<nint>(); X.XFree((IntPtr)p); return r;
    }

    /// Which pointer is showing? Names come from the pointer theme; programs that bring their own picture of the arrow are recognised by that picture.
    void Look()
    {
        var c = X.XFixesGetCursorImage(d); if (c == null) return;
        string n = Marshal.PtrToStringUTF8((IntPtr)c->name) ?? ""; long h = c->w * 31L + c->h; for (int i = 0; i < c->w * c->h; i++) h = h * 31 + (uint)c->pixels[i]; X.XFree((IntPtr)c);
        busy = Array.IndexOf(BusyNames, n) >= 0; bool arrow = Array.IndexOf(ArrowNames, n) >= 0; if (arrow) arrows.Add(h);
        isArrow = arrow || n == "" && arrows.Contains(h) || busy && n != "watch" && n != "wait"; Apply();
    }
    public override void Point(Arrow a) { want = a; Apply(); dot?.Raise(); }
    void Apply()
    {
        bool hide = want != Arrow.own && isArrow; if (hide != hidden) { hidden = hide; if (hide) X.XFixesHideCursor(d, root); else X.XFixesShowCursor(d, root); }      // the X server shows it again by itself if this program dies
        bool show = hide && want == Arrow.dot; if (show && dot == null) { dot = new LinuxLayer(this, false); Dot(); dot.Show(true); dot.Raise(); } else if (!show && dot != null) { dot.Dispose(); dot = null; }
        X.XFlush(d);
    }
    int dotX = int.MinValue, dotY; LinuxLayer drawn;
    void Dot()
    {
        if (drawn == dot && dotX == x && dotY == y) return;
        int n = (int)Math.Ceiling(6 * scale) * 2; var c = dot.Canvas(n, n); if (drawn != dot) { c.Clear(); Dot(c, (float)scale); drawn = dot; }
        dotX = x; dotY = y; dot.Present(x - n / 2, y - n / 2, 1);
    }

    public override double Scale => scale;
    // ponytail: with several screens the yarn uses the area of all of them together; ask XRandR for each one if it gets lost in a corner
    public override (int l, int t, int r, int b) Room(int x, int y) { var a = Property(root, area, 6, 4); return a.Length == 4 && a[2] > 0 ? ((int)a[0], (int)a[1], (int)(a[0] + a[2]), (int)(a[1] + a[3])) : (0, 0, X.XDisplayWidth(d, screen), X.XDisplayHeight(d, screen)); }
    public override float? Volume => volume.Now;
    public override Layer Layer(bool clickable) => new LinuxLayer(this, clickable);
    readonly Stopwatch clock = Stopwatch.StartNew(); double due;
    public override void NextFrame() { double now = clock.Elapsed.TotalMilliseconds; due = Math.Max(due + 1000 / 60.0, now); Thread.Sleep(Math.Max(1, (int)(due - now))); }
    public override void Dispose() { volume.Dispose(); X.XCloseDisplay(d); }

    /// The shortcut that turns the cat on and off from anywhere: Ctrl + Alt + Shift + C.
    public static void Hotkey(Action pressed) => new Thread(() =>
    {
        var d = X.XOpenDisplay(IntPtr.Zero); if (d == IntPtr.Zero) return; nint root = X.XDefaultRootWindow(d); int code = X.XKeysymToKeycode(d, 'c');
        foreach (uint locks in new uint[] { 0, 2, 16, 18 }) X.XGrabKey(d, code, 1 | 4 | 8 | locks, root, 0, 1, 1);     // with and without Caps Lock and Num Lock
        nint* e = stackalloc nint[24]; while (true) { X.XNextEvent(d, e); if (*(int*)e == 2) pressed(); }
    }) { IsBackground = true, Name = "shortcut" }.Start();
}

/// The speakers' volume, from the sound server's own tool. It says when something changes, so nothing is asked in vain.
sealed class LinuxVolume : IDisposable
{
    volatile object now; Process watch; bool over;
    public float? Now => now as float?;
    public LinuxVolume()
    {
        new Thread(() =>
        {
            try
            {
                Read(); lock (this) { if (over) return; watch = Start("subscribe"); } string l; while ((l = watch.StandardOutput.ReadLine()) != null) if (l.Contains(" on sink #") || l.Contains(" on server")) Read();
            }
            catch (Exception e) when (e is Win32Exception || e is InvalidOperationException || e is System.IO.IOException) { }       // no pactl: the cat just does not hear the volume
        }) { IsBackground = true, Name = "volume" }.Start();
    }
    static Process Start(string args) { var i = new ProcessStartInfo("pactl", args) { RedirectStandardOutput = true, RedirectStandardError = true, UseShellExecute = false }; i.Environment["LC_ALL"] = "C"; return Process.Start(i); }
    static string Ask(string args) { using var p = Start(args); string s = p.StandardOutput.ReadToEnd(); p.WaitForExit(2000); return s; }
    void Read() { if (Parse(Ask("info"), Ask("list sinks")) is float v) now = v; }
    public static float? Parse(string info, string sinks)
    {
        string name = Regex.Match(info, @"Default Sink: (\S+)").Groups[1].Value, sink = Regex.Split(sinks, @"(?m)^Sink #").FirstOrDefault(s => Regex.IsMatch(s, @"(?m)^\s*Name: " + Regex.Escape(name) + @"\s*$"));
        if (name == "" || sink == null) return null; var v = Regex.Match(sink, @"(?m)^\s*Volume:.*?(\d+)%"); return Regex.IsMatch(sink, @"(?m)^\s*Mute: yes") ? 0 : v.Success ? Math.Min(1, int.Parse(v.Groups[1].Value) / 100f) : null;
    }
    public void Dispose() { lock (this) { over = true; try { watch?.Kill(); } catch (InvalidOperationException) { } } }
}
