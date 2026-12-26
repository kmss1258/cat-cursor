using System;
using System.Collections.Generic;
using System.IO;
using System.Reflection;

/// Draws the cat on the graphics card: Direct3D 11 on Windows, OpenGL on Linux. The shader is the same file.
abstract unsafe class Renderer
{
    static Renderer shared; static readonly object gate = new object();
    public static Renderer Shared { get { lock (gate) return shared ??= OperatingSystem.IsWindows() ? new Direct3D() : new OpenGL(); } }
    /// What does the drawing, for the tests.
    public string Name { get; protected set; }

    protected static byte[] Resource(string n) { using var r = Assembly.GetExecutingAssembly().GetManifestResourceStream(n); using var m = new MemoryStream(); r.CopyTo(m); return m.ToArray(); }

    /// Fills the surface with one frame. `ox`, `oy` is the canvas point at the bottom left corner.
    public void Draw(RigFrame f, Surface to, float scale, float ox = 0, float oy = 0)
    {
        var u = f.u; int n = Math.Min(100, f.prims.Count); u.view.x = scale; u.view.y = to.h; u.view.z = n; u.headC.x -= ox; u.headC.y -= oy;
        var pr = new Prim[100];
        for (int i = 0; i < n; i++) { var q = f.prims[i]; q.a.x -= ox; q.a.y -= oy; q.b.x -= ox; q.b.y -= oy; q.sh.x -= ox; q.sh.y -= oy; q.sh.z -= ox; q.sh.w -= oy; pr[i] = q; }
        Draw(u, pr, to);
    }
    protected abstract void Draw(Uniforms u, Prim[] pr, Surface to);
}
