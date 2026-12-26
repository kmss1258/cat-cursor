//! The pretend desktop in the playground: files to drag, open, rename and throw away.
pub const TAGS: [(&str, u32); 7] = [("Red", 0xF0484E), ("Orange", 0xF5A623), ("Yellow", 0xF7D925), ("Green", 0x47D860), ("Blue", 0x3B8DF7), ("Purple", 0xB14BEA), ("Gray", 0x979799)];
fn today() -> String {
    let [y, m, d, w] = crate::os::today(); let of = |l: &str, n: i32| l.split(' ').nth(n as usize).unwrap_or_default().to_string();
    format!("{}, {} {d}, {y}", of("Sunday Monday Tuesday Wednesday Thursday Friday Saturday", w), of("January February March April May June July August September October November December", m - 1))
}
#[derive(Clone)]
pub struct Doc { pub id: u32, pub name: String, pub text: String, pub x: f32, pub y: f32, pub tag: Option<usize> }
pub struct Pane { pub doc: u32, pub info: bool, pub x: f32, pub y: f32, pub shut: bool }
pub struct Desk { pub docs: Vec<Doc>, pub panes: Vec<Pane>, pub picked: Option<u32>, pub renaming: Option<(u32, String)>, pub born: String, next: u32 }
impl Default for Desk {
    fn default() -> Desk { Desk { docs: vec![Doc { id: 0, name: "meow.txt".into(), text: "meow\nmeow meow\nmeow meow meow\n\nTo do\n1. Nap\n2. Catch the yarn\n3. Nap again".into(), x: 834.0, y: 87.0, tag: None }], panes: vec![], picked: None, renaming: None, born: today(), next: 1 } }
}
impl Desk {
    pub fn doc(&mut self, id: u32) -> Option<&mut Doc> { self.docs.iter_mut().find(|d| d.id == id) }
    pub fn done(&mut self) { (self.picked, self.renaming) = (None, None); }
    pub fn pick(&mut self, id: u32) { self.picked = Some(id); if self.renaming.as_ref().is_some_and(|r| r.0 != id) { self.renaming = None; } }
    pub fn open(&mut self, doc: u32, info: bool) {
        let n = (self.panes.len() % 5) as f32 * 22.0;
        let p = match self.panes.iter().position(|p| p.doc == doc && p.info == info) { Some(i) => self.panes.remove(i), None => Pane { doc, info, x: 440.0 + n, y: 300.0 + n, shut: false } };
        self.panes.push(p);
    }
    pub fn trash(&mut self, id: u32) { self.panes.retain(|p| p.doc != id); self.docs.retain(|d| d.id != id); }
    pub fn duplicate(&mut self, id: u32) {
        let Some(d) = self.doc(id).cloned() else { return }; let (base, ext) = d.name.split_at(d.name.rfind('.').unwrap_or(d.name.len()));
        let mut name = format!("{base} copy{ext}"); let mut n = 2; while self.docs.iter().any(|x| x.name == name) { name = format!("{base} copy {n}{ext}"); n += 1; }
        self.docs.push(Doc { id: self.next, name, y: if d.y > 460.0 { d.y - 110.0 } else { d.y + 110.0 }, ..d.clone() }); self.picked = Some(self.next); self.next += 1;
    }
}
