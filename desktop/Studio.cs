using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using Avalonia;
using Avalonia.Controls;
using Avalonia.Controls.Primitives;
using Avalonia.Controls.Shapes;
using Avalonia.Input;
using Avalonia.Media;
using Avalonia.Platform.Storage;
using Avalonia.Threading;
using SkiaSharp;
using Layout = Avalonia.Layout;

/// The big preview. Drag it to turn the character.
sealed class Stage : LiveView
{
    public readonly Animator anim = new(); readonly Powers powers = new(); readonly Model model; public Act act = Act.idle; public bool bones; Act? cue; double drag; bool held;
    public Stage(Model m) { model = m; IsHitTestVisible = true; Cursor = new Cursor(StandardCursorType.SizeWestEast); }
    public void Play(Act a) { act = a; cue = a; anim.play(a, true); }
    protected override void Step(double dt)
    {
        dt = dt == 0 ? 1 / 60.0 : dt; anim.gait = act == Act.run ? 2.7f : 1.5f; if (anim.finished) anim.play(act, true); anim.step((float)dt);
        // The preview runs on the spot, so its trail is carried backwards instead. Canvas units here; Paint scales them.
        double h = anim.heading, v = anim.act == Act.run ? 420 : 0; powers.Step(dt, model.Current, new P2(120, 58), 1, anim.act, cue, new P2(120 + Math.Cos(h) * 33, 58 + Math.Sin(h) * 14), new P2(-Math.Cos(h) * v, -Math.Sin(h) * v * 0.42)); cue = null; if (Ready(dt)) Redraw();
    }
    protected override void Paint(Surface s, float scale)
    {
        Still.Live(s, anim, model.Current, scale, bones: bones); if (powers.Empty) return;
        using var behind = new SKPaint { BlendMode = SKBlendMode.DstOver }; s.g.ResetMatrix(); s.g.SaveLayer(behind); Effects.Setup(s.g, s.h, scale); Powers.Draw(s.g, powers.Sparks(model.Current, 1)); s.g.Restore();
    }
    protected override void OnPointerPressed(PointerPressedEventArgs e) { base.OnPointerPressed(e); held = true; drag = e.GetPosition(this).X; e.Pointer.Capture(this); }
    protected override void OnPointerMoved(PointerEventArgs e) { base.OnPointerMoved(e); if (!held) return; double x = e.GetPosition(this).X; anim.heading = M.wrapAngle(anim.heading + (float)(x - drag) * 0.014f); drag = x; }
    protected override void OnPointerReleased(PointerReleasedEventArgs e) { base.OnPointerReleased(e); held = false; }
}

/// Rows that wrap, each one centred.
sealed class Flow : Panel
{
    const double Gap = 6;
    double Place(double w, bool move)
    {
        double y = 0; for (int i = 0; i < Children.Count;)
        {
            int n = i; double x = 0, h = 0; while (n < Children.Count && (n == i || x + Children[n].DesiredSize.Width <= w)) { x += Children[n].DesiredSize.Width + Gap; h = Math.Max(h, Children[n].DesiredSize.Height); n++; }
            double at = (w - x + Gap) / 2; for (; i < n; i++) { var z = Children[i].DesiredSize; if (move) Children[i].Arrange(new Rect(new Point(at, y), z)); at += z.Width + Gap; } y += h + Gap;
        }
        return y - Gap;
    }
    protected override Size MeasureOverride(Size a) { foreach (var c in Children) c.Measure(Size.Infinity); return new Size(a.Width, Place(a.Width, false)); }
    protected override Size ArrangeOverride(Size f) { Place(f.Width, true); return f; }
}

sealed class Studio : Screen
{
    readonly Stage stage; readonly Pill bones, delete; readonly List<(Act a, Pill b)> moves = new(); readonly Pill[] tabs; readonly ContentControl side = new(); readonly ToggleSwitch power; readonly StackPanel gallery = new() { Orientation = Layout.Orientation.Horizontal, Spacing = 8, Margin = new Thickness(20, 0) }; readonly ScrollViewer strip; string listed, chosen; readonly Dictionary<string, (Border back, TextBlock name, Image pic)> cards = new(); Form form;
    static Pill Small(string t, Action a) => new(t, a, 28, 12, 12, null, Brushes.White);
    public Studio(App a) : base(a)
    {
        Background = Ui.Page; power = Put(new ToggleSwitch { OnContent = "On", OffContent = "Off", FontSize = 13, MinWidth = 0 }.Name("Cat cursor"), 860, 74, anchor: 1); power.IsCheckedChanged += (_, _) => model.Toggle(power.IsChecked == true);
        Put(new Ellipse { Fill = Ui.Black(0.055) }, 281, 333, 300, 126); stage = Put(new Stage(model), 281, 239, 436, 400); bones = Small("Show bones", () => bones.On = stage.bones = !stage.bones); Put(bones, 542, 408, anchor: 1); Put(Ui.Text("Drag to turn", 11, 500, Ui.Ink), 440, 408, anchor: 1);
        var flow = new Flow(); foreach (var act in Enum.GetValues<Act>()) { var b = Small(act.Label(), () => { stage.Play(act); model.Sound(act); Moves(); }); moves.Add((act, b)); flow.Children.Add(b); }
        Put(new Border { Child = flow, VerticalAlignment = Layout.VerticalAlignment.Top }, 281, 520, 522, 170);
        tabs = new[] { "Style", "Cursor" }.Select((t, i) => new Pill(t, () => Side(i), 28, 40, 12.5, Brushes.Transparent, Ui.Black(0.05), Ui.Card)).ToArray(); Put(new Border { CornerRadius = new CornerRadius(16), Padding = new Thickness(2), Background = Ui.Rail, Child = new StackPanel { Orientation = Layout.Orientation.Horizontal, Children = { tabs[0], tabs[1] } } }, 710, 110);
        Put(new Border { CornerRadius = new CornerRadius(14), Background = Ui.Card, ClipToBounds = true, Child = new ScrollViewer { Content = side, HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled } }, 710, 393, 300, 520);
        Put(Ui.Text("Styles", 13, 700), 20, 682, anchor: 0); delete = Small("Delete", Delete); Put(new StackPanel { Orientation = Layout.Orientation.Horizontal, Spacing = 8, Children = { Small("Surprise me", () => model.Add(Style.Surprise())), Small("Copy this style", () => model.Duplicate()), delete } }, 860, 682, anchor: 1);
        strip = Put(new ScrollViewer { Content = gallery, HorizontalScrollBarVisibility = ScrollBarVisibility.Auto, VerticalScrollBarVisibility = ScrollBarVisibility.Disabled }, 440, 776, 880, 136); strip.AddHandler(PointerWheelChangedEvent, (_, e) => { strip.Offset += new Vector(-(e.Delta.Y + e.Delta.X) * 90, 0); e.Handled = true; }, Avalonia.Interactivity.RoutingStrategies.Tunnel);
        Side(0); Moves();
    }
    public void Side(int i) { for (int n = 0; n < 2; n++) tabs[n].On = n == i; form = i == 0 ? new StyleForm(model) : new CursorForm(model); side.Content = form; }
    void Moves() { foreach (var (a, b) in moves) b.On = stage.act == a; }
    void Delete()
    {
        var s = model.Current; var f = new Flyout(); f.Content = new StackPanel { Spacing = 10, Children = { Ui.Text($"Delete “{s.name}”? You can't get it back.", 12.5), Small("Delete style", () => { f.Hide(); model.Remove(s); }) } }; f.ShowAt(delete);
    }
    public override void Styled()
    {
        var now = model.Current; power.IsChecked = model.set.enabled; bones.IsEnabled = now.animal != Animal.picture; delete.IsVisible = !now.IsBuiltin; form.Refresh(); var all = model.custom.AsEnumerable().Reverse().Concat(Style.Builtins).ToList(); string ids = string.Join("|", all.Select(s => s.id));
        if (ids != listed)
        {
            listed = ids; gallery.Children.Clear(); cards.Clear();
            foreach (var s in all)
            {
                var name = Ui.Text(s.name, 11); name.Width = 78; name.TextAlignment = TextAlignment.Center; name.TextTrimming = TextTrimming.CharacterEllipsis; var pic = new Image { Width = 78, Height = 72 }; var back = new Border { CornerRadius = new CornerRadius(12), Padding = new Thickness(4, 6), Child = new StackPanel { Spacing = 2, Children = { pic, name } } }; string id = s.id;
                gallery.Children.Add(new Panel { VerticalAlignment = Layout.VerticalAlignment.Top, Children = { back, new Pill(new Panel(), () => model.Select(id), double.NaN, 0, 1, Brushes.Transparent, Ui.Black(0.04), Brushes.Transparent).Name(s.name) } }); cards[id] = (back, name, pic);
            }
        }
        foreach (var s in all) { var c = cards[s.id]; bool on = s.id == now.id; c.back.Background = on ? new SolidColorBrush(Ui.Gold.Color, 0.45) : Ui.Card; c.name.Text = s.name; c.name.Weigh(on ? 700 : 400); c.pic.Portrait(s); }
        if (chosen != now.id) { chosen = now.id; int i = all.FindIndex(s => s.id == chosen); Dispatcher.UIThread.Post(() => strip.Offset = new Vector(Math.Max(0, 20 + i * 94 + 43 - 440), 0), DispatcherPriority.Background); }
    }
}

/// A list of settings. `follow` keeps what is shown in step with the model.
abstract class Form : StackPanel
{
    protected readonly Model model; protected readonly List<Action> follow = new(); bool quiet;
    protected Form(Model m) { model = m; Spacing = 9; Margin = new Thickness(14); }
    protected void Do(Action a) { if (!quiet) a(); }
    public virtual void Refresh() { quiet = true; try { foreach (var f in follow) f(); } finally { quiet = false; } }
    protected static TextBlock Label(string t, double w = double.NaN) { var l = Ui.Text(t, 12.5); l.Width = w; l.VerticalAlignment = Layout.VerticalAlignment.Center; return l; }
    protected T Row<T>(string t, T c, double w = double.NaN, bool right = false) where T : Control
    {
        var d = new DockPanel(); var l = Label(t, w); l.Margin = new Thickness(0, 0, 10, 0); DockPanel.SetDock(l, Dock.Left); if (right) c.HorizontalAlignment = Layout.HorizontalAlignment.Right; c.Name(t); d.Children.Add(l); d.Children.Add(c); Children.Add(d); return c;
    }
    protected void Title(string t) { var l = Ui.Text(t, 12, 700); l.Margin = new Thickness(0, 8, 0, 0); Children.Add(l); }
    protected TextBlock Note(string t) { var l = Ui.Text(t, 11.5, 500, Ui.Ink); l.TextWrapping = TextWrapping.Wrap; Children.Add(l); return l; }
    protected void Break() => Children.Add(new Border { Height = 1, Background = Ui.Black(0.1), Margin = new Thickness(0, 4) });
    protected Slider Slide(string t, double lo, double hi, Func<double> get, Action<double> set, double w = 84)
    {
        var s = Row(t, new Slider { Minimum = lo, Maximum = hi, Value = get(), SmallChange = (hi - lo) / 50, LargeChange = (hi - lo) / 10, Margin = new Thickness(0, -7) }, w); s.ValueChanged += (_, e) => Do(() => set(e.NewValue)); follow.Add(() => s.Value = get()); return s;
    }
    protected CheckBox Check(string t, Func<bool> get, Action<bool> set) { var c = new CheckBox { Content = Label(t), MinHeight = 24, Padding = new Thickness(8, 0, 0, 0) }.Name(t); c.IsCheckedChanged += (_, _) => Do(() => set(c.IsChecked == true)); follow.Add(() => c.IsChecked = get()); Children.Add(c); return c; }
    protected void Choose(string t, string[] names, Func<int> get, Action<int> set) { var c = Row(t, new ComboBox { ItemsSource = names, FontSize = 12.5, MinHeight = 28, Padding = new Thickness(10, 3), MinWidth = 160 }, right: true); c.SelectionChanged += (_, _) => { if (c.SelectedIndex >= 0) Do(() => set(c.SelectedIndex)); }; follow.Add(() => c.SelectedIndex = get()); }
    protected TextBox Write(string t, Func<string> get, Action<string> set, int max) { var b = Row(t, new TextBox { FontSize = 12.5, MinHeight = 28, Padding = new Thickness(8, 4), MaxLength = max });
        b.TextChanged += (_, _) => { if (b.IsKeyboardFocusWithin && b.Text != get()) Do(() => set(b.Text ?? "")); };        // the event arrives late, so only typing counts
        follow.Add(() => { if (b.Text != get()) b.Text = get(); }); return b; }
    protected void Paint(string t, Func<string> get, Action<string> set)
    {
        var c = Row(t, new ColorPicker { IsAlphaEnabled = false, IsAlphaVisible = false, IsAccentColorsVisible = false, IsColorModelVisible = false, Width = 56, Height = 24, MinHeight = 0, Padding = new Thickness(0) }, right: true);
        c.ColorChanged += (_, e) => Do(() => set(Style.Hex(e.NewColor.R, e.NewColor.G, e.NewColor.B))); follow.Add(() => c.Color = Color.Parse("#" + get()));
    }
}

sealed class StyleForm : Form
{
    (Animal, Pattern, Accessory, Power) built = ((Animal)(-1), 0, 0, 0);
    public StyleForm(Model m) : base(m) => Refresh();
    /// The rows depend on a few of the choices. Only when one of those changes are they made again.
    public override void Refresh() { var s = model.Current; var want = (s.animal, s.pattern, s.accessory, s.hero); if (want != built) { built = want; follow.Clear(); Children.Clear(); Build(s); } base.Refresh(); }
    void Build(Style s)
    {
        void Colour(string t, Func<Style, string> get, Action<Style, string> set) => Paint(t, () => get(model.Current), v => model.Edit(x => set(x, v)));
        void Size(string t, double lo, double hi, Func<Style, float> get, Action<Style, float> set) => Slide(t, lo, hi, () => get(model.Current), v => model.Edit(x => set(x, (float)v)));
        Write("Name", () => model.Current.name, v => model.Edit(x => x.name = v), 40); var hint = Note("Change anything to start your own copy."); follow.Add(() => hint.IsVisible = model.Current.IsBuiltin);
        Choose("Character", Style.AnimalLabels, () => (int)model.Current.animal, i => model.Edit(x => { var a = (Animal)i; if (x.word == Style.Word(x.animal)) x.word = Style.Word(a); if (a == Animal.fox) x.fluff = 2.4f; else if (x.animal == Animal.fox) x.fluff = 1; x.animal = a; }));
        if (s.animal == Animal.picture)
        {
            Write("Emoji", () => model.Current.emoji, v => { var e = new System.Globalization.StringInfo(v); model.Edit(x => { x.emoji = e.LengthInTextElements == 0 ? "" : e.SubstringByTextElements(e.LengthInTextElements - 1); x.imageFile = null; }); }, 40); Note(OperatingSystem.IsWindows() ? "Windows + . opens the emoji list." : "Ctrl + . opens the emoji list."); Children.Add(new Pill("Use my own picture…", Picture, 28, 12, 12, Brushes.White, Ui.Rail) { HorizontalAlignment = Layout.HorizontalAlignment.Left });
        }
        else
        {
            if (s.animal == Animal.chibi)
            {
                Title("Colours"); Colour("Hair", x => x.fur, (x, v) => x.fur = v); Colour("Dress", x => x.fur2, (x, v) => x.fur2 = v); Colour("Sash", x => x.accessoryColor, (x, v) => x.accessoryColor = v); Colour("Skin", x => x.inner, (x, v) => x.inner = v); Colour("Eyes", x => x.eye, (x, v) => x.eye = v); Colour("Pupils", x => x.pupil, (x, v) => x.pupil = v);
                Title("Shape"); Size("Eye size", 0.6, 1.4, x => x.eyeSize, (x, v) => x.eyeSize = v); Size("Body", 0.8, 1.35, x => x.chub, (x, v) => x.chub = v); Size("Head", 0.8, 1.25, x => x.head, (x, v) => x.head = v); Size("Hat", 0.5, 1.5, x => x.ears, (x, v) => x.ears = v); Size("Hair length", 0.4, 1.3, x => x.tail, (x, v) => x.tail = v);
                Title("Extras"); Choose("Power", Style.PowerLabels, () => (int)model.Current.hero, i => model.Edit(x => x.hero = (Power)i));
            }
            else
            {
            Title("Coat"); Choose("Pattern", Style.PatternLabels, () => (int)model.Current.pattern, i => model.Edit(x => x.pattern = (Pattern)i)); Colour("Main colour", x => x.fur, (x, v) => x.fur = v); if (s.pattern != Pattern.solid || s.animal == Animal.bear) Colour("Second colour", x => x.fur2, (x, v) => x.fur2 = v); Colour("Inside of ears", x => x.inner, (x, v) => x.inner = v);
            Title("Face"); Colour("Eyes", x => x.eye, (x, v) => x.eye = v); Colour("Pupils", x => x.pupil, (x, v) => x.pupil = v); Size("Eye size", 0.6, 1.4, x => x.eyeSize, (x, v) => x.eyeSize = v); Size("Pupil size", 0.3, 0.95, x => x.pupilSize, (x, v) => x.pupilSize = v); if (s.animal is Animal.cat or Animal.bunny or Animal.bear) Check("Nose", () => model.Current.nose, v => model.Edit(x => x.nose = v));
            Title("Shape"); Size("Body", 0.8, 1.35, x => x.chub, (x, v) => x.chub = v); Size("Head", 0.8, 1.25, x => x.head, (x, v) => x.head = v); Size("Ears", 0.5, 1.5, x => x.ears, (x, v) => x.ears = v); Size("Tail", 0.4, 1.3, x => x.tail, (x, v) => x.tail = v); if (s.animal != Animal.bunny && s.animal != Animal.bear) Size("Tail fluff", 0.8, 3, x => x.fluff, (x, v) => x.fluff = v);
            Title("Extras"); Choose("Wearing", Style.AccessoryLabels, () => (int)model.Current.accessory, i => model.Edit(x => x.accessory = (Accessory)i)); if (s.accessory != Accessory.none || s.pattern >= Pattern.suit) Colour("Its colour", x => x.accessoryColor, (x, v) => x.accessoryColor = v); Choose("Power", Style.PowerLabels, () => (int)model.Current.hero, i => model.Edit(x => x.hero = (Power)i));
            }
        }
        Title("Sticker"); Colour("Edge colour", x => x.outline, (x, v) => x.outline = v); Size("Edge width", 0, 2, x => x.outlineWidth, (x, v) => x.outlineWidth = v); Write("Says", () => model.Current.word, v => model.Edit(x => x.word = v), 10); Colour(s.hero == Power.none ? "Hearts and stars" : "Power colour", x => x.accent, (x, v) => x.accent = v);
    }
    async void Picture()
    {
        try
        {
            var f = await TopLevel.GetTopLevel(this).StorageProvider.OpenFilePickerAsync(new FilePickerOpenOptions { Title = "Pick a picture. A PNG with a transparent background looks best.", FileTypeFilter = new[] { new FilePickerFileType("Pictures") { Patterns = new[] { "*.png", "*.jpg", "*.jpeg", "*.gif", "*.webp", "*.bmp" } } } });
            if (f.Count == 0 || f[0].TryGetLocalPath() is not string p) return; using (var c = SKCodec.Create(p)) if (c == null) { Ui.Say("That file is not a picture this program can read."); return; } model.UsePicture(p);
        }
        catch (Exception e) when (e is IOException || e is UnauthorizedAccessException) { Ui.Say("The picture could not be copied: " + e.Message); }
    }
}

sealed class CursorForm : Form
{
    public CursorForm(Model m) : base(m)
    {
        var set = m.set; Action<double> D(Action<double> f) => v => { f(v); m.SaveSoon(); }; Action<bool> B(Action<bool> f) => v => { f(v); m.SaveSoon(); };
        Slide("Size", 36, 150, () => set.size, D(v => set.size = v), 60); Slide("Opacity", 0.3, 1, () => set.opacity, D(v => set.opacity = v), 60); Break();
        CheckBox dot = null; Check("Hide the normal arrow", () => set.hidePointer, B(v => { set.hidePointer = v; dot.IsEnabled = v; })); dot = Check("Show a dot where you click", () => set.showDot, B(v => set.showDot = v)); follow.Add(() => dot.IsEnabled = set.hidePointer);
        Check("Step aside while I type", () => set.hideTyping, B(v => set.hideTyping = v)); Check("Nap when I'm away", () => set.naps, B(v => set.naps = v)); Break(); Slider vol = null; Check("Sound effects", () => set.sounds, B(v => { set.sounds = v; vol.IsEnabled = v; m.Sound(Act.meow); }));
        vol = Slide("Volume", 0.05, 1, () => set.soundVolume, D(v => { set.soundVolume = v; m.Sound(Act.meow); }), 60); follow.Add(() => vol.IsEnabled = set.sounds); Break(); Check("Open when I log in", () => m.AtLogin, v => { try { m.AtLogin = v; } catch (Exception e) when (e is IOException || e is UnauthorizedAccessException) { Ui.Say("That could not be changed: " + e.Message); } }); Break();
        Title("What it reacts to"); Note("Click: taps with a paw\nDrag: pulls with both paws\nScroll: rolls up\nVolume keys: talks\nGentle shake: purrs\nHard shake: gets dizzy\nA busy pointer: waits with you\nLeft alone: sits, then sleeps"); Note("Ctrl + Alt + Shift + C turns the cat on or off from anywhere."); Refresh();
    }
}
