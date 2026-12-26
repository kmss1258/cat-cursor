using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Threading;
using System.Text.Json;
using Microsoft.Win32;

static class Store
{
    /// Tests set CATCURSOR_DIR and get their own settings, so they never touch the real ones.
    public static readonly string Own = Environment.GetEnvironmentVariable("CATCURSOR_DIR"), Folder = Own ?? Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "Cat Cursor");
    public static readonly JsonSerializerOptions Options = new JsonSerializerOptions { IncludeFields = true };
    static Store() { Directory.CreateDirectory(Folder); }
    public static void Write(string name, object o)
    {
        string p = Path.Combine(Folder, name), t = p + ".new";
        File.WriteAllText(t, JsonSerializer.Serialize(o, Options)); File.Move(t, p, true);
    }
}

sealed class Settings
{
    public string selected = "midnight";
    public bool enabled = true, hidePointer = true, showDot = true, hideTyping = true, naps = true, sounds = true;
    public double size = 72, opacity = 1, soundVolume = 0.5;
}

sealed class Model
{
    public Settings set = new Settings();
    public readonly List<Style> custom = new List<Style>();
    volatile Style now = Style.Builtins[0];
    public Style Current => now;                    // the cat's thread reads this, so a style is replaced, never changed in place
    public event Action Changed;                    // the style, or the list of styles
    public event Action Toggled;
    Timer saving;

    public Model()
    {
        string s = Path.Combine(Store.Folder, "settings.json"), l = Path.Combine(Store.Folder, "styles.json");
        try { if (File.Exists(s)) set = JsonSerializer.Deserialize<Settings>(File.ReadAllText(s), Store.Options) ?? set; } catch (Exception e) when (e is JsonException || e is IOException) { }
        set.size = Math.Max(36, Math.Min(150, set.size)); set.opacity = Math.Max(0.3, Math.Min(1, set.opacity)); set.soundVolume = Math.Max(0.05, Math.Min(1, set.soundVolume));
        try { if (File.Exists(l)) using (var d = JsonDocument.Parse(File.ReadAllText(l))) custom.AddRange(d.RootElement.EnumerateArray().Select(Style.FromJson)); }
        catch (Exception e) when (!(e is OutOfMemoryException)) { custom.Clear(); try { File.Copy(l, Path.Combine(Store.Folder, "styles-unreadable-" + DateTime.Now.ToString("yyyyMMddHHmmss") + ".json")); } catch (IOException) { } }
        now = Find();
    }
    Style Find() => custom.Concat(Style.Builtins).FirstOrDefault(x => x.id == set.selected) ?? Style.Builtins[0];
    public IEnumerable<Style> All => Style.Builtins.Concat(custom);
    void Touch() { now = Find(); SaveSoon(); Changed?.Invoke(); }
    public void Select(string id) { set.selected = id; Touch(); }

    /// Changing a built-in style makes a copy first, so the originals always stay.
    public void Edit(Action<Style> change)
    {
        var old = now; var s = old.Copy(); change(s);
        if (s.Key == old.Key) return;
        if (s.IsBuiltin) { s.id = NewId(); if (s.name == old.name) s.name = "My " + old.name; lock (custom) custom.Add(s); set.selected = s.id; }
        else { int i = custom.FindIndex(x => x.id == s.id); if (i < 0) return; lock (custom) custom[i] = s; }
        Touch();
    }
    static string NewId() => Guid.NewGuid().ToString().ToUpperInvariant();
    public void Add(Style s) { lock (custom) custom.Add(s); Select(s.id); }
    public void Duplicate() { var s = now.Copy(); s.id = NewId(); s.name = "My " + s.name.Replace("My ", ""); Add(s); }
    public void Remove(Style s) { lock (custom) custom.RemoveAll(x => x.id == s.id); if (set.selected == s.id) set.selected = "midnight"; Touch(); }
    public void UsePicture(string file) { string n = NewId() + Path.GetExtension(file); File.Copy(file, Path.Combine(Store.Folder, n)); Edit(s => { s.animal = Animal.picture; s.imageFile = n; }); }

    public void Toggle(bool on) { if (set.enabled == on) return; set.enabled = on; SaveSoon(); Toggled?.Invoke(); }
    public void Sound(Act a) { if (set.sounds) Sounds.Play(a, now.animal, set.soundVolume); }

    public void SaveSoon() { if (saving == null) saving = new Timer(_ => Save()); saving.Change(400, Timeout.Infinite); }
    public void Save()
    {
        lock (custom) try { Store.Write("settings.json", set); Store.Write("styles.json", custom.ToArray().Select(s => s.ToJson()).ToArray()); }
            catch (Exception e) when (e is IOException || e is UnauthorizedAccessException) { }        // disk full or locked: try again at the next change
    }

    static readonly string Entry = Store.Own == null ? "Cat Cursor" : "Cat Cursor test";       // tests leave the real entry alone
    const string Run = @"Software\Microsoft\Windows\CurrentVersion\Run";
    static readonly string Autostart = Path.Combine(Store.Own ?? Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "autostart", "cat-cursor.desktop");
    public bool AtLogin
    {
        get
        {
            if (!OperatingSystem.IsWindows()) return File.Exists(Autostart);
            using var k = Registry.CurrentUser.OpenSubKey(Run); return k?.GetValue(Entry) is string s && s.IndexOf(Program.Exe, StringComparison.OrdinalIgnoreCase) >= 0;
        }
        set
        {
            if (!OperatingSystem.IsWindows())
            {
                if (value) { Directory.CreateDirectory(Path.GetDirectoryName(Autostart)); File.WriteAllText(Autostart, "[Desktop Entry]\nType=Application\nName=Cat Cursor\nExec=\"" + Program.Exe + "\" --background\nIcon=cat-cursor\n"); }
                else File.Delete(Autostart);
                return;
            }
            using var k = Registry.CurrentUser.CreateSubKey(Run); if (value) k.SetValue(Entry, "\"" + Program.Exe + "\" --background"); else k.DeleteValue(Entry, false);
        }
    }
}
