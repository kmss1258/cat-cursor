using System;
using System.Collections.Generic;
using System.Linq;
using System.Text;
using Avalonia;
using Avalonia.Controls;
using Avalonia.Controls.Shapes;
using Avalonia.Input;
using Avalonia.Interactivity;
using Avalonia.Media;
using Layout = Avalonia.Layout;

/// The pretend desktop in the playground: files to drag, open, rename and throw away.
sealed class Doc { public string name = "meow.txt", text = "meow\nmeow meow\nmeow meow meow\n\nTo do\n1. Nap\n2. Catch the yarn\n3. Nap again"; public double x = 834, y = 87; public int tag = -1; }
sealed class Pane { public Doc doc; public bool info; public double x, y; }

sealed class Desk
{
    public static readonly string[] Tags = { "Red", "Orange", "Yellow", "Green", "Blue", "Purple", "Gray" }, Colours = { "F0484E", "F5A623", "F7D925", "47D860", "3B8DF7", "B14BEA", "979799" };
    public readonly List<Doc> docs = new() { new Doc() }; public readonly List<Pane> panes = new(); public Doc picked, renaming; public event Action Changed;
    public void Tell() => Changed?.Invoke();
    public void Done() { if (picked == null && renaming == null) return; picked = renaming = null; Tell(); }
    public void Pick(Doc d) { if (picked == d) return; picked = d; if (renaming != d) renaming = null; Tell(); }
    public void Open(Doc d, bool info = false)
    {
        var p = panes.Find(x => x.doc == d && x.info == info); double n = panes.Count % 5 * 22; if (p == null) p = new Pane { doc = d, info = info, x = 440 + n, y = 300 + n }; else panes.Remove(p);
        panes.Add(p); Tell();
    }
    public void Trash(Doc d) { panes.RemoveAll(p => p.doc == d); docs.Remove(d); Tell(); }
    public void Duplicate(Doc d)
    {
        int dot = d.name.LastIndexOf('.'); if (dot < 0) dot = d.name.Length; string b = d.name[..dot], ext = d.name[dot..], name = $"{b} copy{ext}"; for (int n = 2; docs.Any(x => x.name == name); n++) name = $"{b} copy {n}{ext}";
        var c = new Doc { name = name, x = d.x, y = d.y > 460 ? d.y - 110 : d.y + 110, tag = d.tag, text = d.text }; docs.Add(c); picked = c; Tell();
    }
}

/// Keeps one view for every file and window, so nothing is rebuilt under the mouse.
sealed class DeskView : Board
{
    readonly Desk desk; readonly Dictionary<object, Control> views = new();
    public DeskView(Desk d) { desk = d; desk.Changed += Refresh; DetachedFromVisualTree += (_, _) => desk.Changed -= Refresh; Refresh(); }
    void Refresh()
    {
        var want = desk.docs.Cast<object>().Concat(desk.panes).ToList();
        foreach (var gone in views.Keys.Except(want).ToList()) { Children.Remove(views[gone]); views.Remove(gone); }
        for (int i = 0; i < want.Count; i++)
        {
            var k = want[i]; if (!views.TryGetValue(k, out var v)) { views[k] = v = k is Doc d ? new DocView(desk, d) : new PaneView(desk, (Pane)k); if (k is Doc q) Put(v, q.x, q.y + 18, 80, 94); else { var p = (Pane)k; Put(v, p.x, p.y); } }
            v.ZIndex = i; if (v is DocView a) a.Refresh(); else ((PaneView)v).Refresh();
        }
    }
}

sealed class DocView : Board
{
    readonly Desk desk; readonly Doc doc; readonly Border back, plate; readonly TextBlock name; readonly Ellipse dot; readonly TextBox box; Point from; double ox, oy; bool held;
    public DocView(Desk k, Doc d)
    {
        desk = k; doc = d; Background = Brushes.Transparent; Focusable = true; back = Put(new Border { CornerRadius = new CornerRadius(5), Child = new Sheet() }, 40, 29, 48, 58);
        dot = new Ellipse { Width = 7, Height = 7, VerticalAlignment = Layout.VerticalAlignment.Center }; name = Ui.Text("", 10.5); name.TextAlignment = TextAlignment.Center; name.TextWrapping = TextWrapping.Wrap; name.MaxLines = 2; name.MaxWidth = 66; name.TextTrimming = TextTrimming.CharacterEllipsis;
        plate = Put(new Border { CornerRadius = new CornerRadius(3), Padding = new Thickness(4, 1), Child = new StackPanel { Orientation = Layout.Orientation.Horizontal, Spacing = 3, Children = { dot, name } } }, 40, 69);
        box = Put(new TextBox { FontSize = 10.5, MinHeight = 0, Padding = new Thickness(2, 1), TextAlignment = TextAlignment.Center, MaxLength = 40, IsVisible = false }, 40, 69, 84);
        box.KeyDown += (_, e) => { if (e.Key == Key.Enter) Commit(); else if (e.Key == Key.Escape) desk.Done(); }; box.LostFocus += (_, _) => Commit();
        KeyDown += (_, e) => { if (box.IsVisible) return; if (e.Key == Key.Enter) desk.Open(doc); else if (e.Key == Key.Delete) desk.Trash(doc); };
        ContextRequested += (_, e) => { if (box.IsVisible) return; e.Handled = true; desk.Pick(doc); Menu().Open(this); };
    }
    public void Refresh()
    {
        bool on = desk.picked == doc, edit = desk.renaming == doc; back.Background = on ? Ui.Black(0.13) : null; plate.Background = on ? Ui.Hex("1D63D1") : null; name.Foreground = on ? Brushes.White : Brushes.Black; name.Text = doc.name; this.Name(doc.name);
        dot.IsVisible = doc.tag >= 0; if (doc.tag >= 0) dot.Fill = Ui.Hex(Desk.Colours[doc.tag]); plate.IsVisible = !edit; Move(plate, 40, name.Text.Length > 12 ? 74 : 67);
        if (edit && !box.IsVisible) { box.Text = doc.name; box.IsVisible = true; Avalonia.Threading.Dispatcher.UIThread.Post(() => { box.Focus(); box.SelectAll(); }); } else if (!edit) box.IsVisible = false;
    }
    void Commit() { if (desk.renaming != doc) return; var n = (box.Text ?? "").Trim(); if (n != "") doc.name = n; desk.renaming = null; desk.Tell(); }
    protected override void OnPointerPressed(PointerPressedEventArgs e)
    {
        base.OnPointerPressed(e); if (box.IsVisible) return; e.Handled = true; desk.Pick(doc); Focus();
        if (!e.GetCurrentPoint(this).Properties.IsLeftButtonPressed) return; if (e.ClickCount == 2) { desk.Open(doc); return; }
        held = true; from = e.GetPosition((Visual)Parent); ox = doc.x; oy = doc.y; e.Pointer.Capture(this);
    }
    protected override void OnPointerMoved(PointerEventArgs e)
    {
        base.OnPointerMoved(e); if (!held) return; var d = e.GetPosition((Visual)Parent) - from; if (M.hypot(d.X, d.Y) <= 3) return;
        doc.x = Math.Clamp(ox + d.X, 30, 850); doc.y = Math.Clamp(oy + d.Y, 85, 840); Move(this, doc.x, doc.y + 18);
    }
    protected override void OnPointerReleased(PointerReleasedEventArgs e) { base.OnPointerReleased(e); held = false; }

    ContextMenu Menu()
    {
        MenuItem I(object t, Action a, params object[] sub) { var i = new MenuItem { Header = t, IsEnabled = a != null || sub.Length > 0, ItemsSource = sub.Length > 0 ? sub : null }; if (a != null) i.Click += (_, _) => a(); return i; }
        var m = new ContextMenu(); var dots = new StackPanel { Orientation = Layout.Orientation.Horizontal, Spacing = 6 };
        for (int n = 0; n < 7; n++) { int i = n; dots.Children.Add(new Pill(new Ellipse { Width = 13, Height = 13, Fill = Ui.Hex(Desk.Colours[i]), Stroke = doc.tag == i ? Brushes.Black : null, StrokeThickness = 2 }, () => { doc.tag = doc.tag == i ? -1 : i; m.Close(); desk.Tell(); }, 17, 2, 1, Brushes.Transparent).Name(Desk.Tags[i])); }
        m.ItemsSource = new object[] { I("Open", () => desk.Open(doc)), I("Open With", null, I("Text Editor (default)", () => desk.Open(doc)), new Separator(), I("Other…", null)), new Separator(), I("Move to Trash", () => desk.Trash(doc)), new Separator(),
            I("Get Info", () => desk.Open(doc, true)), I("Rename", () => { desk.renaming = doc; desk.Tell(); }), I($"Compress “{doc.name}”", null), I("Duplicate", () => desk.Duplicate(doc)), I("Make Alias", null), I("Quick Look", () => desk.Open(doc)), new Separator(),
            I("Copy", () => TopLevel.GetTopLevel(this)?.Clipboard?.SetTextAsync(doc.text)), I("Share…", null), new Separator(), new MenuItem { Header = dots, StaysOpenOnClick = true }, I("Tags…", null) }; return m;
    }
}

/// A sheet of paper with a folded corner.
sealed class Sheet : Control
{
    static readonly Geometry Paper = Geometry.Parse("M0,2 Q0,0 2,0 L29,0 L40,11 L40,48 Q40,50 38,50 L2,50 Q0,50 0,48 Z"), Fold = Geometry.Parse("M29,0 L29,10 L30,11 L40,11 Z");
    static readonly IBrush Grey = Ui.Hex("CCCCCC"); static readonly FormattedText Txt = new("TXT", System.Globalization.CultureInfo.InvariantCulture, FlowDirection.LeftToRight, new Typeface(Ui.Text("", 1).FontFamily), 8, Ui.Hex("808080"));
    public override void Render(DrawingContext c)
    {
        using var _ = c.PushTransform(Matrix.CreateScale(0.95, 0.95) * Matrix.CreateTranslation(5, 5)); using (c.PushTransform(Matrix.CreateTranslation(0, 1))) c.DrawGeometry(Ui.Black(0.07), new Pen(Ui.Black(0.05), 2), Paper);
        c.DrawGeometry(Brushes.White, new Pen(Ui.Hex("D1D1D1"), 0.7), Paper); c.DrawGeometry(Ui.Hex("E6E6E6"), null, Fold); int i = 0; foreach (int w in new[] { 17, 25, 25, 20 }) c.FillRectangle(Grey, new Rect(7, 15 + i++ * 4.6, w, 1.4)); c.DrawText(Txt, new Point(20 - Txt.Width / 2, 41 - Txt.Height / 2));
    }
}

sealed class PaneView : Border
{
    readonly Desk desk; readonly Pane p; readonly TextBlock title; readonly StackPanel rows; readonly TextBox box; Point from; double ox, oy; bool held;
    public PaneView(Desk k, Pane pane)
    {
        desk = k; p = pane; Width = p.info ? 245 : 257; Height = p.info ? 122 : 168; CornerRadius = new CornerRadius(7); Background = p.info ? Ui.Card : Brushes.White; BorderBrush = Ui.Black(0.14); BorderThickness = new Thickness(0.7); BoxShadow = BoxShadows.Parse("0 9 24 0 #38000000");
        title = Ui.Text("", 10, 700, Ui.Hex("404040")); title.HorizontalAlignment = Layout.HorizontalAlignment.Center; title.VerticalAlignment = Layout.VerticalAlignment.Center; title.MaxWidth = 150; title.TextTrimming = TextTrimming.CharacterEllipsis;
        Ellipse Light(string c) => new Ellipse { Width = 10, Height = 10, Fill = Ui.Hex(c) }; var close = new Pill(Light("F25056"), () => { desk.panes.Remove(p); desk.Tell(); }, 10, 0, 1, Brushes.Transparent, Brushes.Transparent).Name("Close");
        var bar = new Border { Height = 22, CornerRadius = new CornerRadius(7, 7, 0, 0), Background = Ui.Hex("F0F0F0"), BorderBrush = Ui.Black(0.1), BorderThickness = new Thickness(0, 0, 0, 0.7), Child = new Panel { Children = { title, new StackPanel { Orientation = Layout.Orientation.Horizontal, Spacing = 6, Margin = new Thickness(8, 0), VerticalAlignment = Layout.VerticalAlignment.Center, Children = { close, Light("F6BE3F"), Light("3DD04A") } } } } };
        bar.PointerPressed += (_, e) => { held = true; from = e.GetPosition((Visual)Parent); ox = p.x; oy = p.y; e.Pointer.Capture(bar); }; bar.PointerReleased += (_, _) => held = false;
        bar.PointerMoved += (_, e) => { if (!held) return; var d = e.GetPosition((Visual)Parent) - from; p.x = Math.Clamp(ox + d.X, 20, 860); p.y = Math.Clamp(oy + d.Y, 140, 900); Board.Move(this, p.x, p.y); };
        Control body; if (p.info) body = rows = new StackPanel { Spacing = 4, Margin = new Thickness(12, 10) };
        else { body = box = new TextBox { Text = p.doc.text, AcceptsReturn = true, FontSize = 10.5, LineHeight = 15, Background = Brushes.Transparent, BorderThickness = new Thickness(0), Padding = new Thickness(8, 7), MinHeight = 0, TextWrapping = TextWrapping.Wrap }; box.Resources["TextControlBorderThemeThicknessFocused"] = new Thickness(0); box.Resources["TextControlBackgroundFocused"] = box.Resources["TextControlBackgroundPointerOver"] = Brushes.Transparent; box.TextChanged += (_, _) => { if (p.doc.text == box.Text) return; p.doc.text = box.Text ?? ""; desk.Tell(); }; }
        DockPanel.SetDock(bar, Dock.Top); Child = new DockPanel { Children = { bar, body } };
    }
    public void Refresh()
    {
        var d = p.doc; title.Text = p.info ? d.name + " Info" : d.name; if (box != null && box.Text != d.text) box.Text = d.text; if (rows == null) return;
        int n = Encoding.UTF8.GetByteCount(d.text); rows.Children.Clear();
        foreach (var (a, b) in new[] { ("Kind", "Plain Text Document"), ("Size", $"{n} bytes ({Math.Max(1, (n + 4095) / 4096) * 4} KB on disk)"), ("Where", "Home · cat · Desktop"), ("Created", DateTime.Now.ToString("dddd, MMMM d, yyyy")), ("Tags", d.tag < 0 ? "None" : Desk.Tags[d.tag]) })
        { var l = Ui.Text(a + ":", 9.3, 700); l.Width = 48; l.TextAlignment = TextAlignment.Right; rows.Children.Add(new StackPanel { Orientation = Layout.Orientation.Horizontal, Spacing = 5, Children = { l, Ui.Text(b, 9.3) } }); }
    }
}
