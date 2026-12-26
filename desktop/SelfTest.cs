using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Text;
using System.Text.Json;
using System.Threading;

/// The Mac app's checks, plus a few for what only these systems do. Everything but Screen uses a scripted mouse, so the real pointer never moves.
static partial class SelfTest
{
    static readonly StringBuilder log = new StringBuilder(); static bool ok = true;
    static void Check(string n, bool b, object note = null) { log.AppendLine((b ? "PASS " : "FAIL ") + n + "  " + note); ok &= b; }
    static MouseSample At(double x, double y) => new MouseSample { p = new P2(x, y) };
    static HashSet<Act> Go(double secs, Follower f, Func<double, int, MouseSample> g) { var s = new HashSet<Act>(); for (int i = 0; i < (int)(secs * 60); i++) { f.step(1 / 60.0, g(i / 60.0, i)); s.Add(f.anim.act); } return s; }
    static Follower Fresh() { var f = new Follower { size = 0.72 }; f.jump(new P2(500, 500)); Go(1.5, f, (t, i) => At(500, 500)); return f; }
    static List<Act> Cues(double secs, Func<double, int, MouseSample> g) { var f = Fresh(); var l = new List<Act>(); for (int i = 0; i < (int)(secs * 60); i++) { f.step(1 / 60.0, g(i / 60.0, i)); if (f.cue is Act a) l.Add(a); } return l; }

    /// How long one picture takes, and how much processor time that costs. Opens no window.
    public static void Bench()
    {
        Console.WriteLine(Renderer.Shared.Name); using var me = Process.GetCurrentProcess();
        foreach (var name in new[] { "marmalade", "voltpaw" }) foreach (float scale in new[] { 0.45f, 0.72f, 1.4f, 2.8f })
        {
            var s = Style.Builtins.First(x => x.id == name); using var to = new Surface((int)(Rig.CanvasW * scale) + 1, (int)(Rig.CanvasH * scale) + 1); var a = new Animator { gait = 1.6f }; a.play(Act.walk); int n = 0;
            for (; n < 10; n++) Still.Live(to, a, s, scale);
            me.Refresh(); var c = me.TotalProcessorTime; var w = Stopwatch.StartNew(); for (n = 0; w.ElapsedMilliseconds < 1200; n++) { a.step(1 / 60f); Still.Live(to, a, s, scale); } w.Stop(); me.Refresh();
            Console.WriteLine($"{name,-10} x{scale:0.00}  {w.Elapsed.TotalMilliseconds / n:0.00} ms a picture, {(me.TotalProcessorTime - c).TotalMilliseconds / n:0.00} ms of processor time");
        }
    }

    public static bool Logic(string path)
    {
        var f = Fresh(); Check("settles to idle", f.anim.act == Act.idle, f.anim.act);
        var paw = Rig.ProjectGround(M.cos(f.anim.heading) * 33, M.sin(f.anim.heading) * 33);
        Check("paws rest on the pointer", M.hypot(f.pos.x + paw.x * 0.72 - 500, f.pos.y + paw.y * 0.72 - 501) < 2);
        foreach (var (n, x, y) in new[] { ("right", 900.0, 500.0), ("left", 100, 500), ("up", 500, 900), ("down", 500, 100) }) { f = Fresh(); var r = Go(0.6, f, (t, i) => At(x, y)); Check("runs " + n, r.Contains(Act.run)); Check("catches up " + n, M.hypot(f.pos.x - x, f.pos.y - y) < 45, f.gap); }
        foreach (var (n, a) in new[] { ("right", 0f), ("left", M.PI), ("up", M.PI / 2), ("down", -M.PI / 2) }) foreach (var v in new[] { 60.0, 150, 400 })
            { f = Fresh(); Go(1, f, (t, i) => At(500 + Math.Cos(a) * v * t, 500 + Math.Sin(a) * v * t)); Check($"faces {n} when going {n} at {v}", M.abs(M.wrapAngle(f.anim.heading - a)) < 0.3f, f.anim.heading); }
        f = Fresh(); float worst = 0; Go(20, f, (t, i) =>
        {
            var m = At(500 + 380 * Math.Sin(t * 3.1) * Math.Cos(t * 1.7), 500 + 300 * Math.Sin(t * 2.3)); m.leftClicks = i % 47 == 0 ? 1 : 0; m.scroll = i % 200 < 30 ? 6 : 0;
            var p = f.anim.pose; worst = new[] { worst, p.head.Length, p.hip.Length, p.chest.Length, p.fl.Length }.Max(); if (float.IsNaN(worst)) worst = 999; return m;
        }); Check("body holds together", worst < 95, worst);
        f = Fresh(); for (int i = 0; i < 40; i++) { var m = At(900, 500); m.leftClicks = 1; f.step(0.5, m); } Check("survives a slow computer", f.anim.pose.head.Length < 95);
        f = Fresh(); Check("slow move walks", Go(1, f, (t, i) => At(500 + 90 * t, 500)).Contains(Act.walk));
        MouseSample Still500(Action<int, Box> c, int i) { var b = new Box { m = At(500, 500) }; c(i, b); return b.m; }
        bool Does(double secs, Act a, Action<int, Box> c) { f = Fresh(); return Go(secs, f, (t, i) => Still500(c, i)).Contains(a); }
        Check("left click", Does(0.1, Act.leftPaw, (i, b) => b.m.leftClicks = i == 2 ? 1 : 0)); Check("right click", Does(0.1, Act.rightPaw, (i, b) => b.m.rightClicks = i == 2 ? 1 : 0)); Check("middle click", Does(0.1, Act.bothPaws, (i, b) => b.m.otherClicks = i == 2 ? 1 : 0));
        f = Fresh(); float way = f.anim.heading; bool turned = false; Go(0.6, f, (t, i) => { turned |= f.anim.spin != 0; return Still500((n, b) => b.m.otherClicks = n == 2 ? 1 : 0, i); }); Check("both paws keep facing the same way", !turned && M.abs(M.wrapAngle(f.anim.heading - way)) < 0.01f, f.anim.heading);
        f = Fresh(); Check("drag", Go(0.5, f, (t, i) => { var m = At(500 + 100 * t, 500); m.left = true; m.leftClicks = i == 0 ? 1 : 0; return m; }).Contains(Act.drag));
        Go(1, f, (t, i) => At(550, 500)); Check("drag ends", f.anim.act == Act.idle, f.anim.act);
        Check("scroll rolls", Does(0.4, Act.roll, (i, b) => b.m.scroll = 4)); Go(1, f, (t, i) => At(500, 500)); Check("roll ends", f.anim.act == Act.idle, f.anim.act);
        Check("volume talks", Does(0.1, Act.meow, (i, b) => b.m.volume = i == 1 ? 0.5f : (float?)null)); Check("busy waits", Does(0.2, Act.loading, (i, b) => b.m.busy = true));
        f = Fresh(); var s = Go(1.6, f, (t, i) => At(500 + 35 * Math.Sin(t * 2 * Math.PI * 3), 500)); Check("gentle shake purrs", s.Contains(Act.purr) && !s.Contains(Act.fall));
        f = Fresh(); s = Go(1.6, f, (t, i) => At(500 + 150 * Math.Sin(t * 2 * Math.PI * 4), 500)); Check("hard shake falls", s.Contains(Act.fall) && !s.Contains(Act.purr));
        f = Fresh(); s = Go(60, f, (t, i) => At(500, 500)); Check("sits, then sleeps", s.Contains(Act.sit) && f.anim.act == Act.sleep); Check("wakes", Go(0.3, f, (t, i) => At(530, 500)).Contains(Act.wake));
        f = Fresh(); Check("lies down before sleeping", Go(30, f, (t, i) => At(500, 500)).Contains(Act.lie) && f.anim.act == Act.lie, f.anim.act);
        f = Fresh(); f.rest(); Check("rests when asked", Go(5, f, (t, i) => At(500, 500)).Contains(Act.sleep) && f.anim.act == Act.sleep); Check("and wakes", Go(0.3, f, (t, i) => At(530, 500)).Contains(Act.wake));
        foreach (var a in new[] { Act.leftPaw, Act.rightPaw, Act.bothPaws, Act.purr, Act.fall }) { f = Fresh(); f.demo = a; Check("shows " + a.Label(), Go(0.1, f, (t, i) => At(500, 500)).SetEquals(new[] { a })); }
        f = Fresh(); f.allowSleep = false; Check("no nap when off", !Go(60, f, (t, i) => At(500, 500)).Contains(Act.sleep));
        Check("one sound per click", Cues(1, (t, i) => Still500((n, b) => b.m.leftClicks = n == 2 ? 1 : 0, i)).SequenceEqual(new[] { Act.leftPaw })); Check("one sound per scroll", Cues(1, (t, i) => Still500((n, b) => b.m.scroll = 4, i)).SequenceEqual(new[] { Act.roll }));
        Check("one sound per volume change", Cues(1, (t, i) => Still500((n, b) => b.m.volume = n == 1 ? 0.5f : (float?)null, i)).SequenceEqual(new[] { Act.meow }));
        Check("hard shake sounds once", Cues(1.6, (t, i) => At(500 + 150 * Math.Sin(t * 2 * Math.PI * 4), 500)).SequenceEqual(new[] { Act.fall })); Check("moving and resting are silent", Cues(60, (t, i) => At(500 + Math.Min(400, 300 * t), 500)).Count == 0);
        var broken = Sounds.Broken(); Check("every sound is there", broken.Length == 0, string.Join(" ", broken));
        f = Fresh(); Go(0.6, f, (t, i) => At(900, 500)); Go(1.5, f, (t, i) => At(900, 500)); Check("turns back to face you", M.abs(M.wrapAngle(f.anim.heading + 0.8f)) < 0.1f, f.anim.heading);
        int lost = 0; Style Read(string t) { using var d = JsonDocument.Parse(t); return Style.FromJson(d.RootElement); }
        for (int i = 0; i < 200; i++) { var r = Style.Surprise(); if (Read(JsonSerializer.Serialize(r.ToJson(), Store.Options)).Key != r.Key) lost++; } Check("styles survive saving", lost == 0, lost);
        var mac = Read("{\"id\":\"X\",\"name\":\"From a Mac\",\"animal\":\"fox\",\"pattern\":2,\"accessory\":\"bow\",\"fluff\":2.4000000953674316,\"nose\":true,\"emoji\":\"\U0001F438\"}"); Check("opens a style made on a Mac", mac.animal == Animal.fox && mac.pattern == Pattern.tuxedo && mac.accessory == Accessory.bow && mac.nose);
        var a1 = new Model(); a1.set.sounds = false; a1.set.soundVolume = 0.3; a1.Select("marmalade"); a1.Edit(x => x.fur = "3366FF"); a1.Edit(x => x.name = "Blue"); Check("editing a built-in makes one copy", a1.custom.Count == 1 && a1.Current.name == "Blue" && Style.Builtins[1].fur == "F08C2E");
        a1.Save(); var b1 = new Model(); Check("settings and styles survive a restart", b1.custom.Count == 1 && b1.Current.Key == a1.Current.Key && !b1.set.sounds && b1.set.soundVolume == 0.3); b1.Remove(b1.Current); Check("delete falls back to Midnight", b1.custom.Count == 0 && b1.Current.id == "midnight"); b1.Save();
        b1.AtLogin = true; bool on = b1.AtLogin; b1.AtLogin = false; Check("opens at sign-in, and can be turned off", on && !b1.AtLogin);
        Check("reads the volume", LinuxVolume.Parse("Server Name: x\nDefault Sink: b.two\n", "Sink #0\n\tName: a.one\n\tMute: no\n\tVolume: front-left: 1 / 10% / 0 dB\nSink #1\n\tName: b.two\n\tMute: no\n\tVolume: front-left: 45875 /  70% / -9.29 dB\n") == 0.7f);
        Clips(); Heroes(); if (path == "-") Console.Write(log); else File.WriteAllText(path, log.ToString()); return ok;
    }
    sealed class Box { public MouseSample m; }

    static void Clips()
    {
        Check("every move is on the reel", Reels.Reel.Distinct().Count() == Enum.GetValues<Act>().Length - 1 && !Reels.Reel.Contains(Act.drag));
        float Apart(Pose a, Pose b) => new[] { (a.head - b.head).Length, (a.hip - b.hip).Length, (a.fl - b.fl).Length, (a.hr - b.hr).Length, M.abs(a.tailUp - b.tailUp) * 20, M.abs(a.squash - b.squash) * 50 }.Max();
        var chibi = Style.Builtins.First(s => s.animal == Animal.chibi);
        foreach (bool two in new[] { false, true }) foreach (var a in Enum.GetValues<Act>())
        {
            string who = two ? "chibi: " : ""; var c = Clip.Of(a, Clip.Facing, two).cels; Check(who + a.Label() + " clip", c.Length == a.Frames() * Clip.Fine + 1 && c.All(x => x.act == a && x.pose.head.Length < 95));
            if (two) { int most = c.Max(x => Rig.Build(x.pose, chibi, 0, EyeMode.open, -1, x.time, 1, x.wind).prims.Count); Check(who + a.Label() + " fits the shader", most is > 30 and <= 100, most + " bones"); }
            if (a.Loops()) Check(who + a.Label() + " loops without a jump", Apart(c[0].pose, c[^1].pose) < 0.5f, Apart(c[0].pose, c[^1].pose));
        }
        var d = new Desk(); d.Duplicate(d.docs[0]); d.Duplicate(d.docs[0]); Check("files can be duplicated", d.docs.Select(x => x.name).SequenceEqual(new[] { "meow.txt", "meow copy.txt", "meow copy 2.txt" }), string.Join(", ", d.docs.Select(x => x.name)));
        d.Open(d.docs[0]); d.Open(d.docs[0]); d.Open(d.docs[0], true); Check("one window per file and kind", d.panes.Count == 2); d.Trash(d.docs[0]); Check("trash closes its windows", d.panes.Count == 0 && d.docs.Count == 2);
        var s = Style.Cats[0]; var seen = new HashSet<string>(); foreach (var _ in Style.Cats) { seen.Add(s.id); s = s.NextCat; } Check("next cat goes all the way round", seen.Count == Style.Cats.Length && s == Style.Cats[0], Style.Cats.Length + " cats");
    }
    static void Heroes()
    {
        Check("six heroes", Style.Builtins.Count(s => s.hero != Power.none) == 6);
        foreach (var s in Style.Builtins)
        {
            var p = new Powers(); var f = Fresh(); int most = 0; double slow = 0;
            void Run(double secs, Func<double, int, MouseSample> g) { for (int i = 0; i < (int)(secs * 60); i++) { f.step(1 / 60.0, g(i / 60.0, i)); var w = Stopwatch.StartNew(); p.Step(1 / 60.0, s, f.pos, 0.72, f.anim.act, f.cue, f.pos); most = Math.Max(most, p.Sparks(s, 0.72).Count); slow = Math.Max(slow, w.Elapsed.TotalMilliseconds); } }
            Run(3, (t, i) => At(500 + 700 * Math.Sin(t * 4), 500 + 300 * Math.Cos(t * 5))); int trail = most;
            Run(3, (t, i) => At(500, 500)); most = 0; Run(0.4, (t, i) => { var m = At(500, 500); m.leftClicks = i == 2 ? 1 : 0; return m; });
            Check(s.name + ": trail and tap", s.hero != Power.none ? trail > 15 && most > 3 : trail == 0 && most == 0, $"trail {trail}, tap {most}, slowest {slow:0.00} ms");
            Run(45, (t, i) => At(500, 500)); Check(s.name + ": nothing left while asleep", p.Empty);
        }
    }
}
