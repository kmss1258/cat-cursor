using System;
using System.Collections.Generic;
using System.Linq;
using System.Reflection;
using System.Text.Json;
using SkiaSharp;

// Member names match the Mac app's styles.json, so styles can be shared between the two.
enum Animal { cat, fox, bunny, bear, dog, picture, chibi }
enum Pattern { solid, tabby, tuxedo, patches, points, spots, suit, hood }
enum Accessory { none, collar, bow, santa, cape }
enum Power { none, lightning, fire, ice, quake, shadow, stars }

/// Everything that makes one character look different from another. Colours are "RRGGBB".
sealed class Style
{
    public string id = Guid.NewGuid().ToString().ToUpperInvariant(), name = "Midnight";
    public Animal animal = Animal.cat;
    public Pattern pattern = Pattern.solid;
    public string fur = "050505", fur2 = "2A2A2A", eye = "E5B437", pupil = "050505";
    public float pupilSize = 0.68f, eyeSize = 1;
    public string outline = "FAFAF7";
    public float outlineWidth = 1;
    public string inner = "161616";
    public bool nose = false;
    public string accent = "E5B437";
    public Accessory accessory = Accessory.none;
    public string accessoryColor = "D8392F";
    public float chub = 1, head = 1, ears = 1, tail = 1, fluff = 1;
    public string word = "MEOW!", emoji = "\U0001F438", imageFile = null;
    public Power hero = Power.none;

    public static readonly string[] AnimalLabels = { "Cat", "Fox", "Bunny", "Bear", "Dog", "Picture / emoji", "Chibi" };
    public static readonly string[] PatternLabels = { "Solid", "Tabby stripes", "Tuxedo", "Patches", "Dark points", "Spots", "Hero suit and mask", "Hero suit and hood" };
    public static readonly string[] AccessoryLabels = { "None", "Collar and bell", "Bow", "Santa hat", "Cape" };
    public static readonly string[] PowerLabels = { "None", "Lightning", "Fire", "Ice", "Earthquake", "Shadow", "Stardust" };
    public static string Word(Animal a) => new[] { "MEOW!", "YIP!", "SQUEAK!", "ROAR!", "WOOF!", "HEY!", "HI!" }[(int)a];

    public static readonly Style[] Builtins = {
        new Style { id = "midnight" },
        new Style { id = "marmalade", name = "Marmalade", pattern = Pattern.tabby, fur = "F08C2E", fur2 = "B9531A", eye = "FFFFFF", pupil = "1A1210", pupilSize = 0.84f, inner = "F6B07A", nose = false },
        new Style { id = "tuxedo", name = "Tuxedo", pattern = Pattern.tuxedo, fur = "17181C", fur2 = "FBFAF6", eye = "8CCB5E", pupil = "0B0B0B", pupilSize = 0.7f, outline = "D9DCE3", inner = "E9A7A7", nose = true, accessory = Accessory.bow },
        new Style { id = "calico", name = "Calico", pattern = Pattern.patches, fur = "FBF5EA", fur2 = "E58A3A", eye = "5B9E6B", pupil = "171310", pupilSize = 0.74f, outline = "C9BBA6", inner = "F2B6AC", nose = true },
        new Style { id = "siamese", name = "Siamese", pattern = Pattern.points, fur = "EFE2CC", fur2 = "4A382F", eye = "6FB6E8", pupil = "14202B", pupilSize = 0.62f, inner = "6B5145", nose = false },
        new Style { id = "smoke", name = "Smoke", pattern = Pattern.tabby, fur = "8E97A3", fur2 = "59626F", eye = "F2D24B", pupil = "15181C", pupilSize = 0.66f, inner = "C8A3A6", nose = true, accessory = Accessory.collar, chub = 1.1f },
        new Style { id = "snow", name = "Snow", fur = "FFFFFF", fur2 = "F1ECE6", eye = "6CB8EE", pupil = "17324A", pupilSize = 0.6f, outline = "CBD3DC", inner = "F6BFC4", nose = true },
        new Style { id = "russian", name = "Russian Blue", fur = "6F7F92", fur2 = "55647A", eye = "86D06B", pupil = "10151B", pupilSize = 0.6f, inner = "A7949F", nose = true, chub = 0.92f, head = 0.96f, ears = 1.12f, tail = 1.08f },
        new Style { id = "persian", name = "Persian", pattern = Pattern.points, fur = "F8EAD6", fur2 = "D9B48A", eye = "E08B2C", pupil = "20140C", pupilSize = 0.66f, eyeSize = 1.12f, outline = "CDB79C", inner = "EFC0AE", nose = true, chub = 1.26f, head = 1.12f, ears = 0.68f, tail = 0.85f, fluff = 2.6f },
        new Style { id = "bengal", name = "Bengal", pattern = Pattern.spots, fur = "DDA25A", fur2 = "5C3318", eye = "B7D95A", pupil = "1A120B", pupilSize = 0.6f, inner = "E7B48F", nose = true, chub = 0.94f, ears = 0.92f, tail = 1.05f },
        new Style { id = "fold", name = "Scottish Fold", pattern = Pattern.tabby, fur = "B9B4AE", fur2 = "88827C", eye = "F0A93A", pupil = "18130F", pupilSize = 0.8f, eyeSize = 1.2f, inner = "D9B3AE", nose = true, chub = 1.18f, head = 1.12f, ears = 0.5f, fluff = 1.4f },
        new Style { id = "moo", name = "Moo", pattern = Pattern.patches, fur = "FCFBF8", fur2 = "17181C", eye = "F2CF4A", pupil = "101010", pupilSize = 0.7f, outline = "C9CCD2", inner = "F0B4B4", nose = true },
        new Style { id = "mackerel", name = "Mackerel", pattern = Pattern.tabby, fur = "A58A6B", fur2 = "4B3A2B", eye = "9CCB62", pupil = "15110C", pupilSize = 0.66f, inner = "D2A58F", nose = true },
        new Style { id = "sphynx", name = "Sphynx", fur = "E9BFAE", fur2 = "D29F8E", eye = "7FC7D9", pupil = "1A1717", pupilSize = 0.55f, eyeSize = 1.12f, outline = "FAFAF7", inner = "D88F86", nose = true, chub = 0.84f, ears = 1.42f, tail = 1.1f, fluff = 0.8f },
        new Style { id = "tortie", name = "Tortie", pattern = Pattern.patches, fur = "2B211D", fur2 = "C8702E", eye = "E9B93C", pupil = "120D0A", pupilSize = 0.68f, inner = "6E4A3C", nose = true, tail = 1.05f, fluff = 1.5f },
        new Style { id = "fox", name = "Fox", animal = Animal.fox, pattern = Pattern.tuxedo, fur = "E2642B", fur2 = "FFF6EA", eye = "2A1712", pupil = "1A0E0A", pupilSize = 0.9f, eyeSize = 0.85f, inner = "3A2019", nose = true, ears = 1.05f, tail = 1.05f, fluff = 2.6f, word = "YIP!" },
        new Style { id = "bunny", name = "Bunny", animal = Animal.bunny, pattern = Pattern.solid, fur = "FFF9F3", fur2 = "F3DCD3", eye = "3A2B2B", pupil = "241919", pupilSize = 0.9f, outline = "D9C6BF", inner = "F6B8BE", nose = true, accent = "F08CA0", word = "SQUEAK!" },
        new Style { id = "bear", name = "Bear", animal = Animal.bear, pattern = Pattern.solid, fur = "8A5A3A", fur2 = "D9B48C", eye = "20130C", pupil = "160C07", pupilSize = 0.9f, eyeSize = 0.8f, inner = "D9B48C", nose = true, chub = 1.18f, word = "ROAR!" },
        new Style { id = "puppy", name = "Puppy", animal = Animal.dog, pattern = Pattern.patches, fur = "FFF4E2", fur2 = "A86A3D", eye = "2A1B12", pupil = "1B110B", pupilSize = 0.9f, outline = "CDB79C", inner = "A86A3D", nose = true, accessory = Accessory.collar, accessoryColor = "3E8EDE", word = "WOOF!" },
        new Style { id = "santa", name = "Santa Paws", accessory = Accessory.santa },
        new Style { id = "frog", name = "Emoji", animal = Animal.picture, word = "RIBBIT!" },
        // A chibi reads the colours its own way: fur = hair, fur2 = dress, inner = skin, accessoryColor = sash; ears = hat size, tail = hair length.
        new Style { id = "fibi", name = "페비쵸비", animal = Animal.chibi, fur = "F7DB8E", fur2 = "FFFFFF", eye = "A98BE6", pupil = "3A2360", inner = "FFE6D8", accent = "F3B93F", accessoryColor = "2E8AD6", word = "페비쵸비!" },
        new Style { id = "voltpaw", name = "Voltpaw", animal = Animal.cat, pattern = Pattern.hood, fur = "FFD9A0", fur2 = "4B2A9B", eye = "FFFFFF", pupil = "1B1036", pupilSize = 0.72f, inner = "FFC83D", nose = true, accent = "27C4F5", accessory = Accessory.cape, accessoryColor = "FFC21F", word = "ZAP!", hero = Power.lightning },
        new Style { id = "emberfox", name = "Emberfox", animal = Animal.fox, pattern = Pattern.suit, fur = "E2642B", fur2 = "2C2A33", eye = "FFFFFF", pupil = "1A0E0A", pupilSize = 0.75f, eyeSize = 0.95f, inner = "3A2019", nose = true, accent = "FF7A1A", accessory = Accessory.cape, accessoryColor = "E8352B", ears = 1.05f, tail = 1.05f, fluff = 2.6f, word = "FWOOSH!", hero = Power.fire },
        new Style { id = "frostbun", name = "Frostbun", animal = Animal.bunny, pattern = Pattern.suit, fur = "FFFFFF", fur2 = "3D8FD1", eye = "FFFFFF", pupil = "123A5E", pupilSize = 0.78f, outline = "D3E6F2", inner = "A9DCF5", nose = true, accent = "5BC4F0", accessory = Accessory.cape, accessoryColor = "BFEAFB", word = "BRRR!", hero = Power.ice },
        new Style { id = "bouldor", name = "Bouldor", animal = Animal.bear, pattern = Pattern.suit, fur = "A8704A", fur2 = "1F8A63", eye = "FFFFFF", pupil = "160C07", pupilSize = 0.75f, eyeSize = 0.9f, inner = "D9B48C", nose = true, accent = "E0A03A", accessory = Accessory.cape, accessoryColor = "E8702A", chub = 1.24f, word = "BOOM!", hero = Power.quake },
        new Style { id = "duskclaw", name = "Duskclaw", animal = Animal.cat, pattern = Pattern.hood, fur = "8D8797", fur2 = "1E1B2B", eye = "7CF0B4", pupil = "10131A", pupilSize = 0.5f, inner = "4A3F6B", accent = "7A4FE0", accessory = Accessory.cape, accessoryColor = "5038B0", word = "POOF!", hero = Power.shadow },
        new Style { id = "novahound", name = "Novahound", animal = Animal.dog, pattern = Pattern.suit, fur = "FFF4E2", fur2 = "0F8B8D", eye = "FFFFFF", pupil = "1B110B", pupilSize = 0.78f, outline = "CDB79C", inner = "A86A3D", nose = true, accent = "FFC933", accessory = Accessory.cape, accessoryColor = "F0569A", word = "TA-DA!", hero = Power.stars },
    };
    public bool IsBuiltin => Builtins.Any(b => b.id == id);
    /// The plain cats, in the order the playground walks through them.
    public static readonly Style[] Cats = Builtins.Where(s => s.animal == Animal.cat && s.hero == Power.none && s.accessory != Accessory.santa).ToArray();
    public Style NextCat => Cats[(Array.FindIndex(Cats, c => c.id == id) + 1) % Cats.Length];
    public Style Copy() => (Style)MemberwiseClone();

    static readonly FieldInfo[] Fields = typeof(Style).GetFields(BindingFlags.Public | BindingFlags.Instance);
    /// Every setting in one string: used to compare styles and to name cached pictures.
    public string Key => string.Join("|", Fields.Select(f => Convert.ToString(f.GetValue(this), System.Globalization.CultureInfo.InvariantCulture)));

    public Dictionary<string, object> ToJson()
    {
        var d = new Dictionary<string, object>();
        foreach (var f in Fields)
        {
            var v = f.GetValue(this);
            if (v == null) continue;
            d[f.Name] = v is Pattern p ? (int)p : v is Enum ? v.ToString() : v;
        }
        return d;
    }
    public static Style FromJson(JsonElement d)
    {
        var s = new Style();
        foreach (var f in Fields)
        {
            if (!d.TryGetProperty(f.Name, out var v) || v.ValueKind == JsonValueKind.Null) continue;
            if (f.FieldType.IsEnum) { var e = Enum.Parse(f.FieldType, v.ToString()); if (Enum.IsDefined(f.FieldType, e)) f.SetValue(s, e); }
            else if (f.FieldType == typeof(float)) { var x = v.GetSingle(); if (float.IsFinite(x)) f.SetValue(s, x); }
            else if (f.FieldType == typeof(bool)) f.SetValue(s, v.GetBoolean());
            else f.SetValue(s, v.GetString());
        }
        return s;
    }

    static readonly Random R = new Random();
    static double In(double a, double b) => a + (b - a) * R.NextDouble();
    static T Pick<T>(params T[] l) => l[R.Next(l.Length)];
    public static Style Surprise()
    {
        var s = new Style { name = Pick("Biscuit", "Pixel", "Mochi", "Noodle", "Waffles", "Pickle", "Comet", "Olive", "Tofu", "Ziggy"), animal = Pick(Animal.cat, Animal.cat, Animal.cat, Animal.fox, Animal.bunny, Animal.bear, Animal.dog) };
        s.word = Word(s.animal); s.pattern = (Pattern)R.Next(6);
        double h = In(0, 1); bool dark = R.Next(2) == 0;
        s.fur = Hsb(h, In(0.15, 0.7), dark ? In(0.1, 0.35) : In(0.75, 1));
        s.fur2 = Hsb(h + In(-0.08, 0.08), In(0.2, 0.7), dark ? In(0.6, 1) : In(0.3, 0.6));
        s.eye = Hsb(h + 0.5, 0.65, 0.95); s.pupil = "101010"; s.pupilSize = (float)In(0.6, 0.85);
        s.inner = Hsb(0.98, 0.3, 0.92); s.nose = R.Next(2) == 0; s.accent = s.eye;
        s.accessory = (Accessory)R.Next(5); s.accessoryColor = Hsb(h + 0.35, 0.75, 0.85);
        s.chub = (float)In(0.88, 1.22); s.head = (float)In(0.9, 1.15); s.ears = (float)In(0.8, 1.25); s.tail = (float)In(0.7, 1.2);
        s.fluff = s.animal == Animal.fox ? 2.4f : (float)In(0.9, 1.9);
        return s;
    }
    static string Hsb(double h, double s, double b)
    {
        h = (h - Math.Floor(h)) * 6;
        double F(double n) { double k = (n + h) % 6; return b - b * s * Math.Max(0, Math.Min(Math.Min(k, 4 - k), 1)); }
        return Hex((int)Math.Round(F(5) * 255), (int)Math.Round(F(3) * 255), (int)Math.Round(F(1) * 255));
    }
    public static string Hex(int r, int g, int b) => $"{r:X2}{g:X2}{b:X2}";
    public static SKColor Rgb(string hex, double alpha = 1)
    {
        int.TryParse(hex, System.Globalization.NumberStyles.HexNumber, null, out var v);
        return new SKColor((byte)(v >> 16), (byte)(v >> 8), (byte)v, (byte)(Math.Clamp(alpha, 0, 1) * 255));
    }
    public static V4 Vec(string hex) { var c = Rgb(hex); return new V4(c.Red / 255f, c.Green / 255f, c.Blue / 255f, 1); }
}
