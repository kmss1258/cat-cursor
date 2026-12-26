using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Reflection;

/// Draws the cat on the graphics card: Direct3D 11 on Windows, OpenGL on Linux. The shader is the same file.
abstract unsafe class Renderer
{
    static Renderer shared; static readonly object gate = new object();
    public static Renderer Shared { get { lock (gate) return shared ??= OperatingSystem.IsWindows() ? new Direct3D() : new OpenGL(); } }
    /// What does the drawing, for the tests.
    public string Name { get; protected set; }

    [ThreadStatic] static Prim[] buffer;
    protected static byte[] Resource(string n) { using var r = Assembly.GetExecutingAssembly().GetManifestResourceStream(n); using var m = new MemoryStream(); r.CopyTo(m); return m.ToArray(); }

    /// Fills the surface with one frame. `ox`, `oy` is the canvas point at the bottom left corner.
    public void Draw(RigFrame f, Surface to, float scale, float ox = 0, float oy = 0)
    {
        var clock = Stopwatch.StartNew(); var u = f.u; int n = Math.Min(100, f.prims.Count); u.view.x = scale; u.view.y = to.h; u.view.z = n; u.headC.x -= ox; u.headC.y -= oy;
        var pr = buffer ??= new Prim[100];
        for (int i = 0; i < n; i++) { var q = f.prims[i]; q.a.x -= ox; q.a.y -= oy; q.b.x -= ox; q.b.y -= oy; q.sh.x -= ox; q.sh.y -= oy; q.sh.z -= ox; q.sh.w -= oy; pr[i] = q; }
        // Only the part with something in it is drawn and fetched. 20 units are enough for the outline, its glow and the shadow.
        float l = 1e6f, r = -1e6f, b = 1e6f, t = -1e6f; const float far = 20;
        for (int i = 0; i < n; i++)
        {
            ref var q = ref pr[i]; float w = Math.Max(q.a.w, q.b.w) + far; l = Math.Min(l, Math.Min(Math.Min(q.a.x, q.b.x), Math.Min(q.sh.x, q.sh.z)) - w); r = Math.Max(r, Math.Max(Math.Max(q.a.x, q.b.x), Math.Max(q.sh.x, q.sh.z)) + w);
            b = Math.Min(b, Math.Min(Math.Min(q.a.y, q.b.y) - w, Math.Min(q.sh.y, q.sh.w) - w / 2.1f)); t = Math.Max(t, Math.Max(Math.Max(q.a.y, q.b.y) + w, Math.Max(q.sh.y, q.sh.w) + w / 2.1f));
        }
        int x0 = Math.Clamp((int)(l * scale), 0, to.w), x1 = Math.Clamp((int)(r * scale) + 1, 0, to.w), y0 = Math.Clamp((int)(to.h - t * scale), 0, to.h), y1 = Math.Clamp((int)(to.h - b * scale) + 1, 0, to.h);
        to.Clear(); if (x1 > x0 && y1 > y0) Draw(u, pr, to, x0, y0, x1 - x0, y1 - y0);
        to.cost += (clock.Elapsed.TotalMilliseconds - to.cost) * 0.1;
    }
    protected abstract void Draw(Uniforms u, Prim[] pr, Surface to, int x, int y, int w, int h);
}
