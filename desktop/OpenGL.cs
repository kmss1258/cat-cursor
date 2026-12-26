using System;
using System.Collections.Concurrent;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading;

/// Draws the cat with OpenGL 3.3, off screen. It has a thread to itself, so it never gets in the way of the window's own OpenGL.
sealed unsafe class OpenGL : Renderer
{
    const string E = "libEGL.so.1";
    [DllImport("libX11.so.6")] static extern IntPtr XOpenDisplay(IntPtr name);
    [DllImport(E)] static extern IntPtr eglGetDisplay(IntPtr native);
    [DllImport(E)] static extern int eglInitialize(IntPtr d, out int major, out int minor);
    [DllImport(E)] static extern int eglBindAPI(int api);
    [DllImport(E)] static extern int eglChooseConfig(IntPtr d, int[] want, out IntPtr config, int size, out int n);
    [DllImport(E)] static extern IntPtr eglCreatePbufferSurface(IntPtr d, IntPtr config, int[] want);
    [DllImport(E)] static extern IntPtr eglCreateContext(IntPtr d, IntPtr config, IntPtr share, int[] want);
    [DllImport(E)] static extern int eglMakeCurrent(IntPtr d, IntPtr draw, IntPtr read, IntPtr ctx);
    [DllImport(E)] static extern IntPtr eglGetProcAddress(string name);
    [DllImport(E)] static extern int eglGetError();

    static IntPtr F(string n) { var p = eglGetProcAddress(n); return p != IntPtr.Zero ? p : throw new InvalidOperationException("OpenGL has no " + n); }

    readonly BlockingCollection<Action> jobs = new BlockingCollection<Action>(); Exception broken;
    sealed class Target { public int w, h; public uint tex, fbo; public long used; }
    readonly List<Target> targets = new List<Target>(); long clock;
    delegate* unmanaged<int, uint*, void> genTextures, genBuffers, genFramebuffers, genArrays, delTextures, delFramebuffers;
    delegate* unmanaged<int, uint, void> bindTexture, bindBuffer, bindFramebuffer;
    delegate* unmanaged<int, uint, uint, void> bindBase;
    delegate* unmanaged<int, nint, void*, int, void> bufferData; delegate* unmanaged<int, int, void> rowLength;
    delegate* unmanaged<int, int, int, int, void> viewport;
    delegate* unmanaged<int, int, int, int, int, int, void*, void> readPixels;

    public OpenGL()
    {
        var ready = new ManualResetEventSlim();
        new Thread(() =>
        {
            try { Create(); } catch (Exception e) { broken = e; }
            ready.Set(); if (broken != null) return;
            foreach (var j in jobs.GetConsumingEnumerable()) j();
        }) { IsBackground = true, Name = "draw" }.Start();
        ready.Wait(); if (broken != null) throw new InvalidOperationException("Starting OpenGL failed: " + broken.Message, broken);
    }
    protected override void Draw(Uniforms u, Prim[] pr, Surface to, int x, int y, int w, int h)
    {
        Exception bad = null; using var done = new ManualResetEventSlim();
        jobs.Add(() => { try { Paint(u, pr, to, x, y, w, h); } catch (Exception e) { bad = e; } finally { done.Set(); } });
        done.Wait(); if (bad != null) throw new InvalidOperationException(bad.Message, bad);
    }

    void Create()
    {
        var d = eglGetDisplay(XOpenDisplay(IntPtr.Zero));
        if (eglInitialize(d, out _, out _) == 0) throw new InvalidOperationException("no EGL on this display (0x" + eglGetError().ToString("X") + ")");
        eglBindAPI(0x30A2);
        if (eglChooseConfig(d, new[] { 0x3033, 1, 0x3040, 8, 0x3038 }, out var config, 1, out int n) == 0 || n == 0) throw new InvalidOperationException("no graphics driver for OpenGL");
        var s = eglCreatePbufferSurface(d, config, new[] { 0x3057, 1, 0x3056, 1, 0x3038 });
        var c = eglCreateContext(d, config, IntPtr.Zero, new[] { 0x3098, 3, 0x30FB, 3, 0x30FD, 1, 0x3038 });
        if (c == IntPtr.Zero || eglMakeCurrent(d, s, s, c) == 0) throw new InvalidOperationException("OpenGL 3.3 is not available (0x" + eglGetError().ToString("X") + ")");
        Name = "OpenGL on " + Marshal.PtrToStringAnsi(((delegate* unmanaged<int, IntPtr>)F("glGetString"))(0x1F01));

        genTextures = (delegate* unmanaged<int, uint*, void>)F("glGenTextures"); genBuffers = (delegate* unmanaged<int, uint*, void>)F("glGenBuffers"); genFramebuffers = (delegate* unmanaged<int, uint*, void>)F("glGenFramebuffers"); genArrays = (delegate* unmanaged<int, uint*, void>)F("glGenVertexArrays");
        delTextures = (delegate* unmanaged<int, uint*, void>)F("glDeleteTextures"); delFramebuffers = (delegate* unmanaged<int, uint*, void>)F("glDeleteFramebuffers");
        bindTexture = (delegate* unmanaged<int, uint, void>)F("glBindTexture"); bindBuffer = (delegate* unmanaged<int, uint, void>)F("glBindBuffer"); bindFramebuffer = (delegate* unmanaged<int, uint, void>)F("glBindFramebuffer");
        bindBase = (delegate* unmanaged<int, uint, uint, void>)F("glBindBufferBase"); bufferData = (delegate* unmanaged<int, nint, void*, int, void>)F("glBufferData");
        rowLength = (delegate* unmanaged<int, int, void>)F("glPixelStorei"); viewport = (delegate* unmanaged<int, int, int, int, void>)F("glViewport"); readPixels = (delegate* unmanaged<int, int, int, int, int, int, void*, void>)F("glReadPixels");

        uint p = ((delegate* unmanaged<uint>)F("glCreateProgram"))(), vao; var attach = (delegate* unmanaged<uint, uint, void>)F("glAttachShader");
        attach(p, Compile(0x8B31, "#version 330 core\nvoid main() { vec2 p = vec2(gl_VertexID & 2, (gl_VertexID << 1) & 2); gl_Position = vec4(p * 2 - 1, 0, 1); }"));
        attach(p, Compile(0x8B30, Translate(Encoding.UTF8.GetString(Resource("cat.hlsl")))));
        ((delegate* unmanaged<uint, void>)F("glLinkProgram"))(p); int ok; ((delegate* unmanaged<uint, int, int*, void>)F("glGetProgramiv"))(p, 0x8B82, &ok);
        if (ok == 0) throw new InvalidOperationException("the shader does not link: " + Log("glGetProgramInfoLog", p));
        ((delegate* unmanaged<uint, void>)F("glUseProgram"))(p); genArrays(1, &vao); ((delegate* unmanaged<uint, void>)F("glBindVertexArray"))(vao);
        uint* b = stackalloc uint[2]; genBuffers(2, b);
        var index = (delegate* unmanaged<uint, byte*, uint>)F("glGetUniformBlockIndex"); var link = (delegate* unmanaged<uint, uint, uint, void>)F("glUniformBlockBinding");
        for (uint i = 0; i < 2; i++) { bindBase(0x8A11, i, b[i]); fixed (byte* name = Encoding.ASCII.GetBytes("C" + i + "\0")) link(p, index(p, name), i); }
        uniforms = b[0]; prims = b[1];
    }
    uint uniforms, prims;

    /// HLSL and GLSL are close enough that swapping some words does it.
    static string Translate(string s)
    {
        s = Regex.Replace(s, @"(?m)^float4 vs\(.*$", ""); s = Regex.Replace(s, @"cbuffer (\w+) : register\(\w+\)", "layout(std140) uniform $1"); s = Regex.Replace(s, @"\[(loop|unroll|branch)\]", "");
        s = s.Replace("float4 fs(float4 pos : SV_Position) : SV_Target", "float4 fs(float4 pos)");
        foreach (var (a, b) in new[] { ("float2", "vec2"), ("float3", "vec3"), ("float4", "vec4"), ("lerp", "mix"), ("frac", "fract"), ("atan2", "atan"), ("smoothstep", "ramp") }) s = Regex.Replace(s, @"\b" + a + @"\b", b);
        // GLSL leaves smoothstep undefined when the edges run downwards. Red and blue swap because that is how the pictures are stored.
        return "#version 330 core\nfloat ramp(float a, float b, float x) { float t = clamp((x - a) / (b - a), 0.0, 1.0); return t * t * (3 - 2 * t); }\n" + s + "\nout vec4 result;\nvoid main() { result = fs(gl_FragCoord).bgra; }\n";
    }
    uint Compile(int kind, string src)
    {
        uint s = ((delegate* unmanaged<int, uint>)F("glCreateShader"))(kind); int ok;
        fixed (byte* b = Encoding.UTF8.GetBytes(src + "\0")) { byte* q = b; ((delegate* unmanaged<uint, int, byte**, int*, void>)F("glShaderSource"))(s, 1, &q, null); }
        ((delegate* unmanaged<uint, void>)F("glCompileShader"))(s); ((delegate* unmanaged<uint, int, int*, void>)F("glGetShaderiv"))(s, 0x8B81, &ok);
        return ok != 0 ? s : throw new InvalidOperationException("the shader does not compile: " + Log("glGetShaderInfoLog", s));
    }
    static string Log(string f, uint o) { var b = new byte[4000]; int n; fixed (byte* p = b) ((delegate* unmanaged<uint, int, int*, byte*, void>)F(f))(o, b.Length, &n, p); return Encoding.UTF8.GetString(b, 0, Math.Max(0, n)); }

    Target For(int w, int h)
    {
        var t = targets.Find(x => x.w == w && x.h == h);
        if (t == null)
        {
            if (targets.Count >= 6) { targets.Sort((a, b) => a.used.CompareTo(b.used)); uint x = targets[0].tex, y = targets[0].fbo; delFramebuffers(1, &y); delTextures(1, &x); targets.RemoveAt(0); }
            uint tex, fbo; genTextures(1, &tex); bindTexture(0xDE1, tex);
            ((delegate* unmanaged<int, int, int, int, int, int, int, int, void*, void>)F("glTexImage2D"))(0xDE1, 0, 0x8058, w, h, 0, 0x1908, 0x1401, null);
            genFramebuffers(1, &fbo); bindFramebuffer(0x8D40, fbo); ((delegate* unmanaged<int, int, int, uint, int, void>)F("glFramebufferTexture2D"))(0x8D40, 0x8CE0, 0xDE1, tex, 0);
            targets.Add(t = new Target { w = w, h = h, tex = tex, fbo = fbo });
        }
        t.used = ++clock; return t;
    }
    void Paint(Uniforms u, Prim[] pr, Surface to, int x, int y, int w, int h)
    {
        var t = For(to.w, to.h); bindFramebuffer(0x8D40, t.fbo); viewport(x, y, w, h);
        bindBuffer(0x8A11, uniforms); bufferData(0x8A11, sizeof(Uniforms), &u, 0x88E0);
        fixed (Prim* p = pr) { bindBuffer(0x8A11, prims); bufferData(0x8A11, sizeof(Prim) * pr.Length, p, 0x88E0); }
        ((delegate* unmanaged<int, int, int, void>)F("glDrawArrays"))(4, 0, 3);
        rowLength(0xD02, to.w); readPixels(x, y, w, h, 0x1908, 0x1401, (uint*)to.bits + y * to.w + x);       // row 0 is where the shader said y = 0, which is the top
    }
}
