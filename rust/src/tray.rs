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
#[cfg(not(target_os = "linux"))]
mod own {
    use tray_icon::menu::accelerator::{Accelerator, Code, Modifiers};
    use tray_icon::menu::{CheckMenuItem, IsMenuItem, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
    use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
    use super::*;
    const ALL: [Do; 6] = [Do::Flip, Do::Yarn, Do::Sounds, Do::Open, Do::Customize, Do::Quit];
    pub struct Tray(TrayIcon);
    impl Tray {
        pub fn new(door: Door) -> Result<Tray, Fail> {
            let d = door.clone(); MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |e: MenuEvent| { let id = &e.id().0; _ = match id.strip_prefix("style ") { Some(s) => d.send_event(Say::Style(s.into())), None => ALL.iter().find(|a| format!("{a:?}") == *id).map_or(Ok(()), |a| d.send_event(a.say())) }; })));
            // On a Mac a click always opens the menu.
            if cfg!(windows) { TrayIconEvent::set_event_handler(Some(move |e| if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e { _ = door.send_event(Say::Open(None)); })); }
            Ok(Tray(TrayIconBuilder::new().with_tooltip("Cat Cursor").with_menu_on_left_click(cfg!(target_os = "macos")).build()?))
        }
        pub fn icon(&mut self, p: &Pixmap) { _ = self.0.set_icon(Icon::from_rgba(plain(p), p.width(), p.height()).ok()); }
        pub fn menu(&mut self, m: &Menu) {
            let all = tray_icon::menu::Menu::new(); let id = |d: Do| format!("{d:?}"); let clean = |s: &str| s.replace('&', "&&");
            for l in m.lines() {
                let i: Box<dyn IsMenuItem> = match l {
                    Line::Item(t, d, on) => Box::new(MenuItem::with_id(id(d), t, on, (d == Do::Flip).then(|| Accelerator::new(Modifiers::CONTROL | Modifiers::ALT | if cfg!(windows) { Modifiers::SHIFT } else { Modifiers::META }, Code::KeyC)))),
                    Line::Check(t, d, on) => Box::new(CheckMenuItem::with_id(id(d), t, true, on, None)), Line::Gap => Box::new(PredefinedMenuItem::separator()),
                    Line::Styles => { let s = Submenu::new("Style", true); for (id, name) in &m.styles { _ = s.append(&CheckMenuItem::with_id(format!("style {id}"), clean(name), true, *id == m.chosen, None)); } Box::new(s) }
                };
                _ = all.append(&*i);
            }
            self.0.set_menu(Some(Box::new(all)));
        }
    }
}
pub use own::Tray;
