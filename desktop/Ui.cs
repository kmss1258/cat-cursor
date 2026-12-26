using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Threading.Tasks;
using Avalonia;
using Avalonia.Automation;
using Avalonia.Controls;
using Avalonia.Controls.Templates;
using Avalonia.Controls.Shapes;
using Avalonia.Input;
using Avalonia.Interactivity;
using Avalonia.Media;
using Avalonia.Media.Imaging;
using Avalonia.Platform;
using Avalonia.Threading;
using SkiaSharp;
using Path = Avalonia.Controls.Shapes.Path;

/// Colours, letters and pictures that every screen uses.
static class Ui
{
    static SolidColorBrush B(string hex) => new SolidColorBrush(Color.Parse("#" + hex));
    public static readonly SolidColorBrush Gold = B("E5B437"), Page = B("E9E9E8"), Card = B("F5F5F3"), Ink = B("555553"), Rail = B("DCDCDA");
    static readonly FontFamily Fig = new("avares://cat-cursor/Fonts#Figtree"), Medium = new("avares://cat-cursor/Fonts#Figtree Medium");
    public static IBrush Hex(string hex) => B(hex);
    public static IBrush Black(double a) => new SolidColorBrush(Colors.Black, a);
    public static TextBlock Text(string t, double size, int weight = 500, IBrush color = null) => new TextBlock { Text = t, FontSize = size, Foreground = color ?? Brushes.Black, IsHitTestVisible = false }.Weigh(weight);
    public static TextBlock Weigh(this TextBlock t, int weight) { t.FontFamily = weight == 500 ? Medium : Fig; t.FontWeight = weight == 500 ? FontWeight.Normal : (FontWeight)weight; return t; }
    public static T Name<T>(this T c, string name) where T : Control { AutomationProperties.SetName(c, name); return c; }
    public static Path Line(string d, double w = 2.3) => new Path { Data = Geometry.Parse(d), Stroke = Brushes.Black, StrokeThickness = w, StrokeLineCap = PenLineCap.Round, StrokeJoin = PenLineJoin.Round, IsHitTestVisible = false };
    public static Path Solid(string d) => new Path { Data = Geometry.Parse(d), Fill = Brushes.Black, IsHitTestVisible = false };

    public static unsafe Bitmap Picture(SKImage i)
    {
        using (i) using (var p = i.PeekPixels()) return new Bitmap(PixelFormat.Bgra8888, AlphaFormat.Premul, p.GetPixels(), new PixelSize(i.Width, i.Height), new Vector(96, 96), p.RowBytes);
    }
    public static WindowIcon Icon(SKImage i) { using (i) using (var d = i.Encode(SKEncodedImageFormat.Png, 100)) return new WindowIcon(new MemoryStream(d.ToArray())); }
    public static void Say(string text)
    {
        var ok = new Pill("OK", null, 36, 20, 13) { On = true, HorizontalAlignment = Avalonia.Layout.HorizontalAlignment.Right }; var t = Text(text, 13); t.TextWrapping = TextWrapping.Wrap; t.MaxWidth = 380;
        var w = new Window { Title = "Cat Cursor", SizeToContent = SizeToContent.WidthAndHeight, CanResize = false, Background = Page, WindowStartupLocation = WindowStartupLocation.CenterScreen, Content = new StackPanel { Margin = new Thickness(20), Spacing = 16, Children = { t, ok } } };
        ok.Click += (_, _) => w.Close(); w.Show();
    }
}

/// Places each child by a point of the design: its centre, or its left edge (0) or right edge (1).
class Board : Panel
{
    static readonly AttachedProperty<double> X = AvaloniaProperty.RegisterAttached<Board, Control, double>("X"), Y = AvaloniaProperty.RegisterAttached<Board, Control, double>("Y"), Anchor = AvaloniaProperty.RegisterAttached<Board, Control, double>("Anchor", 0.5);
    static Board() => AffectsParentArrange<Board>(X, Y, Anchor);
    public T Put<T>(T c, double x, double y, double w = double.NaN, double h = double.NaN, double anchor = 0.5) where T : Control { c.Width = w; c.Height = h; c.SetValue(Anchor, anchor); Move(c, x, y); Children.Add(c); return c; }
    public static void Move(Control c, double x, double y) { c.SetValue(X, x); c.SetValue(Y, y); }
    /// A picture of a character standing with its feet on (x, y).
    public T Feet<T>(T c, double x, double y, double s) where T : Control => Put(c, x, y - 52 * s, 240 * s, 220 * s);
    protected override Size MeasureOverride(Size a) { foreach (var c in Children) c.Measure(Size.Infinity); return default; }
    protected override Size ArrangeOverride(Size f) { foreach (var c in Children) { var z = c.DesiredSize; c.Arrange(new Rect(new Point(c.GetValue(X) - z.Width * c.GetValue(Anchor), c.GetValue(Y) - z.Height / 2), z)); } return f; }
}

/// A rounded button. Gold when it is on.
class Pill : Button
{
    protected override Type StyleKeyOverride => typeof(Pill);
    readonly Border face; readonly TextBlock label; readonly IBrush off, over, chosen; bool on;
    public Pill(object content, Action click, double high = 50, double pad = 20, double size = 16.5, IBrush off = null, IBrush over = null, IBrush chosen = null)
    {
        this.off = off ?? Ui.Card; this.over = over ?? Brushes.White; this.chosen = chosen ?? Ui.Gold; label = content as TextBlock ?? (content is string t ? Ui.Text(t, size) : null); var c = label ?? (Control)content;
        c.HorizontalAlignment = Avalonia.Layout.HorizontalAlignment.Center; c.VerticalAlignment = Avalonia.Layout.VerticalAlignment.Center;
        face = new Border { Height = high, Padding = new Thickness(pad, 0), CornerRadius = new CornerRadius(high / 2), BorderThickness = new Thickness(0), Child = c }; Template = new FuncControlTemplate<Pill>((p, _) => p.face); if (label != null) this.Name(label.Text);
        if (click != null) Click += (_, _) => click(); Paint();
    }
    public bool On { get => on; set { if (on == value) return; on = value; Paint(); } }
    void Paint() { face.Background = IsPressed ? on ? new SolidColorBrush(Ui.Gold.Color, 0.8) : Ui.Rail : on ? chosen : IsPointerOver ? over : off; label?.Weigh(on ? 700 : 500); Opacity = IsEnabled ? 1 : 0.45; }
    protected override void OnPropertyChanged(AvaloniaPropertyChangedEventArgs e) { base.OnPropertyChanged(e); if (face != null && (e.Property == IsPressedProperty || e.Property == IsPointerOverProperty || e.Property == IsEnabledProperty)) Paint(); }
    protected override void OnGotFocus(GotFocusEventArgs e) { base.OnGotFocus(e); if (e.NavigationMethod == NavigationMethod.Tab) { face.BorderThickness = new Thickness(2); face.BorderBrush = Brushes.Black; } }
    protected override void OnLostFocus(RoutedEventArgs e) { base.OnLostFocus(e); face.BorderThickness = new Thickness(0); }
}
/// An invisible button over a part of the picture.
sealed class Spot : Pill { public Spot(string name, Action click) : base(new Panel(), click, double.NaN, 0, 1, Brushes.Transparent, Brushes.Transparent, Brushes.Transparent) => this.Name(name); }

/// One row that fills the width, giving every button the same extra room.
sealed class Justified : Panel
{
    const double Gap = 7;
    protected override Size MeasureOverride(Size a) { foreach (var c in Children) c.Measure(Size.Infinity); return new Size(0, Children.Max(c => c.DesiredSize.Height)); }
    protected override Size ArrangeOverride(Size f) { double extra = (f.Width - Children.Sum(c => c.DesiredSize.Width) - Gap * (Children.Count - 1)) / Children.Count, x = 0; foreach (var c in Children) { double w = c.DesiredSize.Width + extra; c.Arrange(new Rect(x, 0, w, f.Height)); x += w + Gap; } return f; }
}

/// Pictures of characters, made on another thread and kept.
static class Thumbs
{
    static readonly Dictionary<string, Bitmap> cache = new(); static Task line = Task.CompletedTask;
    public static Image Frame(this Image i, Style s, Act a, int n, float scale) => Show(i, $"{s.Key} {a} {n} {scale}", () => Still.Frame(s, a, n, scale * 2));
    public static Image Portrait(this Image i, Style s) => Show(i, s.Key, () => Still.Image(s, heading: -2.2f, scale: 1.4f, crop: s.animal == Animal.picture ? SKRect.Create(52, 40, 136, 136) : SKRect.Create(52, 38, 142, 142)));
    public static Image Logo(this Image i, Style s) => Show(i, "logo " + s.Key, () => Still.Logo(s, 120));
    static Image Show(Image i, string key, Func<SKImage> make)
    {
        if (Equals(i.Tag, key)) return i; i.Tag = key; RenderOptions.SetBitmapInterpolationMode(i, BitmapInterpolationMode.HighQuality); i.IsHitTestVisible = false;
        if (cache.TryGetValue(key, out var hit)) { i.Source = hit; return i; }
        line = line.ContinueWith(_ =>
        {
            if (!Wanted(i, key)) return; var b = Ui.Picture(make());
            Dispatcher.UIThread.Post(() => { if (cache.Count > 400) cache.Clear(); cache[key] = b; if (Equals(i.Tag, key)) i.Source = b; });
        }, TaskScheduler.Default); return i;
    }
    /// Someone clicking through styles quickly must not wait for pictures nobody looks at any more.
    static bool Wanted(Image i, string key) => Dispatcher.UIThread.Invoke(() => { if (!Equals(i.Tag, key)) return false; if (!cache.TryGetValue(key, out var hit)) return true; i.Source = hit; return false; });
}

/// Something that moves while it can be seen.
abstract class Moving : Control
{
    bool on; TimeSpan last;
    protected abstract void Step(double dt);
    protected Moving() => IsHitTestVisible = false;
    protected override void OnAttachedToVisualTree(VisualTreeAttachmentEventArgs e) { base.OnAttachedToVisualTree(e); if (!on) { on = true; last = default; Next(); } }
    protected override void OnDetachedFromVisualTree(VisualTreeAttachmentEventArgs e) { base.OnDetachedFromVisualTree(e); on = false; }
    void Next() => TopLevel.GetTopLevel(this)?.RequestAnimationFrame(Tick);
    void Tick(TimeSpan now)
    {
        if (!on) return; double dt = last == default ? 0 : Math.Clamp((now - last).TotalSeconds, 0, 0.05); last = now;
        if (!IsEffectivelyVisible || TopLevel.GetTopLevel(this) is Window { WindowState: WindowState.Minimized }) { DispatcherTimer.RunOnce(() => { if (on) Next(); }, TimeSpan.FromSeconds(0.1)); return; }
        Step(dt); Next();
    }
}
/// A moving character, drawn at exactly as many pixels as it covers.
abstract class LiveView : Moving
{
    Surface s; WriteableBitmap b; double rest;
    /// Without a graphics card, a third of the time goes to drawing and the rest to everything else.
    protected bool Ready(double dt) => (rest -= dt) <= 0;
    protected abstract void Paint(Surface s, float scale);
    protected void Redraw()
    {
        if (TopLevel.GetTopLevel(this) is not { } top || Bounds.Width < 4) return; double k = (this.TransformToVisual(top)?.M11 ?? 1) * top.RenderScaling; int w = (int)Math.Ceiling(Bounds.Width * k), h = (int)Math.Ceiling(Bounds.Height * k);
        if (s == null || s.w != w || s.h != h) { s?.Dispose(); b?.Dispose(); s = new Surface(w, h); b = new WriteableBitmap(new PixelSize(w, h), new Vector(96, 96), PixelFormat.Bgra8888, AlphaFormat.Premul); }
        Paint(s, (float)(Bounds.Width * k / Rig.CanvasW)); rest = s.Heavy ? s.cost * 0.003 : 0;
        using (var l = b.Lock()) unsafe { for (int y = 0; y < h; y++) Buffer.MemoryCopy((byte*)s.bits + y * w * 4, (byte*)l.Address + y * l.RowBytes, w * 4, w * 4); }
        InvalidateVisual();
    }
    public override void Render(DrawingContext c) { if (b != null) c.DrawImage(b, new Rect(b.Size), new Rect(Bounds.Size)); }
    protected override void OnDetachedFromVisualTree(VisualTreeAttachmentEventArgs e) { base.OnDetachedFromVisualTree(e); s?.Dispose(); b?.Dispose(); s = null; b = null; }
}
