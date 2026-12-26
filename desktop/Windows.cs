using System;
using System.Runtime.InteropServices;

static unsafe class Native
{
    [StructLayout(LayoutKind.Sequential)] public struct BITMAPINFO { public int size, w, h; public short planes, bpp; public int compression, image, xppm, yppm, used, important, color; }
    [StructLayout(LayoutKind.Sequential)] public struct POINT { public int x, y; }
    [StructLayout(LayoutKind.Sequential)] public struct SIZE { public int w, h; }
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int l, t, r, b; }
    [StructLayout(LayoutKind.Sequential, Pack = 1)] public struct BLEND { public byte op, flags, alpha, format; }
    [StructLayout(LayoutKind.Sequential)] public struct MSG { public IntPtr hwnd; public uint message; public IntPtr w, l; public uint time; public POINT p; public uint extra; }
    [StructLayout(LayoutKind.Sequential)] public struct CURSORINFO { public int size, flags; public IntPtr cursor; public POINT p; }
    [StructLayout(LayoutKind.Sequential)] public struct RAWDEVICE { public ushort page, usage; public int flags; public IntPtr target; }
    [StructLayout(LayoutKind.Sequential)] public struct LASTINPUT { public int size; public uint time; }
    [StructLayout(LayoutKind.Sequential)] public struct GUITHREAD { public int size, flags; public IntPtr active, focus, capture, menuOwner, moveSize, caret; public RECT rc; }
    [StructLayout(LayoutKind.Sequential)] public struct ICONINFO { public int icon, x, y; public IntPtr mask, color; }
    [StructLayout(LayoutKind.Sequential)] public struct MOUSEINPUT { public IntPtr type; public int dx, dy, data, flags, time; public IntPtr extra; }
    [StructLayout(LayoutKind.Sequential)] public struct MONITORINFO { public int size; public RECT all, work; public int flags; }
    [StructLayout(LayoutKind.Sequential)] public struct WNDCLASS { public int size, style; public delegate* unmanaged[Stdcall]<IntPtr, uint, IntPtr, IntPtr, IntPtr> proc; public int extra, wndExtra; public IntPtr inst, icon, cursor, back; public char* menu, name; public IntPtr small; }

    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr GetModuleHandle(string n);
    [DllImport("user32.dll", SetLastError = true)] public static extern ushort RegisterClassExW(WNDCLASS* c);
    [DllImport("user32.dll", SetLastError = true, CharSet = CharSet.Unicode)] public static extern IntPtr CreateWindowExW(int ex, string cls, string name, int style, int x, int y, int w, int h, IntPtr parent, IntPtr menu, IntPtr inst, IntPtr p);
    [DllImport("user32.dll")] public static extern bool DestroyWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern IntPtr DefWindowProcW(IntPtr h, uint m, IntPtr w, IntPtr l);
    [DllImport("gdi32.dll")] public static extern IntPtr CreateCompatibleDC(IntPtr dc);
    [DllImport("gdi32.dll")] public static extern IntPtr CreateDIBSection(IntPtr dc, ref BITMAPINFO bi, uint usage, out IntPtr bits, IntPtr section, uint offset);
    [DllImport("gdi32.dll")] public static extern IntPtr SelectObject(IntPtr dc, IntPtr o);
    [DllImport("gdi32.dll")] public static extern bool DeleteObject(IntPtr o);
    [DllImport("gdi32.dll")] public static extern bool DeleteDC(IntPtr dc);
    [DllImport("gdi32.dll")] public static extern bool GdiFlush();
    [DllImport("gdi32.dll")] public static extern bool BitBlt(IntPtr to, int x, int y, int w, int h, IntPtr from, int fx, int fy, int op);
    [DllImport("gdi32.dll")] public static extern IntPtr CreateBitmap(int w, int h, uint planes, uint bpp, byte[] bits);
    [DllImport("user32.dll")] public static extern IntPtr GetDC(IntPtr h);
    [DllImport("user32.dll")] public static extern int ReleaseDC(IntPtr h, IntPtr dc);

    [DllImport("user32.dll", SetLastError = true)] public static extern bool UpdateLayeredWindow(IntPtr h, IntPtr screen, ref POINT at, ref SIZE size, IntPtr src, ref POINT from, int key, ref BLEND b, int flags);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int how);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr after, int x, int y, int w, int ht, int flags);
    [DllImport("user32.dll")] public static extern bool PeekMessageW(out MSG m, IntPtr h, uint a, uint b, uint remove);
    [DllImport("user32.dll")] public static extern int GetMessageW(out MSG m, IntPtr h, uint a, uint b);
    [DllImport("user32.dll")] public static extern IntPtr DispatchMessageW(ref MSG m);
    [DllImport("user32.dll")] public static extern bool GetCursorPos(out POINT p);
    [DllImport("user32.dll")] public static extern bool GetCursorInfo(ref CURSORINFO c);
    [DllImport("user32.dll")] public static extern IntPtr LoadCursorW(IntPtr inst, IntPtr name);
    [DllImport("user32.dll", SetLastError = true)] public static extern bool SetSystemCursor(IntPtr cursor, uint id);
    [DllImport("user32.dll")] public static extern IntPtr CreateIconIndirect(ref ICONINFO i);
    [DllImport("user32.dll")] public static extern bool DestroyIcon(IntPtr i);
    [DllImport("user32.dll")] public static extern bool DrawIconEx(IntPtr dc, int x, int y, IntPtr icon, int w, int h, int step, IntPtr brush, int flags);
    [DllImport("user32.dll", SetLastError = true)] public static extern bool SystemParametersInfoW(uint a, uint b, IntPtr c, uint d);
    [DllImport("user32.dll")] public static extern short GetAsyncKeyState(int k);
    [DllImport("user32.dll")] public static extern int GetSystemMetrics(int i);
    [DllImport("user32.dll", SetLastError = true)] public static extern bool RegisterRawInputDevices(RAWDEVICE[] d, int n, int size);
    [DllImport("user32.dll")] public static extern int GetRawInputData(IntPtr h, int cmd, byte[] data, ref int size, int header);
    [DllImport("user32.dll")] public static extern bool GetLastInputInfo(ref LASTINPUT l);
    [DllImport("user32.dll")] public static extern bool GetGUIThreadInfo(uint thread, ref GUITHREAD g);
    [DllImport("user32.dll")] public static extern IntPtr MonitorFromPoint(POINT p, int flags);
    [DllImport("user32.dll")] public static extern bool GetMonitorInfoW(IntPtr m, ref MONITORINFO i);
    [DllImport("user32.dll", SetLastError = true)] public static extern bool RegisterHotKey(IntPtr h, int id, int mods, int key);
    [DllImport("user32.dll", SetLastError = true)] public static extern int SendInput(int n, MOUSEINPUT[] i, int size);
    [DllImport("shcore.dll")] public static extern int GetDpiForMonitor(IntPtr m, int type, out uint x, out uint y);
    [DllImport("dwmapi.dll")] public static extern int DwmFlush();
    [DllImport("shell32.dll")] public static extern int SHQueryUserNotificationState(out int state);
    [DllImport("winmm.dll")] public static extern uint timeBeginPeriod(uint ms);
    [DllImport("winmm.dll")] public static extern uint timeEndPeriod(uint ms);
}

/// A picture that Windows can draw with. Our own pictures are copied into it.
sealed unsafe class Dib : IDisposable
{
    public readonly int w, h; public readonly IntPtr dc, bits; readonly IntPtr dib, old;
    public Dib(int w, int h)
    {
        this.w = w; this.h = h; dc = Native.CreateCompatibleDC(IntPtr.Zero); var bi = new Native.BITMAPINFO { size = 40, w = w, h = -h, planes = 1, bpp = 32 };
        dib = Native.CreateDIBSection(dc, ref bi, 0, out bits, IntPtr.Zero, 0); if (dib == IntPtr.Zero) throw new InvalidOperationException("Windows could not make a picture of " + w + " x " + h);
        old = Native.SelectObject(dc, dib);
    }
    public void Take(Surface s) => Buffer.MemoryCopy((void*)s.bits, (void*)bits, w * h * 4, w * h * 4);
    public void Dispose() { Native.SelectObject(dc, old); Native.DeleteObject(dib); Native.DeleteDC(dc); }
}

sealed unsafe class WindowsDesktop : Desktop
{
    delegate IntPtr Proc(IntPtr h, uint m, IntPtr w, IntPtr l);
    static readonly System.Collections.Concurrent.ConcurrentDictionary<IntPtr, Proc> windows = new(); static bool ready;
    [UnmanagedCallersOnly(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvStdcall) })]
    static IntPtr All(IntPtr h, uint m, IntPtr w, IntPtr l) => windows.TryGetValue(h, out var p) && p(h, m, w, l) is var r && r != (IntPtr)(-1) ? r : Native.DefWindowProcW(h, m, w, l);
    static IntPtr Make(int ex, int style, IntPtr parent, Proc p)
    {
        var inst = Native.GetModuleHandle(null);
        if (!ready) fixed (char* n = "CatCursorLayer") { ready = true; var c = new Native.WNDCLASS { size = sizeof(Native.WNDCLASS), proc = &All, inst = inst, cursor = Native.LoadCursorW(IntPtr.Zero, (IntPtr)32512), name = n }; Native.RegisterClassExW(&c); }
        var h = Native.CreateWindowExW(ex, "CatCursorLayer", "Cat Cursor layer", style, 0, 0, 1, 1, parent, IntPtr.Zero, inst, IntPtr.Zero); if (h == IntPtr.Zero) throw new InvalidOperationException("Windows could not make a window (" + Marshal.GetLastWin32Error() + ")");
        windows[h] = p; return h;
    }

    sealed class WindowsLayer : Layer
    {
        readonly IntPtr h; Dib dib;
        public WindowsLayer(bool clickable) => h = Make(0x80000 | 0x8 | 0x80 | 0x08000000 | (clickable ? 0 : 0x20), unchecked((int)0x80000000), IntPtr.Zero, (_, m, _, _) =>
        {
            if (m == 0x201) { grab?.Invoke(); return 0; }
            if (m == 0x204) { putAway?.Invoke(); return 0; }
            return -1;
        });
        public override void Present(int x, int y, double alpha)
        {
            if (dib == null || dib.w != s.w || dib.h != s.h) { dib?.Dispose(); dib = new Dib(s.w, s.h); }
            dib.Take(s); var at = new Native.POINT { x = x, y = y }; var zero = new Native.POINT(); var size = new Native.SIZE { w = s.w, h = s.h }; var b = new Native.BLEND { alpha = (byte)Math.Round(255 * Math.Clamp(alpha, 0, 1)), format = 1 };
            Native.UpdateLayeredWindow(h, IntPtr.Zero, ref at, ref size, dib.dc, ref zero, 0, ref b, 2);
        }
        public override void Show(bool on) => Native.ShowWindow(h, on ? 8 : 0);
        public override void Raise() => Native.SetWindowPos(h, -1, 0, 0, 0, 0, 0x413);
        public override void Under(Layer top) => Native.SetWindowPos(h, ((WindowsLayer)top).h, 0, 0, 0, 0, 0x413);
        public override void Dispose() { Native.DestroyWindow(h); windows.TryRemove(h, out _); dib?.Dispose(); base.Dispose(); }
    }

    readonly IntPtr ears; readonly byte[] buf = new byte[128]; int events; uint lastInput; bool swapped;
    public WindowsDesktop()
    {
        Native.timeBeginPeriod(1); ears = Make(0, 0, -3, Hear);        // hears clicks and scrolling anywhere on the screen. It never registers for the keyboard.
        Native.RegisterRawInputDevices(new[] { new Native.RAWDEVICE { page = 1, usage = 2, flags = 0x100, target = ears } }, 1, 8 + IntPtr.Size);
    }
    IntPtr Hear(IntPtr h, uint m, IntPtr w, IntPtr l)
    {
        int n = buf.Length, head = 8 + 2 * IntPtr.Size;
        if (m == 0xFF && Native.GetRawInputData(l, 0x10000003, buf, ref n, head) > 0 && BitConverter.ToInt32(buf, 0) == 0)
        {
            events++; int f = BitConverter.ToUInt16(buf, head + 4); short d = BitConverter.ToInt16(buf, head + 6);
            if ((f & (swapped ? 4 : 1)) != 0) leftClicks++; if ((f & (swapped ? 1 : 4)) != 0) rightClicks++; if ((f & 0x10) != 0) otherClicks++;
            if ((f & 0xC00) != 0) scroll += d / 120.0 * 6;
        }
        return -1;
    }
    static bool Down(int key) => (Native.GetAsyncKeyState(key) & 0x8000) != 0;
    static readonly IntPtr Starting = Native.LoadCursorW(IntPtr.Zero, 32650), Wait = Native.LoadCursorW(IntPtr.Zero, 32514);

    public override void Listen(bool slow)
    {
        while (Native.PeekMessageW(out var msg, IntPtr.Zero, 0, 0, 1)) Native.DispatchMessageW(ref msg);
        Native.GetCursorPos(out var p); x = p.x; y = p.y; left = Down(swapped ? 2 : 1); right = Down(swapped ? 1 : 2); other = Down(4);
        // Something was typed if Windows saw input and the mouse did nothing.
        var li = new Native.LASTINPUT { size = 8 }; Native.GetLastInputInfo(ref li); if (li.time != lastInput) { lastInput = li.time; typed = events == 0; } events = 0;
        if (!slow) return;
        swapped = Native.GetSystemMetrics(23) != 0;
        var ci = new Native.CURSORINFO { size = sizeof(Native.CURSORINFO) }; busy = Native.GetCursorInfo(ref ci) && (ci.cursor == Starting || ci.cursor == Wait);
        var gt = new Native.GUITHREAD { size = sizeof(Native.GUITHREAD) }; menu = Native.GetGUIThreadInfo(0, ref gt) && (gt.flags & 0x14) != 0;
        away = Native.SHQueryUserNotificationState(out int q) == 0 && q == 3;
    }
    IntPtr Monitor(int x, int y) => Native.MonitorFromPoint(new Native.POINT { x = x, y = y }, 2);
    public override double Scale => Native.GetDpiForMonitor(Monitor(x, y), 0, out var d, out _) == 0 && d > 0 ? d / 96.0 : 1;
    public override (int l, int t, int r, int b) Room(int x, int y) { var i = new Native.MONITORINFO { size = 40 }; Native.GetMonitorInfoW(Monitor(x, y), ref i); return (i.work.l, i.work.t, i.work.r, i.work.b); }
    public override float? Volume => WindowsVolume.Read();
    public override Layer Layer(bool clickable) => new WindowsLayer(clickable);
    public override void Point(Arrow a) { if (a == Arrow.own) WindowsPointer.Restore(); else WindowsPointer.Replace(a == Arrow.dot, Scale); }
    public override void NextFrame() { if (Native.DwmFlush() != 0) System.Threading.Thread.Sleep(15); }
    public override void Dispose() { Native.timeEndPeriod(1); Native.DestroyWindow(ears); windows.TryRemove(ears, out _); }

    /// The shortcut that turns the cat on and off from anywhere: Ctrl + Alt + Shift + C.
    public static void Hotkey(Action pressed) => new System.Threading.Thread(() =>
    {
        if (!Native.RegisterHotKey(IntPtr.Zero, 1, 0x4000 | 1 | 2 | 4, 'C')) return;      // another program has it
        while (Native.GetMessageW(out var m, IntPtr.Zero, 0, 0) > 0) if (m.message == 0x312) pressed();
    }) { IsBackground = true, Name = "shortcut" }.Start();

    /// For the tests: a picture of the whole main screen, or real input.
    public static void Shot(string path)
    {
        int w = Native.GetSystemMetrics(0), h = Native.GetSystemMetrics(1); using var d = new Dib(w, h); using var s = new Surface(w, h); var dc = Native.GetDC(IntPtr.Zero); Native.BitBlt(d.dc, 0, 0, w, h, dc, 0, 0, 0x40CC0020); Native.GdiFlush(); Native.ReleaseDC(IntPtr.Zero, dc);
        uint* f = (uint*)d.bits, t = (uint*)s.bits; for (int i = 0; i < w * h; i++) t[i] = f[i] | 0xFF000000; using var o = s.Image(); Still.Save(o, path);
    }
    public static void Send(int x, int y, int data, int flags) => Native.SendInput(1, new[] { new Native.MOUSEINPUT { dx = x, dy = y, data = data, flags = flags } }, sizeof(Native.MOUSEINPUT));
}

/// Swaps Windows' arrow, system-wide, until it is given back.
static unsafe class WindowsPointer
{
    static readonly uint[] Ids = { 32512, 32650 };      // the arrow, and the arrow with a spinner
    static readonly object gate = new object(); static bool changed;
    public static void Replace(bool dot, double scale)
    {
        lock (gate)
        {
            foreach (var id in Ids) { var c = Make(dot, (float)scale); if (c != IntPtr.Zero && !Native.SetSystemCursor(c, id)) Native.DestroyIcon(c); }    // Windows takes over the cursor it is given
            changed = true;
        }
    }
    public static void Restore(bool force = false) { lock (gate) { if (!changed && !force) return; changed = !Native.SystemParametersInfoW(0x57, 0, IntPtr.Zero, 0); } }   // reload the user's own set

    static IntPtr Make(bool dot, float scale)
    {
        int n = Math.Max(32, Native.GetSystemMetrics(13)); using var s = new Surface(n, n); if (dot) Desktop.Dot(s, scale);
        var pixels = new byte[n * n * 4]; Marshal.Copy(s.bits, pixels, 0, pixels.Length);
        var mask = new byte[(n + 15) / 16 * 2 * n]; Array.Fill(mask, (byte)255);
        var info = new Native.ICONINFO { x = n / 2, y = n / 2, mask = Native.CreateBitmap(n, n, 1, 1, mask), color = Native.CreateBitmap(n, n, 1, 32, pixels) };
        var c = Native.CreateIconIndirect(ref info); Native.DeleteObject(info.mask); Native.DeleteObject(info.color); return c;
    }
    /// What the arrow looks like right now, as a number. For the tests.
    public static long Fingerprint()
    {
        using var s = new Dib(64, 64); Native.DrawIconEx(s.dc, 0, 0, Native.LoadCursorW(IntPtr.Zero, 32512), 64, 64, 0, IntPtr.Zero, 3); Native.GdiFlush();
        long h = 17; var p = (uint*)s.bits; for (int i = 0; i < 64 * 64; i++) h = h * 31 + p[i]; return h;
    }
}

static class WindowsVolume
{
    [ComImport, Guid("BCDE0395-E52F-467C-8E3D-C4579291692E")] class Enumerator { }
    [ComImport, Guid("A95664D2-9614-4F35-A746-DE8DB63617E6"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IEnumerator { [PreserveSig] int EnumAudioEndpoints(int flow, int mask, out IntPtr list); [PreserveSig] int GetDefaultAudioEndpoint(int flow, int role, out IDevice d); }
    [ComImport, Guid("D666063F-1587-4E43-81F1-B948E807363F"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IDevice { [PreserveSig] int Activate(ref Guid iid, int ctx, IntPtr p, [MarshalAs(UnmanagedType.IUnknown)] out object o); }
    [ComImport, Guid("5CDF2C82-841E-4546-9722-0CF74078229A"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IVolume
    {
        [PreserveSig] int RegisterControlChangeNotify(IntPtr n); [PreserveSig] int UnregisterControlChangeNotify(IntPtr n); [PreserveSig] int GetChannelCount(out int n);
        [PreserveSig] int SetMasterVolumeLevel(float db, IntPtr ctx); [PreserveSig] int SetMasterVolumeLevelScalar(float v, IntPtr ctx); [PreserveSig] int GetMasterVolumeLevel(out float db); [PreserveSig] int GetMasterVolumeLevelScalar(out float v);
        [PreserveSig] int SetChannelVolumeLevel(int c, float db, IntPtr ctx); [PreserveSig] int SetChannelVolumeLevelScalar(int c, float v, IntPtr ctx); [PreserveSig] int GetChannelVolumeLevel(int c, out float db); [PreserveSig] int GetChannelVolumeLevelScalar(int c, out float v);
        [PreserveSig] int SetMute(bool m, IntPtr ctx); [PreserveSig] int GetMute(out bool m);
    }
    static IEnumerator all;
    public static float? Read()
    {
        try
        {
            all = all ?? (IEnumerator)new Enumerator();
            if (all.GetDefaultAudioEndpoint(0, 1, out var d) != 0) return null;      // no speakers
            var iid = typeof(IVolume).GUID; int hr = d.Activate(ref iid, 23, IntPtr.Zero, out var o); Marshal.ReleaseComObject(d);
            if (hr != 0) return null;
            var v = (IVolume)o; v.GetMute(out var mute); v.GetMasterVolumeLevelScalar(out var x); Marshal.ReleaseComObject(o); return mute ? 0 : x;
        }
        catch (COMException) { all = null; return null; }
    }
}
