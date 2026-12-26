using System;

enum Arrow { own, dot, none }

/// Everything the cat needs from the system it runs on. Real pixels, y pointing down. Used by one thread only.
abstract class Desktop : IDisposable
{
    public static Desktop Open() => OperatingSystem.IsWindows() ? new WindowsDesktop() : new LinuxDesktop();

    public int x, y;                                    // the pointer
    public bool left, right, other;                     // currently held
    public int leftClicks, rightClicks, otherClicks;    // new presses, counted until Forget
    public double scroll;                               // one notch is 6
    public bool typed;                                  // there was input that was not the mouse. No key is ever read.
    public bool busy, menu, away;                       // a waiting pointer, an open menu, a full-screen game
    public void Forget() { leftClicks = rightClicks = otherClicks = 0; scroll = 0; typed = false; }

    /// Hears what happened since the last time. `slow` also asks for what only needs checking a few times a second.
    public abstract void Listen(bool slow);
    public abstract double Scale { get; }               // at the pointer
    public abstract (int l, int t, int r, int b) Room(int x, int y);
    public abstract float? Volume { get; }
    /// Swaps the arrow for a dot, or for nothing. Text, hand and resize pointers carry meaning, so those stay as they are.
    public abstract void Point(Arrow a);
    public abstract Layer Layer(bool clickable = false);
    public abstract void NextFrame();
    public abstract void Dispose();

    /// Marks the exact spot where you click.
    public static void Dot(Surface s, float scale)
    {
        using var white = Effects.Brush(SkiaSharp.SKColors.White); using var dark = Effects.Brush(new SkiaSharp.SKColor(64, 64, 64)); float m = s.w / 2f;
        s.g.ResetMatrix(); s.g.DrawCircle(m, m, 4.5f * scale, white); s.g.DrawCircle(m, m, 3 * scale, dark);
    }
}

/// A see-through window that always stays on top.
abstract class Layer : IDisposable
{
    protected Surface s; public Action grab, putAway;
    public Surface Canvas(int w, int h) { if (s == null || s.w != w || s.h != h) { s?.Dispose(); s = new Surface(w, h); } return s; }
    public abstract void Present(int x, int y, double alpha);
    public abstract void Show(bool on);
    public abstract void Raise();                       // other always-on-top windows may have covered us
    public abstract void Under(Layer top);              // right behind another one, in one go so nothing flashes
    public virtual void Dispose() { s?.Dispose(); s = null; }
}
