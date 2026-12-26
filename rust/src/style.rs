use std::sync::LazyLock;

use serde_json::{Map, Value};

use crate::maths::*;

/// Fieldless enums whose names are written to styles.json. The Mac app's file uses the same names.
macro_rules! names { ($($e:ident { $($v:ident = $n:literal / $l:literal),* })*) => { $(
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum $e { $($v),* }
    impl $e {
        pub const ALL: &'static [$e] = &[$($e::$v),*];
        pub fn name(self) -> &'static str { [$($n),*][self as usize] }
        pub fn label(self) -> &'static str { [$($l),*][self as usize] }
        fn read(v: &Value) -> Option<$e> { match v { Value::String(s) => Self::ALL.iter().copied().find(|e| e.name() == s), _ => Self::ALL.get(v.as_u64()? as usize).copied() } }
    } )* } }
names! {
    Animal { Cat = "cat" / "Cat", Fox = "fox" / "Fox", Bunny = "bunny" / "Bunny", Bear = "bear" / "Bear", Dog = "dog" / "Dog", Picture = "picture" / "Picture / emoji", Chibi = "chibi" / "Chibi" }
    Pattern { Solid = "solid" / "Solid", Tabby = "tabby" / "Tabby stripes", Tuxedo = "tuxedo" / "Tuxedo", Patches = "patches" / "Patches", Points = "points" / "Dark points", Spots = "spots" / "Spots", Suit = "suit" / "Hero suit and mask", Hood = "hood" / "Hero suit and hood" }
    Accessory { None = "none" / "None", Collar = "collar" / "Collar and bell", Bow = "bow" / "Bow", Santa = "santa" / "Santa hat", Cape = "cape" / "Cape" }
    Power { None = "none" / "None", Lightning = "lightning" / "Lightning", Fire = "fire" / "Fire", Ice = "ice" / "Ice", Quake = "quake" / "Earthquake", Shadow = "shadow" / "Shadow", Stars = "stars" / "Stardust" }
}

/// A colour, 0xRRGGBB; "RRGGBB" in the file.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rgb(pub u32);
impl Rgb {
    pub fn bytes(self) -> [u8; 3] { [(self.0 >> 16) as u8, (self.0 >> 8) as u8, self.0 as u8] }
    pub fn vec(self) -> V4 { let [r, g, b] = self.bytes(); [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0] }
    pub fn of(b: [u8; 3]) -> Rgb { Rgb((b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32) }
}

/// How one kind of setting is written and read. A value that makes no sense is an error, so a broken file is never half used.
trait Field: Sized { fn put(&self) -> Value; fn get(v: &Value) -> Option<Self>; }
impl Field for String { fn put(&self) -> Value { self.as_str().into() } fn get(v: &Value) -> Option<Self> { v.as_str().map(Into::into) } }
impl Field for Option<String> { fn put(&self) -> Value { self.as_deref().map_or(Value::Null, Into::into) } fn get(v: &Value) -> Option<Self> { v.as_str().map(|s| Some(s.into())) } }
impl Field for bool { fn put(&self) -> Value { (*self).into() } fn get(v: &Value) -> Option<Self> { v.as_bool() } }
impl Field for f32 { fn put(&self) -> Value { ((*self as f64 * 1e6).round() / 1e6).into() } fn get(v: &Value) -> Option<Self> { v.as_f64().map(|x| x as f32).filter(|x| x.is_finite()) } }
impl Field for Rgb { fn put(&self) -> Value { format!("{:06X}", self.0).into() } fn get(v: &Value) -> Option<Self> { Some(Rgb(u32::from_str_radix(v.as_str()?, 16).unwrap_or(0) & 0xFFFFFF)) } }
impl Field for Animal { fn put(&self) -> Value { self.name().into() } fn get(v: &Value) -> Option<Self> { Self::read(v) } }
impl Field for Accessory { fn put(&self) -> Value { self.name().into() } fn get(v: &Value) -> Option<Self> { Self::read(v) } }
impl Field for Power { fn put(&self) -> Value { self.name().into() } fn get(v: &Value) -> Option<Self> { Self::read(v) } }
impl Field for Pattern { fn put(&self) -> Value { (*self as u32).into() } fn get(v: &Value) -> Option<Self> { Self::read(v) } }

macro_rules! style { ($($f:ident / $n:literal : $t:ty = $d:expr),* $(,)?) => {
    /// Everything that makes one character look different from another.
    #[derive(Clone, PartialEq, Debug)]
    pub struct Style { $(pub $f: $t),* }
    impl Default for Style { fn default() -> Style { Style { $($f: $d),* } } }
    impl Style {
        pub fn to_json(&self) -> Value { let mut m = Map::new(); $(let v = self.$f.put(); if !v.is_null() { m.insert($n.into(), v); })* Value::Object(m) }
        pub fn from_json(v: &Value) -> Option<Style> {
            let m = v.as_object()?; let mut s = Style { id: new_id(), ..Default::default() };
            $(if let Some(v) = m.get($n).filter(|v| !v.is_null()) { s.$f = <$t as Field>::get(v)?; })*
            Some(s)
        }
    } } }
style! {
    id / "id": String = String::new(), name / "name": String = "Midnight".into(), animal / "animal": Animal = Animal::Cat, pattern / "pattern": Pattern = Pattern::Solid,
    fur / "fur": Rgb = Rgb(0x050505), fur2 / "fur2": Rgb = Rgb(0x2A2A2A), eye / "eye": Rgb = Rgb(0xE5B437), pupil / "pupil": Rgb = Rgb(0x050505),
    pupil_size / "pupilSize": f32 = 0.68, eye_size / "eyeSize": f32 = 1.0, outline / "outline": Rgb = Rgb(0xFAFAF7), outline_width / "outlineWidth": f32 = 1.0,
    inner / "inner": Rgb = Rgb(0x161616), nose / "nose": bool = false, accent / "accent": Rgb = Rgb(0xE5B437),
    accessory / "accessory": Accessory = Accessory::None, accessory_color / "accessoryColor": Rgb = Rgb(0xD8392F),
    chub / "chub": f32 = 1.0, head / "head": f32 = 1.0, ears / "ears": f32 = 1.0, tail / "tail": f32 = 1.0, fluff / "fluff": f32 = 1.0,
    word / "word": String = "MEOW!".into(), emoji / "emoji": String = "\u{1F438}".into(), image_file / "imageFile": Option<String> = None, hero / "hero": Power = Power::None,
}

pub fn new_id() -> String { format!("{:08X}-{:04X}-4{:03X}-A{:03X}-{:08X}{:04X}", below(1 << 32), below(1 << 16), below(1 << 12), below(1 << 12), below(1 << 32), below(1 << 16)) }

macro_rules! st { ($id:literal, $name:literal $(, $f:ident: $v:expr)*) => {{ #[allow(unused_mut)] let mut s = Style { id: $id.into(), name: $name.into(), ..Default::default() }; $(st!(@ s $f $v);)* s }};
    (@ $s:ident word $v:expr) => { $s.word = $v.into() };
    (@ $s:ident $f:ident $v:literal) => { $s.$f = Lit($v).into() };
    (@ $s:ident $f:ident $v:expr) => { $s.$f = $v }; }
/// Lets the table below write a colour as 0xRRGGBB, a size as 1.2 and a switch as true.
struct Lit<T>(T);
impl From<Lit<u32>> for Rgb { fn from(l: Lit<u32>) -> Rgb { Rgb(l.0) } }
impl From<Lit<f32>> for f32 { fn from(l: Lit<f32>) -> f32 { l.0 } }
impl From<Lit<bool>> for bool { fn from(l: Lit<bool>) -> bool { l.0 } }

pub static BUILTINS: LazyLock<Vec<Style>> = LazyLock::new(|| {
    use {Accessory::*, Animal::*, Pattern::*};
    vec![
        st!("midnight", "Midnight"),
        st!("marmalade", "Marmalade", pattern: Tabby, fur: 0xF08C2E, fur2: 0xB9531A, eye: 0xFFFFFF, pupil: 0x1A1210, pupil_size: 0.84, inner: 0xF6B07A),
        st!("tuxedo", "Tuxedo", pattern: Tuxedo, fur: 0x17181C, fur2: 0xFBFAF6, eye: 0x8CCB5E, pupil: 0x0B0B0B, pupil_size: 0.7, outline: 0xD9DCE3, inner: 0xE9A7A7, nose: true, accessory: Bow),
        st!("calico", "Calico", pattern: Patches, fur: 0xFBF5EA, fur2: 0xE58A3A, eye: 0x5B9E6B, pupil: 0x171310, pupil_size: 0.74, outline: 0xC9BBA6, inner: 0xF2B6AC, nose: true),
        st!("siamese", "Siamese", pattern: Points, fur: 0xEFE2CC, fur2: 0x4A382F, eye: 0x6FB6E8, pupil: 0x14202B, pupil_size: 0.62, inner: 0x6B5145),
        st!("smoke", "Smoke", pattern: Tabby, fur: 0x8E97A3, fur2: 0x59626F, eye: 0xF2D24B, pupil: 0x15181C, pupil_size: 0.66, inner: 0xC8A3A6, nose: true, accessory: Collar, chub: 1.1),
        st!("snow", "Snow", fur: 0xFFFFFF, fur2: 0xF1ECE6, eye: 0x6CB8EE, pupil: 0x17324A, pupil_size: 0.6, outline: 0xCBD3DC, inner: 0xF6BFC4, nose: true),
        st!("russian", "Russian Blue", fur: 0x6F7F92, fur2: 0x55647A, eye: 0x86D06B, pupil: 0x10151B, pupil_size: 0.6, inner: 0xA7949F, nose: true, chub: 0.92, head: 0.96, ears: 1.12, tail: 1.08),
        st!("persian", "Persian", pattern: Points, fur: 0xF8EAD6, fur2: 0xD9B48A, eye: 0xE08B2C, pupil: 0x20140C, pupil_size: 0.66, eye_size: 1.12, outline: 0xCDB79C, inner: 0xEFC0AE, nose: true, chub: 1.26, head: 1.12, ears: 0.68, tail: 0.85, fluff: 2.6),
        st!("bengal", "Bengal", pattern: Spots, fur: 0xDDA25A, fur2: 0x5C3318, eye: 0xB7D95A, pupil: 0x1A120B, pupil_size: 0.6, inner: 0xE7B48F, nose: true, chub: 0.94, ears: 0.92, tail: 1.05),
        st!("fold", "Scottish Fold", pattern: Tabby, fur: 0xB9B4AE, fur2: 0x88827C, eye: 0xF0A93A, pupil: 0x18130F, pupil_size: 0.8, eye_size: 1.2, inner: 0xD9B3AE, nose: true, chub: 1.18, head: 1.12, ears: 0.5, fluff: 1.4),
        st!("moo", "Moo", pattern: Patches, fur: 0xFCFBF8, fur2: 0x17181C, eye: 0xF2CF4A, pupil: 0x101010, pupil_size: 0.7, outline: 0xC9CCD2, inner: 0xF0B4B4, nose: true),
        st!("mackerel", "Mackerel", pattern: Tabby, fur: 0xA58A6B, fur2: 0x4B3A2B, eye: 0x9CCB62, pupil: 0x15110C, pupil_size: 0.66, inner: 0xD2A58F, nose: true),
        st!("sphynx", "Sphynx", fur: 0xE9BFAE, fur2: 0xD29F8E, eye: 0x7FC7D9, pupil: 0x1A1717, pupil_size: 0.55, eye_size: 1.12, outline: 0xFAFAF7, inner: 0xD88F86, nose: true, chub: 0.84, ears: 1.42, tail: 1.1, fluff: 0.8),
        st!("tortie", "Tortie", pattern: Patches, fur: 0x2B211D, fur2: 0xC8702E, eye: 0xE9B93C, pupil: 0x120D0A, pupil_size: 0.68, inner: 0x6E4A3C, nose: true, tail: 1.05, fluff: 1.5),
        st!("fox", "Fox", animal: Fox, pattern: Tuxedo, fur: 0xE2642B, fur2: 0xFFF6EA, eye: 0x2A1712, pupil: 0x1A0E0A, pupil_size: 0.9, eye_size: 0.85, inner: 0x3A2019, nose: true, ears: 1.05, tail: 1.05, fluff: 2.6, word: "YIP!"),
        st!("bunny", "Bunny", animal: Bunny, fur: 0xFFF9F3, fur2: 0xF3DCD3, eye: 0x3A2B2B, pupil: 0x241919, pupil_size: 0.9, outline: 0xD9C6BF, inner: 0xF6B8BE, nose: true, accent: 0xF08CA0, word: "SQUEAK!"),
        st!("bear", "Bear", animal: Bear, fur: 0x8A5A3A, fur2: 0xD9B48C, eye: 0x20130C, pupil: 0x160C07, pupil_size: 0.9, eye_size: 0.8, inner: 0xD9B48C, nose: true, chub: 1.18, word: "ROAR!"),
        st!("puppy", "Puppy", animal: Dog, pattern: Patches, fur: 0xFFF4E2, fur2: 0xA86A3D, eye: 0x2A1B12, pupil: 0x1B110B, pupil_size: 0.9, outline: 0xCDB79C, inner: 0xA86A3D, nose: true, accessory: Collar, accessory_color: 0x3E8EDE, word: "WOOF!"),
        st!("santa", "Santa Paws", accessory: Santa),
        st!("frog", "Emoji", animal: Picture, word: "RIBBIT!"),
        // A chibi reads the colours its own way: fur = hair, fur2 = dress, inner = skin, accessory_color = sash; ears = hat size, tail = hair length.
        st!("fibi", "페비쵸비", animal: Chibi, fur: 0xF7DB8E, fur2: 0xFFFFFF, eye: 0xA98BE6, pupil: 0x3A2360, inner: 0xFFE6D8, accent: 0xF3B93F, accessory_color: 0x2E8AD6, word: "페비쵸비!"),
        st!("voltpaw", "Voltpaw", pattern: Hood, fur: 0xFFD9A0, fur2: 0x4B2A9B, eye: 0xFFFFFF, pupil: 0x1B1036, pupil_size: 0.72, inner: 0xFFC83D, nose: true, accent: 0x27C4F5, accessory: Cape, accessory_color: 0xFFC21F, word: "ZAP!", hero: Power::Lightning),
        st!("emberfox", "Emberfox", animal: Fox, pattern: Suit, fur: 0xE2642B, fur2: 0x2C2A33, eye: 0xFFFFFF, pupil: 0x1A0E0A, pupil_size: 0.75, eye_size: 0.95, inner: 0x3A2019, nose: true, accent: 0xFF7A1A, accessory: Cape, accessory_color: 0xE8352B, ears: 1.05, tail: 1.05, fluff: 2.6, word: "FWOOSH!", hero: Power::Fire),
        st!("frostbun", "Frostbun", animal: Bunny, pattern: Suit, fur: 0xFFFFFF, fur2: 0x3D8FD1, eye: 0xFFFFFF, pupil: 0x123A5E, pupil_size: 0.78, outline: 0xD3E6F2, inner: 0xA9DCF5, nose: true, accent: 0x5BC4F0, accessory: Cape, accessory_color: 0xBFEAFB, word: "BRRR!", hero: Power::Ice),
        st!("bouldor", "Bouldor", animal: Bear, pattern: Suit, fur: 0xA8704A, fur2: 0x1F8A63, eye: 0xFFFFFF, pupil: 0x160C07, pupil_size: 0.75, eye_size: 0.9, inner: 0xD9B48C, nose: true, accent: 0xE0A03A, accessory: Cape, accessory_color: 0xE8702A, chub: 1.24, word: "BOOM!", hero: Power::Quake),
        st!("duskclaw", "Duskclaw", pattern: Hood, fur: 0x8D8797, fur2: 0x1E1B2B, eye: 0x7CF0B4, pupil: 0x10131A, pupil_size: 0.5, inner: 0x4A3F6B, accent: 0x7A4FE0, accessory: Cape, accessory_color: 0x5038B0, word: "POOF!", hero: Power::Shadow),
        st!("novahound", "Novahound", animal: Dog, pattern: Suit, fur: 0xFFF4E2, fur2: 0x0F8B8D, eye: 0xFFFFFF, pupil: 0x1B110B, pupil_size: 0.78, outline: 0xCDB79C, inner: 0xA86A3D, nose: true, accent: 0xFFC933, accessory: Cape, accessory_color: 0xF0569A, word: "TA-DA!", hero: Power::Stars),
    ]
});

impl Style {
    pub fn builtin(id: &str) -> Option<&'static Style> { BUILTINS.iter().find(|s| s.id == id) }
    pub fn is_builtin(&self) -> bool { Style::builtin(&self.id).is_some() }
    pub fn is_chibi(&self) -> bool { self.animal == Animal::Chibi }
    /// The plain cats, in the order the playground walks through them.
    pub fn cats() -> impl Iterator<Item = &'static Style> { BUILTINS.iter().filter(|s| s.animal == Animal::Cat && s.hero == Power::None && s.accessory != Accessory::Santa) }
    pub fn next_cat(&self) -> &'static Style { Style::cats().skip_while(|c| c.id != self.id).nth(1).or_else(|| Style::cats().next()).unwrap() }

    pub fn surprise() -> Style {
        use Animal::*;
        let animal = pick(&[Cat, Cat, Cat, Fox, Bunny, Bear, Dog]);
        let (h, dark, r) = (random(0.0, 1.0), below(2) == 0, |a, b| random(a, b) as f32);
        let eye = hsb(h + 0.5, 0.65, 0.95);
        Style {
            id: new_id(), name: pick(&["Biscuit", "Pixel", "Mochi", "Noodle", "Waffles", "Pickle", "Comet", "Olive", "Tofu", "Ziggy"]).into(), animal, word: word(animal).into(), pattern: Pattern::ALL[below(6)],
            fur: hsb(h, random(0.15, 0.7), if dark { random(0.1, 0.35) } else { random(0.75, 1.0) }),
            fur2: hsb(h + random(-0.08, 0.08), random(0.2, 0.7), if dark { random(0.6, 1.0) } else { random(0.3, 0.6) }),
            eye, pupil: Rgb(0x101010), pupil_size: r(0.6, 0.85), inner: hsb(0.98, 0.3, 0.92), nose: below(2) == 0, accent: eye,
            accessory: Accessory::ALL[below(5)], accessory_color: hsb(h + 0.35, 0.75, 0.85),
            chub: r(0.88, 1.22), head: r(0.9, 1.15), ears: r(0.8, 1.25), tail: r(0.7, 1.2), fluff: if animal == Fox { 2.4 } else { r(0.9, 1.9) },
            ..Default::default()
        }
    }
}
pub fn word(a: Animal) -> &'static str { ["MEOW!", "YIP!", "SQUEAK!", "ROAR!", "WOOF!", "HEY!", "HI!"][a as usize] }

pub fn hsb(h: f64, s: f64, b: f64) -> Rgb {
    let h = (h - h.floor()) * 6.0;
    let f = |n: f64| { let k = (n + h) % 6.0; ((b - b * s * k.min(4.0 - k).min(1.0).max(0.0)) * 255.0).round() as u8 };
    Rgb::of([f(5.0), f(3.0), f(1.0)])
}
