using System;
using System.Collections.Generic;
using System.Linq;
using Avalonia;
using Avalonia.Controls;
using Avalonia.Controls.Shapes;
using Avalonia.Input;
using Avalonia.Interactivity;
using Avalonia.Media;
using Avalonia.Threading;
using Layout = Avalonia.Layout;

/// One screen of the window. Everything is laid out for 880 x 880 and stretched to the real window.
abstract class Screen : Board
{
    protected readonly App app; protected Model model => app.model; protected Overlay overlay => app.overlay;
    protected Screen(App a) { app = a; Width = Height = 880; }
    /// The style, the list of styles or a setting changed.
    public virtual void Styled() { }
    /// The live cat did something else.
    public virtual void Lived() { }
}

sealed class MainWindow : Window
{
    readonly App app; readonly Board board = new() { Width = 880, Height = 880 }; readonly Pill[] tabs; readonly Image logo = new(); public Screen page; public readonly Desk desk = new();
    public MainWindow(App a)
    {
        app = a; Title = "Cat Cursor"; Background = Ui.Page; MinWidth = MinHeight = 600; WindowStartupLocation = WindowStartupLocation.CenterScreen; var room = Screens.Primary is { } s ? s.WorkingArea.Size.ToSize(s.Scaling) : new Size(880, 920); Width = Height = Math.Clamp(Math.Min(room.Width, room.Height - 40), 600, 880);
        board.Put(logo, 35, 28.5, 30, 30); board.Put(Ui.Text("Cat cursor", 16.5, 700), 58, 28.5, anchor: 0);
        tabs = new[] { "Playground", "Sprite sheet", "Mechanism", "Customize" }.Select((t, i) => new Pill(t, () => Go(i), 32, 12.5, 13, Brushes.Transparent, Ui.Black(0.05), Ui.Card)).ToArray(); var row = new StackPanel { Orientation = Layout.Orientation.Horizontal }; row.Children.AddRange(tabs);
        board.Put(new Border { CornerRadius = new CornerRadius(18.5), Padding = new Thickness(2.5), Background = Ui.Rail, Child = row }, 867, 28.5, anchor: 1); foreach (var c in board.Children) c.ZIndex = 1;
        if (OperatingSystem.IsLinux() && Environment.GetEnvironmentVariable("XDG_SESSION_TYPE") == "wayland")
        {
            var t = Ui.Text("This is a Wayland session, where programs may not see the pointer outside their own windows, so the cat will often stand still. For the full cat, sign out and choose “Ubuntu on Xorg” with the gear on the sign-in screen, if your version has it.", 12); t.TextWrapping = TextWrapping.Wrap; t.Width = 800;
            board.Put(new Border { Background = Ui.Gold, CornerRadius = new CornerRadius(10), Padding = new Thickness(14, 9), Child = t, ZIndex = 2 }, 440, 82);
        }
        Content = new Viewbox { Child = board }; app.model.Changed += Refresh; app.model.Toggled += Refresh; app.overlay.Changed += Lived; Closed += (_, _) => { app.model.Changed -= Refresh; app.model.Toggled -= Refresh; app.overlay.Changed -= Lived; }; Go(app.tab); logo.Logo(app.model.Current);
        KeyDown += (_, e) => { if (e.Key == Key.W && e.KeyModifiers == KeyModifiers.Control) Close(); };
    }
    public void Go(int i)
    {
        app.tab = i; for (int n = 0; n < tabs.Length; n++) tabs[n].On = n == i; if (page != null) board.Children.Remove(page);
        page = i switch { 1 => new SpriteSheet(app), 2 => new Mechanism(app), 3 => new Studio(app), _ => new Playground(app, desk) }; board.Put(page, 440, 440, 880, 880); page.Styled(); page.Lived();
    }
    public void Refresh() { logo.Logo(app.model.Current); page.Styled(); page.Lived(); }
    void Lived() => Dispatcher.UIThread.Post(() => page.Lived());
}

/// Plays one move frame by frame.
sealed class Player
{
    Act now; double at; public int frame; public bool playing = true, bones; public double speed = 1; public float heading = Clip.Facing; public readonly Animator anim = new() { loudness = Clip.Quiet }; public event Action Moved;
    public Player(Act a) => now = a;
    public Act act { get => now; set { if (now == value) return; now = value; at = 0; Set(0); } }
    public int Moment => (int)(at * Clip.Fine + 0.001);
    void Set(int n) { if (n == frame) return; frame = n; Moved?.Invoke(); }
    public void Show(int n) { playing = false; int c = now.Frames(); at = (n % c + c) % c; Set((int)at); }
    public void Tick(double dt) { int c = now.Frames(); if (playing) { at = (at + dt * speed * c / now.Seconds()) % c; Set((int)at); } anim.heading = heading; anim.cel = Clip.Of(now, heading).At(at); }
}
sealed class Reel : LiveView
{
    public readonly Player player; readonly Model model; (Act, int, float, bool, Style, Size, double) drawn; public Reel(Model m, Player p) { model = m; player = p; }
    protected override void Step(double dt)
    {
        player.Tick(dt); var now = (player.act, player.Moment, player.heading, player.bones, model.Current, Bounds.Size, TopLevel.GetTopLevel(this).Bounds.Width);
        if (now != drawn) { drawn = now; Redraw(); }        // paused or slowed down: the same picture need not be drawn again
    }
    protected override void Paint(Surface s, float scale) => Still.Live(s, player.anim, model.Current, scale, bones: player.bones);
}

/// The disc under "Load" fills up like a clock while the cat waits.
sealed class Pie : Moving
{
    double part = 1; public void Start(double secs) { part = 0; this.secs = secs; } double secs = 1;
    protected override void Step(double dt) { if (part >= 1) return; part = Math.Min(1, part + dt / secs); InvalidateVisual(); }
    public override void Render(DrawingContext c)
    {
        var r = new Rect(Bounds.Size); if (part >= 1) { c.DrawEllipse(Ui.Gold, null, r); return; }
        c.DrawEllipse(Ui.Rail, null, r); var g = new StreamGeometry(); using (var o = g.Open()) { Point P(double a) => new(r.Width / 2 * (1 + Math.Sin(a)), r.Height / 2 * (1 - Math.Cos(a))); o.BeginFigure(r.Center, true); o.LineTo(P(0)); o.ArcTo(P(part * 2 * Math.PI), new Size(r.Width / 2, r.Height / 2), 0, part > 0.5, SweepDirection.Clockwise); o.EndFigure(true); } c.DrawGeometry(Ui.Gold, null, g);
    }
}

sealed class Playground : Screen
{
    static readonly (string name, Act act, int frame)[] Cells = { ("Move", Act.walk, 4), ("Left click", Act.leftPaw, 4), ("Right click", Act.rightPaw, 4), ("Middle click", Act.bothPaws, 5), ("Drag yarn", Act.drag, 3), ("Load", Act.loading, 3), ("Scroll", Act.roll, 1), ("Volume", Act.meow, 9), ("Shake gently", Act.purr, 1), ("Shake hard", Act.fall, 27), ("Rest", Act.sleep, 10) };
    static int Cell(Act a) => a switch { Act.idle or Act.walk or Act.run or Act.stretch or Act.wake => 0, Act.sit or Act.lie or Act.sleep => 10, _ => Array.FindIndex(Cells, c => c.act == a) };
    static Point Spot(int i) => new(80 + 143.6 * (i % 6), i < 6 ? 698 : 797);

    readonly Desk desk; readonly Image[] stills = new Image[12]; readonly TextBlock[] names = new TextBlock[12]; readonly Ellipse disc; readonly Pie pie; readonly Reel reel; readonly Player player = new(Act.walk); readonly Control ball; readonly Border volume, level; readonly Path speaker, mute; readonly Pill turnOn; readonly Badge badge = new(); Act? last; int on = -1; TopLevel top;
    public Playground(App a, Desk d) : base(a)
    {
        desk = d; Background = Ui.Page; PointerPressed += (_, _) => desk.Done(); disc = Put(new Ellipse { Fill = Ui.Gold }, 0, 0, 71, 24); pie = Put(new Pie(), Spot(5).X, Spot(5).Y - 3, 71, 24);
        for (int n = 0; n < 12; n++)
        {
            int i = n; var p = Spot(i); stills[i] = Feet(new Image(), p.X, p.Y, 0.5); names[i] = Put(Ui.Text(i < 11 ? Cells[i].name : "", 11.5, 500, Ui.Ink), p.X, p.Y + 20);
            var spot = Put(new Spot(i < 11 ? Cells[i].name : "Next cat", () => { if (i == 11) model.Select(model.Current.NextCat.id); else Do(Cells[i].act); }), p.X, p.Y - 18, 120, 92); if (i < 11) ToolTip.SetTip(spot, "Show what the cat does");
        }
        reel = Feet(new Reel(model, player), 0, 0, 0.5);
        ball = Put(new Ball(() => { if (model.set.enabled) overlay.TakeYarn(); }), 650, 480, 64, 64); ToolTip.SetTip(ball, "Drag the yarn. Right-click it on the desktop to put it back.");
        speaker = Ui.Solid("M0,5 H3 L7.5,1 V14 L3,10 H0 Z M10,4.5 Q12,7.5 10,10.5 M10,3.7 Q13.4,7.5 10,11.3"); mute = Ui.Line("M0,5 H3 L7.5,1 V14 L3,10 H0 Z M10.5,5.5 L14.5,9.5 M14.5,5.5 L10.5,9.5", 1.4); foreach (var p in new[] { speaker, mute }) { p.HorizontalAlignment = Layout.HorizontalAlignment.Center; p.VerticalAlignment = Layout.VerticalAlignment.Bottom; p.Margin = new Thickness(0, 0, 0, 11); }
        level = new Border { Background = Ui.Gold, VerticalAlignment = Layout.VerticalAlignment.Bottom }; volume = Put(new Border { CornerRadius = new CornerRadius(19), ClipToBounds = true, Background = Ui.Card, Child = new Panel { Children = { level, speaker, mute } } }, 62, 367, 38, 280);
        Put(new DeskView(desk), 440, 440, 880, 880); turnOn = Put(new Pill("Turn the cat on", () => model.Toggle(true)) { On = true }, 440, 340); Put(badge, -99, -99, 44, 47); Lived();
    }
    void Do(Act a) { desk.Done(); if (a == Act.walk || !model.set.enabled) return; if (a == Act.drag) overlay.TossYarn(); else overlay.Demo(a); }

    public override void Styled()
    {
        for (int i = 0; i < 11; i++) stills[i].Frame(model.Current, Cells[i].act, Cells[i].frame, 0.5f); var next = model.Current.NextCat; stills[11].Frame(next, Act.idle, 0, 0.5f); names[11].Text = next.name;
    }
    public override void Lived()
    {
        var a = overlay.Doing; int now = model.set.enabled ? Cell(a) : -1; turnOn.IsVisible = badge.IsVisible = true; turnOn.IsVisible = now < 0; badge.IsVisible = now >= 0; ball.IsVisible = !overlay.HasYarn;
        if (now != on)
        {
            if (on >= 0) { stills[on].IsVisible = true; names[on].Weigh(500).Foreground = Ui.Ink; } on = now; disc.IsVisible = now >= 0 && now != 5; pie.IsVisible = now == 5; reel.IsVisible = now >= 0;
            if (now >= 0) { var p = Spot(now); stills[now].IsVisible = false; names[now].Weigh(700).Foreground = Brushes.Black; Move(disc, p.X, p.Y - 3); Move(reel, p.X, p.Y - 26); }
        }
        if (a != last) { last = a; player.act = a is Act.idle or Act.run ? Act.walk : a; player.heading = a == Act.fall ? global::Clip.Flat : global::Clip.Facing; if (a == Act.loading) pie.Start(Overlay.LoadTime); }
        volume.IsVisible = overlay.Loud != null; if (overlay.Loud is float v) { level.Height = 280 * v; speaker.IsVisible = v > 0; mute.IsVisible = v == 0; volume.Name($"Volume {v * 100:0} percent"); }
    }

    // The small mouse beside the pointer, also while something else holds the pointer
    void Point(object o, PointerEventArgs e) { var p = e.GetPosition(this); badge.Set(e.GetCurrentPoint(this).Properties); Move(badge, p.X + 60, p.Y + 62); }
    protected override void OnAttachedToVisualTree(VisualTreeAttachmentEventArgs e) { base.OnAttachedToVisualTree(e); top = TopLevel.GetTopLevel(this); foreach (var ev in new RoutedEvent[] { PointerMovedEvent, PointerPressedEvent, PointerReleasedEvent }) top.AddHandler(ev, (EventHandler<PointerEventArgs>)Point, RoutingStrategies.Tunnel, true); top.PointerExited += Out; }
    protected override void OnDetachedFromVisualTree(VisualTreeAttachmentEventArgs e) { base.OnDetachedFromVisualTree(e); foreach (var ev in new RoutedEvent[] { PointerMovedEvent, PointerPressedEvent, PointerReleasedEvent }) top.RemoveHandler(ev, (EventHandler<PointerEventArgs>)Point); top.PointerExited -= Out; }
    void Out(object o, PointerEventArgs e) => Move(badge, -99, -99);
}

/// The yarn while it is at home. Picking it up hands it to the overlay, so it can be thrown anywhere.
sealed class Ball : Panel
{
    readonly Action grab;
    public Ball(Action grab) { this.grab = grab; Background = Brushes.Transparent; Cursor = new Cursor(StandardCursorType.Hand); using var s = new Surface(192, 192); Yarn.Draw(s, 3, 0); Children.Add(new Image { Source = Ui.Picture(s.Image()) }); this.Name("Ball of yarn"); }
    protected override void OnPointerPressed(PointerPressedEventArgs e) { base.OnPointerPressed(e); if (e.GetCurrentPoint(this).Properties.IsLeftButtonPressed) { e.Handled = true; grab(); } }
}

/// Shows which mouse button is down.
sealed class Badge : Control
{
    bool l, m, r; static readonly IBrush Grey = Ui.Hex("757575"), Green = Ui.Hex("3FD07A"); public Badge() { IsHitTestVisible = false; ZIndex = 9; }
    public void Set(PointerPointProperties p) { if ((l, m, r) == (p.IsLeftButtonPressed, p.IsMiddleButtonPressed, p.IsRightButtonPressed)) return; (l, m, r) = (p.IsLeftButtonPressed, p.IsMiddleButtonPressed, p.IsRightButtonPressed); InvalidateVisual(); }
    public override void Render(DrawingContext c)
    {
        c.DrawRectangle(Grey, null, new Rect(0, 0, 44, 47), 20, 20); var body = new RoundedRect(new Rect(12, 10, 20, 27), 9.5); using (c.PushClip(body)) { if (l) c.FillRectangle(Green, new Rect(12, 10, 10, 13)); if (r) c.FillRectangle(Green, new Rect(22, 10, 10, 13)); }
        c.DrawRectangle(null, new Pen(Brushes.White, 2), body); var pen = new Pen(Brushes.White, 1.6); c.DrawRectangle(m ? Green : null, pen, new RoundedRect(new Rect(19.5, 13, 5, 8.5), 2.5)); c.DrawLine(pen, new Point(22, 10), new Point(22, 13));
    }
}

/// The gold discs under whichever picture of each move is being played right now.
sealed class Discs : Moving
{
    readonly (Act act, Point[] at)[] rows; readonly double scale; readonly int[] now; double clock; public Discs(double scale, params (Act, Point[])[] rows) { this.scale = scale; this.rows = rows; now = new int[rows.Length]; }
    protected override void Step(double dt) { clock += dt; bool moved = false; for (int i = 0; i < rows.Length; i++) { double s = rows[i].act.Seconds(); int n = rows[i].at.Length, k = (int)(clock / s % 1 * n); if (k != now[i]) { now[i] = k; moved = true; } } if (moved) InvalidateVisual(); }
    public override void Render(DrawingContext c) { for (int i = 0; i < rows.Length; i++) c.DrawEllipse(Ui.Gold, null, rows[i].at[now[i]], 31 * scale, 10.5 * scale); }
}

sealed class SpriteSheet : Screen
{
    readonly List<(Image i, Act a, int n, float s)> pictures = new();
    public SpriteSheet(App a) : base(a) => All();
    void Picture(Act a, int n, double x, double y, float s) => pictures.Add((Feet(new Image(), x, y, s), a, n, s));
    void All()
    {
        Children.Clear(); pictures.Clear(); double X(int i) => i % 2 == 0 ? 18 : 440; double Y(int i) => 59 + 101.5 * (i / 2); var over = Put(new Border { Background = Ui.Rail, IsVisible = false }, 0, 0, 422, 100);
        Put(new Discs(0.86, Reels.Reel.Select((a, i) => (a, Enumerable.Range(0, 4).Select(n => new Point(X(i) + 47 + 106 * n, Y(i) + 77)).ToArray())).ToArray()), 440, 440, 880, 880);
        for (int k = 0; k < Reels.Reel.Length; k++)
        {
            int i = k; var a = Reels.Reel[i]; double x = X(i), y = Y(i); Put(Ui.Text(a.Label(), 11.5, 700), x + 11, y + 3, anchor: 0); for (int n = 0; n < 4; n++) Picture(a, n * a.Frames() / 4 + a.Frames() / 8, x + 47 + 106 * n, y + 81, 0.53f);
            var b = Put(new Spot(a.Label(), () => One(a)), x + 211, y + 48, 422, 100); b.PointerEntered += (_, _) => { Move(over, x + 211, y + 48); over.IsVisible = true; }; b.PointerExited += (_, _) => over.IsVisible = false;
        }
        Styled();
    }
    void One(Act a)
    {
        Children.Clear(); pictures.Clear(); Put(Ui.Text(a.Label(), 16.5, 700), 18, 74, anchor: 0); Put(new Pill("All animations", All, 38, 15.2, 12.5), 867, 74, anchor: 1); var at = Enumerable.Range(0, 16).Select(n => new Point(118 + 213 * (n % 4), 260 + 191 * (n / 4))).ToArray();
        Put(new Discs(1.38, (a, at.Select(p => p - new Point(0, 6)).ToArray())), 440, 440, 880, 880); for (int n = 0; n < 16; n++) Picture(a, n * a.Frames() / 16, at[n].X, at[n].Y, 0.86f); Styled();
    }
    public override void Styled() { foreach (var (i, a, n, s) in pictures) i.Frame(model.Current, a, n, s); }
}

sealed class Mechanism : Screen
{
    static readonly Act[][] Rows = { new[] { Act.idle, Act.walk, Act.run, Act.sit, Act.loading, Act.lie, Act.sleep }, new[] { Act.wake, Act.leftPaw, Act.rightPaw, Act.bothPaws }, new[] { Act.fall, Act.purr, Act.stretch, Act.meow, Act.roll } };
    static readonly (int x, int y, string name)[] Ways = { (-1, -1, "Face away left"), (0, -1, "Face away"), (1, -1, "Face away right"), (-1, 0, "Face left"), (1, 0, "Face right"), (-1, 1, "Face front left"), (0, 1, "Face front"), (1, 1, "Face front right") };
    readonly Player player = new(Act.walk); readonly List<(Pill b, Func<bool> on)> buttons = new(); readonly List<(Ellipse e, float a)> marks = new(); readonly Pill play, bones; readonly TextBlock label; readonly FrameSlider slider; readonly Path go = Ui.Solid("M0,0 L13,8 L0,16 Z"), pause = Ui.Solid("M0,0 H4 V15 H0 Z M8,0 H12 V15 H8 Z");
    public Mechanism(App a) : base(a)
    {
        Pill B(object c, string name, Action f, Func<bool> on, double pad = 20) { var b = new Pill(c, () => { f(); Paint(); }, 50, pad).Name(name); if (on != null) buttons.Add((b, on)); return b; }
        Put(new Ellipse { Fill = Ui.Hex("DFDFDD") }, 440, 367, 337, 123); for (int i = 0; i < 8; i++) { float q = i * M.PI / 4; marks.Add((Put(new Ellipse(), 440 + 151.7 * M.cos(q), 367 - 56.5 * M.sin(q), 7, 2.8), q)); }
        Feet(new Reel(model, player), 440, 367, 2.15); var rows = new StackPanel { Spacing = 8.4 }; Put(rows, 440, 560.5, 616);
        foreach (var r in Rows) { var j = new Justified(); foreach (var act in r) j.Children.Add(B(act.Label(), act.Label(), () => { player.act = act; player.playing = true; model.Sound(act); }, () => player.act == act)); rows.Children.Add(j); }
        Put(new Ellipse { Fill = Ui.Hex("B8B8B8") }, 214, 749, 9.5, 9.5);
        foreach (var (x, y, name) in Ways) { float q = MathF.Atan2(-y, x); var arrow = Ui.Line("M-6,0 H6 M1,-5 L6,0 L1,5", 2); arrow.Width = 14; arrow.Height = 14; arrow.Data = Geometry.Parse("M1,7 H13 M8,2 L13,7 L8,12"); arrow.RenderTransform = new RotateTransform(Math.Atan2(y, x) * 180 / Math.PI); Put(B(arrow, name, () => player.heading = q, () => M.abs(M.wrapAngle(q - player.heading)) < 0.1f, 0), 214 + 57 * x, 749 + 57 * y, 50, 50); }
        Put(B(Ui.Line("M7,0 L0,7 L7,14"), "Previous frame", () => player.Show(player.frame - 1), null, 0), 351, 693.5, 54.5, 50); play = Put(B(new Panel { Children = { go, pause } }, "Play or pause", () => player.playing = !player.playing, null, 0), 413, 693.5, 54.5, 50); Put(B(Ui.Line("M0,0 L7,7 L0,14"), "Next frame", () => player.Show(player.frame + 1), null, 0), 474.5, 693.5, 54.5, 50);
        label = Put(Ui.Text("", 16.5, 400, Ui.Ink), 517, 693.5, anchor: 0); slider = Put(new FrameSlider(player), 536, 747, 424, 30); double left = 324; foreach (var (v, t, w) in new[] { (0.25, "0.25x", 75), (0.5, "0.5x", 65), (1, "1x", 49) }) { Put(B(t, t + " speed", () => player.speed = v, () => player.speed == v, 0), left, 804, w, 50, 0); left += w + 7; }
        bones = Put(B("Show bones", "Show bones", () => player.bones = !player.bones, () => player.bones, 16.5), 748, 804, anchor: 1); player.Moved += Moved; Paint();
    }
    void Moved() { label.Text = $"Frame {player.frame + 1} of {player.act.Frames()}"; slider.InvalidateVisual(); if (go.IsVisible == player.playing) { go.IsVisible = !player.playing; pause.IsVisible = player.playing; } }
    void Paint()
    {
        foreach (var (b, on) in buttons) b.On = on(); go.IsVisible = !player.playing; pause.IsVisible = player.playing; Moved();
        foreach (var (e, a) in marks) { bool on = M.abs(M.wrapAngle(a - player.heading)) < 0.1f; e.Fill = on ? Ui.Gold : Ui.Hex("B8B8B8"); e.Width = on ? 15.5 : 7; e.Height = on ? 5.6 : 2.8; }
    }
    public override void Styled() => bones.IsEnabled = model.Current.animal != Animal.picture;
}

sealed class FrameSlider : Control
{
    const double R = 13; readonly Player player; static readonly IBrush Line = Ui.Hex("CFCFCE"); public FrameSlider(Player p) { player = p; Focusable = true; Cursor = new Cursor(StandardCursorType.Hand); this.Name("Frame"); }
    public override void Render(DrawingContext c)
    {
        c.FillRectangle(Brushes.Transparent, new Rect(Bounds.Size)); double m = Bounds.Height / 2, x = R + (Bounds.Width - 2 * R) * player.frame / Math.Max(1, player.act.Frames() - 1); c.DrawRectangle(Line, null, new Rect(0, m - 3.25, Bounds.Width, 6.5), 3.25, 3.25); c.DrawEllipse(Ui.Card, null, new Point(x, m), R, R); c.DrawEllipse(Brushes.Black, null, new Point(x, m), 9.5, 9.5);
    }
    void To(PointerEventArgs e) => player.Show((int)Math.Round(Math.Clamp((e.GetPosition(this).X - R) / (Bounds.Width - 2 * R), 0, 1) * (player.act.Frames() - 1)));
    protected override void OnPointerPressed(PointerPressedEventArgs e) { base.OnPointerPressed(e); e.Pointer.Capture(this); Focus(); To(e); }
    protected override void OnPointerMoved(PointerEventArgs e) { base.OnPointerMoved(e); if (e.Pointer.Captured == this) To(e); }
    protected override void OnKeyDown(KeyEventArgs e) { base.OnKeyDown(e); if (e.Key is Key.Left or Key.Right) { player.Show(player.frame + (e.Key == Key.Right ? 1 : -1)); e.Handled = true; } }
}
