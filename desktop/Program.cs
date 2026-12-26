using System;
using System.IO;
using System.IO.Pipes;
using System.Linq;
using System.Threading;
using System.Runtime.InteropServices;
using System.Diagnostics;
using Avalonia;
using Avalonia.Controls;
using Avalonia.Controls.ApplicationLifetimes;
using Avalonia.Input;
using Avalonia.Media;
using Avalonia.Styling;
using Avalonia.Themes.Fluent;
using Avalonia.Threading;

static class Program
{
    public static readonly string Exe = Environment.ProcessPath;
    static readonly string Pipe = "CatCursor." + string.Concat(Environment.UserName.Where(char.IsLetterOrDigit));
    public static string[] Args = Array.Empty<string>();
    public static string After(string flag) { int i = Array.IndexOf(Args, flag); return i >= 0 && i + 1 < Args.Length ? Args[i + 1] : null; }

    [STAThread]
    static int Main(string[] args)
    {
        Args = args; if (OperatingSystem.IsLinux()) X.Setup();
        if (After("--guard") is string pid) return Guard(int.Parse(pid));
        try
        {
            if (After("--sheet") is string sheet) { Still.Sheet(sheet, After("--style"), After("--zoom") is string z ? float.Parse(z, System.Globalization.CultureInfo.InvariantCulture) : 1); return 0; }
            if (After("--heroes") is string heroes) { Still.Heroes(heroes); return 0; }
            if (After("--icon") is string icon) { if (icon.EndsWith(".ico")) Still.Ico(Style.Builtins[0], icon); else Still.Save(Still.AppIcon(Style.Builtins[0], 256), icon); return 0; }
            if (Store.Own == null && args.Any(a => a.EndsWith("test"))) throw new InvalidOperationException("The tests need CATCURSOR_DIR, so they cannot touch your own settings and styles");
            if (After("--logictest") is string log) return SelfTest.Logic(log) ? 0 : 1;
            if (args.Contains("--bench")) { SelfTest.Bench(); return 0; }
            if (After("--screentest") is string shots) return SelfTest.Screen(shots) ? 0 : 1;
            return Run();
        }
        catch (Exception e) { if (OperatingSystem.IsWindows()) WindowsPointer.Restore(true); Console.Error.WriteLine(e); Note(e); return 2; }
    }

    static FileStream only;         // held as long as the program runs, so there is never a second one
    static int Run()
    {
        bool testing = After("--uitest") != null;
        if (!testing) try { only = new FileStream(Path.Combine(Store.Folder, "running"), FileMode.OpenOrCreate, FileAccess.ReadWrite, FileShare.None); }
            catch (IOException)
            {   // Already running: that one opens its window.
                try { using var other = new NamedPipeClientStream(".", Pipe, PipeDirection.Out, PipeOptions.CurrentUserOnly); other.Connect(3000); } catch (Exception e) when (e is TimeoutException || e is IOException) { }
                return 0;
            }
            catch (UnauthorizedAccessException) { }
        if (OperatingSystem.IsWindows())
        {
            WindowsPointer.Restore(true);       // in case an earlier run was killed with the arrow still swapped
            AppDomain.CurrentDomain.UnhandledException += (_, _) => WindowsPointer.Restore(true); AppDomain.CurrentDomain.ProcessExit += (_, _) => WindowsPointer.Restore();
            Process.Start(new ProcessStartInfo(Exe, "--guard " + Environment.ProcessId) { UseShellExecute = false }).Dispose();
        }
        return AppBuilder.Configure<App>().UsePlatformDetect().With(new X11PlatformOptions { WmClass = "cat-cursor" }).With(new FontManagerOptions { DefaultFamilyName = "avares://cat-cursor/Fonts#Figtree Medium" }).StartWithClassicDesktopLifetime(Args, ShutdownMode.OnExplicitShutdown);
    }
    /// Starting the program again opens the window of the one that is running.
    public static void Wait()
    {
        try { while (true) { using var s = new NamedPipeServerStream(Pipe, PipeDirection.In, 1, PipeTransmissionMode.Byte, PipeOptions.CurrentUserOnly); s.WaitForConnection(); Dispatcher.UIThread.Post(() => App.Me?.OpenWindow()); } }
        catch (Exception e) when (e is IOException || e is UnauthorizedAccessException) { Note(e); }
    }

    /// Windows only: a second, sleeping copy of the program that gives the arrow back if the first one is killed.
    static int Guard(int pid)
    {
        try { using var p = Process.GetProcessById(pid); p.WaitForExit(); } catch (ArgumentException) { }
        Thread.Sleep(150); bool anew = false; try { anew = Directory.GetFiles(@"\\.\pipe\").Any(p => p.EndsWith(@"\" + Pipe)); } catch (Exception e) when (e is IOException || e is ArgumentException || e is UnauthorizedAccessException) { }
        if (!anew) WindowsPointer.Restore(true); return 0;       // a new start has already done it
    }

    static void Note(Exception e) { try { File.AppendAllText(Path.Combine(Store.Folder, "errors.txt"), DateTime.Now + " " + e + "\n\n"); } catch (IOException) { } }
    static int told;
    public static void Oops(Exception e)
    {
        Note(e); if (Interlocked.Exchange(ref told, 1) == 0 && App.Me != null) Dispatcher.UIThread.Post(() => Ui.Say("The cat had to stop: " + e.Message + "\n\nThe details are in " + Path.Combine(Store.Folder, "errors.txt")));
    }
}

sealed class App : Application
{
    public static App Me; public Model model; public Overlay overlay; public Window window; public int tab;
    IClassicDesktopStyleApplicationLifetime life; TrayIcon tray; NativeMenuItem onOff, yarn, sounds; NativeMenu styles; string drawn, listed; readonly System.Collections.Generic.List<PosixSignalRegistration> signals = new();

    public override void Initialize() { Styles.Add(new FluentTheme()); Styles.Add(new Avalonia.Markup.Xaml.Styling.StyleInclude((Uri)null) { Source = new Uri("avares://Avalonia.Controls.ColorPicker/Themes/Fluent/Fluent.xaml") }); RequestedThemeVariant = ThemeVariant.Light; Name = "Cat Cursor"; Resources["SystemAccentColor"] = Ui.Gold.Color; }
    public override void OnFrameworkInitializationCompleted()
    {
        Me = this; life = (IClassicDesktopStyleApplicationLifetime)ApplicationLifetime; model = new Model(); overlay = new Overlay(model);
        model.Toggled += () => { if (model.set.enabled) overlay.Start(); else overlay.Stop(); Refresh(); }; model.Changed += Refresh; overlay.Changed += () => Dispatcher.UIThread.Post(Refresh);
        life.Exit += (_, _) => { overlay.Stop(); model.Save(); }; life.ShutdownRequested += (_, _) => { overlay.Stop(); model.Save(); };
        if (Program.After("--uitest") == null) new Thread(Program.Wait) { IsBackground = true, Name = "second start" }.Start();
        if (OperatingSystem.IsLinux()) foreach (var signal in new[] { PosixSignal.SIGTERM, PosixSignal.SIGINT, PosixSignal.SIGHUP }) signals.Add(PosixSignalRegistration.Create(signal, c => { c.Cancel = true; Dispatcher.UIThread.Post(() => life.Shutdown()); }));     // signing out, or being told to stop
        MakeTray(); Action flip = () => Dispatcher.UIThread.Post(() => model.Toggle(!model.set.enabled)); if (OperatingSystem.IsWindows()) WindowsDesktop.Hotkey(flip); else LinuxDesktop.Hotkey(flip);
        if (model.set.enabled) overlay.Start();
        if (Program.After("--tab") is string t) tab = int.Parse(t);
        if (!Program.Args.Contains("--background")) OpenWindow();
        if (Program.After("--uitest") is string dir) SelfTest.Window(this, dir);
        base.OnFrameworkInitializationCompleted();
    }

    void MakeTray()
    {
        NativeMenuItem Item(string t, Action a, bool check = false) { var i = new NativeMenuItem(t) { ToggleType = check ? NativeMenuItemToggleType.CheckBox : NativeMenuItemToggleType.None }; i.Click += (_, _) => a(); return i; }
        onOff = Item("", () => model.Toggle(!model.set.enabled)); onOff.Gesture = new KeyGesture(Key.C, KeyModifiers.Control | KeyModifiers.Alt | KeyModifiers.Shift); yarn = Item("", () => overlay.ToggleYarn());
        sounds = Item("Sound effects", () => { model.set.sounds = !model.set.sounds; model.SaveSoon(); model.Sound(Act.meow); Refresh(); (window as MainWindow)?.Refresh(); }, true); styles = new NativeMenu();
        var menu = new NativeMenu { onOff, new NativeMenuItemSeparator(), new NativeMenuItem("Style") { Menu = styles }, yarn, sounds, new NativeMenuItemSeparator(), Item("Open Cat Cursor", OpenWindow), Item("Customize…", () => { tab = 3; OpenWindow(); }), Item("Quit Cat Cursor", () => life.Shutdown()) };
        tray = new TrayIcon { ToolTipText = "Cat Cursor", Menu = menu }; tray.Clicked += (_, _) => OpenWindow(); Refresh(); TrayIcon.SetIcons(this, new TrayIcons { tray });
    }
    /// The menu and the icons follow what is chosen.
    void Refresh()
    {
        var s = model.Current; onOff.Header = model.set.enabled ? "Turn off" : "Turn on"; yarn.Header = overlay.HasYarn ? "Put the yarn away" : "Throw a ball of yarn"; yarn.IsEnabled = model.set.enabled; sounds.IsChecked = model.set.sounds;
        string all = string.Join("|", model.All.Select(x => x.Key));
        if (listed != all)
        {
            listed = all; styles.Items.Clear();
            foreach (var x in model.All) { string id = x.id; var i = new NativeMenuItem(x.name) { ToggleType = NativeMenuItemToggleType.Radio, CommandParameter = id }; i.Click += (_, _) => model.Select(id); styles.Items.Add(i); }
        }
        foreach (var i in styles.Items.OfType<NativeMenuItem>()) i.IsChecked = (string)i.CommandParameter == s.id;
        if (drawn == s.Key) return; drawn = s.Key; tray.Icon = Ui.Icon(Still.Head(s, 64)); if (window != null) window.Icon = Ui.Icon(Still.AppIcon(s, 128));
    }
    public void OpenWindow()
    {
        if (window == null) { window = new MainWindow(this) { Icon = Ui.Icon(Still.AppIcon(model.Current, 128)) }; window.Closed += (_, _) => { window = null; model.Save(); }; }
        else ((MainWindow)window).Go(tab);
        if (window.WindowState == WindowState.Minimized) window.WindowState = WindowState.Normal; window.Show(); window.Activate();
    }
}
