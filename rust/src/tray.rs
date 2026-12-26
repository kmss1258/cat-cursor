//! The icon in the corner of the screen and its menu.
use tiny_skia::Pixmap;

use crate::app::{Door, Say, plain};
use crate::gpu::Fail;

/// What the menu shows.
#[derive(Clone, PartialEq, Default)]
pub struct Menu { pub on: bool, pub yarn: bool, pub sounds: bool, pub styles: Vec<(String, String)>, pub chosen: String }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Do { Flip, Yarn, Sounds, Open, Customize, Quit }
impl Do { fn say(self) -> Say { match self { Do::Flip => Say::Flip, Do::Yarn => Say::Yarn, Do::Sounds => Say::Sounds, Do::Open => Say::Open(None), Do::Customize => Say::Open(Some(3)), Do::Quit => Say::Quit } } }
/// One line of it. `Check` says whether there is a tick.
enum Line { Item(&'static str, Do, bool), Check(&'static str, Do, bool), Styles, Gap }
impl Menu {
    fn lines(&self) -> [Line; 9] {
        use Line::*;
        [Item(if self.on { "Turn off" } else { "Turn on" }, Do::Flip, true), Gap, Styles, Item(if self.yarn { "Put the yarn away" } else { "Throw a ball of yarn" }, Do::Yarn, self.on), Check("Sound effects", Do::Sounds, self.sounds), Gap, Item("Open Cat Cursor", Do::Open, true), Item("Customize…", Do::Customize, true), Item("Quit Cat Cursor", Do::Quit, true)]
    }
}

#[cfg(target_os = "linux")]
mod own {
    use ksni::blocking::{Handle, TrayMethods};
    use ksni::menu::{CheckmarkItem, MenuItem, RadioGroup, RadioItem, StandardItem, Submenu};
    use super::*;
    struct Corner { door: Door, menu: Menu, icon: Vec<ksni::Icon> }
    impl Corner { fn say(&self, s: Say) { _ = self.door.send_event(s); } }
    impl ksni::Tray for Corner {
        fn id(&self) -> String { "cat-cursor".into() }
        fn title(&self) -> String { "Cat Cursor".into() }
        fn tool_tip(&self) -> ksni::ToolTip { ksni::ToolTip { title: "Cat Cursor".into(), ..Default::default() } }
        fn icon_pixmap(&self) -> Vec<ksni::Icon> { self.icon.clone() }
        fn activate(&mut self, _: i32, _: i32, _: Option<String>) { self.say(Say::Open(None)); }
        fn menu(&self) -> Vec<MenuItem<Self>> {
            self.menu.lines().into_iter().map(|l| match l {
                Line::Item(t, d, enabled) => StandardItem { label: t.into(), enabled, shortcut: if d == Do::Flip { vec![["Control", "Alt", "Shift", "c"].map(Into::into).into()] } else { vec![] }, activate: Box::new(move |c: &mut Self, _| c.say(d.say())), ..Default::default() }.into(),
                Line::Check(t, d, checked) => CheckmarkItem { label: t.into(), checked, activate: Box::new(move |c: &mut Self, _| c.say(d.say())), ..Default::default() }.into(),
                Line::Styles => { let l = &self.menu.styles; let options = l.iter().map(|s| RadioItem { label: s.1.replace('_', "__"), ..Default::default() }).collect(); let selected = l.iter().position(|s| s.0 == self.menu.chosen).unwrap_or(0);
                    Submenu { label: "Style".into(), submenu: vec![RadioGroup { selected, options, select: Box::new(|c: &mut Self, n, _| if let Some(s) = c.menu.styles.get(n) { c.say(Say::Style(s.0.clone())); }) }.into()], ..Default::default() }.into() }
                Line::Gap => MenuItem::Separator,
            }).collect()
        }
    }
    pub struct Tray(Handle<Corner>);
    impl Tray {
        /// The panel may start later than this program does, so its absence is no failure.
        pub fn new(door: Door) -> Result<Tray, Fail> { Ok(Tray(Corner { door, menu: Menu::default(), icon: vec![] }.assume_sni_available(true).spawn()?)) }
        pub fn icon(&mut self, p: &Pixmap) { let data = plain(p).chunks_exact(4).flat_map(|c| [c[3], c[0], c[1], c[2]]).collect(); let i = ksni::Icon { width: p.width() as i32, height: p.height() as i32, data }; self.0.update(|c| c.icon = vec![i]); }
        pub fn menu(&mut self, m: &Menu) { let m = m.clone(); self.0.update(|c| c.menu = m); }
    }
}
pub use own::Tray;
