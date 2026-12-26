using System;
using System.Collections.Generic;

/// The moves in the order the window shows them, and how each one is cut into frames.
static class Reels
{
    public static readonly Act[] Reel = { Act.idle, Act.walk, Act.run, Act.sit, Act.loading, Act.lie, Act.sleep, Act.wake, Act.leftPaw, Act.rightPaw, Act.bothPaws, Act.fall, Act.purr, Act.stretch, Act.meow, Act.roll };
    public static int Frames(this Act a) => a switch
    {
        Act.idle or Act.sit or Act.sleep => 32,
        Act.loading or Act.lie or Act.wake or Act.stretch => 24,
        Act.run => 12, Act.bothPaws => 20, Act.fall => 48, Act.purr => 40, Act.meow => 28, _ => 16
    };
    public static bool Loops(this Act a) => a.Duration() == null && a != Act.lie;
    /// One play, or one turn of the loop.
    public static float Seconds(this Act a) => a switch
    {
        Act.walk or Act.drag => 0.7f,
        Act.run => 0.42f, Act.sit => 2.99f,
        Act.loading => 3 / 1.1f,            // three turns of the spinner on the forehead
        Act.sleep => 2.7f,                  // one round of Zs
        Act.roll => 2 * M.PI / 5, Act.lie => 1.8f, _ => a.Duration() ?? 3.7f
    };
}

/// One move played through the real springs and written down, so it can be stepped, slowed and looped.
sealed class Clip
{
    public const float Facing = -3 * M.PI / 4;      // towards the viewer and a little to the left
    public const float Flat = -2.95f;               // sideways, so a cat on its back reads well
    public const float Quiet = 0.2f;                // a small speech bubble
    public const int Fine = 4;                      // stored moments per shown frame, for smooth slow motion
    public readonly Cel[] cels;                     // the last one is where the next round begins
    static readonly Dictionary<(Act, int, bool), Clip> cache = new();

    public static Clip Of(Act a, float heading, bool biped = false)
    {
        lock (cache)
        {
            var key = (a, (int)Math.Round(heading * 100), biped); if (cache.TryGetValue(key, out var c)) return c;
            if (cache.Count > 200) cache.Clear();
            return cache[key] = new Clip(a, heading, biped);
        }
    }
    public Cel At(double frame) => cels[Math.Clamp((int)(frame * Fine + 0.001), 0, cels.Length - 1)];

    Clip(Act act, float heading, bool biped)
    {
        var a = new Animator { lifelike = false, heading = heading, biped = biped }; int n = act.Frames() * Fine; float h = act.Seconds() / n;
        void Settle(float secs) { for (int i = 0; i < (int)(secs * 120); i++) a.step(1 / 120f); }
        if (act == Act.wake) a.play(Act.sleep);
        Settle(2);
        a.play(act, true);
        if (act == Act.walk || act == Act.drag || act == Act.run) { a.gait = 1 / act.Seconds(); a.phase = 0; }
        Cel[] Round() { var l = new Cel[n + 1]; l[0] = a.cel; for (int i = 1; i <= n; i++) { a.step(h); l[i] = a.cel; } return l; }
        if (!act.Loops()) { cels = Round(); return; }
        // Let it settle, record two rounds, and fade the end of the second into the end of the first.
        for (int i = 0; i < n * (int)Math.Ceiling(5 / act.Seconds()); i++) a.step(h);
        var before = Round(); cels = Round();
        for (int i = 0; i <= n; i++)
        {
            float k = M.smooth(((float)i / n - 0.7f) / 0.3f), y = cels[i].pose.rollY;
            cels[i].pose = Pose.Mix(cels[i].pose, before[i].pose, k); cels[i].pose.rollY = y;
        }
    }
}
