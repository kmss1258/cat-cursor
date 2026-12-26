using System;
using System.Runtime.InteropServices;
using SkiaSharp;

/// A picture in memory that both the graphics card's copy and Skia can write to. BGRA, premultiplied, top row first.
sealed unsafe class Surface : IDisposable
{
    public readonly int w, h; public readonly IntPtr bits; public readonly SKCanvas g;
    /// Average milliseconds a drawing of the cat on this surface takes. Without a graphics card it is a lot, and then fewer are made.
    public double cost; public bool Heavy => cost > 5;
    readonly SKSurface skia; readonly SKImageInfo info;
    public Surface(int w, int h)
    {
        this.w = w; this.h = h; bits = (IntPtr)NativeMemory.AllocZeroed((nuint)(w * h), 4); info = new SKImageInfo(w, h, SKColorType.Bgra8888, SKAlphaType.Premul);
        skia = SKSurface.Create(info, bits, w * 4); g = skia.Canvas;
    }
    public void Clear() => new Span<uint>((void*)bits, w * h).Clear();
    /// A copy that owns its memory.
    public SKImage Image() => SKImage.FromPixelCopy(info, bits, w * 4);
    public void Dispose() { skia.Dispose(); NativeMemory.Free((void*)bits); }
}
