import SwiftUI

/// What the window needs to know about the live cat. Written by the overlay only when something changes.
final class Live: ObservableObject {
    @Published var act = Act.idle
    @Published var volume: Float?          // set while the volume is being changed
    @Published var yarn = false            // the ball is out on the desktop
    @Published var tab = 0
    var volumeAt: CFTimeInterval = 0
}

private let ink = Color(nsColor: NSColor(hex: "555553")), rail = Color(nsColor: NSColor(hex: "DCDCDA"))
private func fig(_ size: CGFloat, _ w: Font.Weight = .medium) -> Font { .custom("Figtree", fixedSize: size).weight(w) }
private extension View {
    /// Places the centre of a view in the 880 x 880 design.
    func at(_ x: CGFloat, _ y: CGFloat, _ k: CGFloat) -> some View { position(x: x * k, y: y * k) }
    func size(_ w: CGFloat, _ h: CGFloat, _ k: CGFloat) -> some View { frame(width: w * k, height: h * k) }
}

// MARK: - Window

/// Every screen is drawn for 880 x 880 points; k stretches it to the real window.
struct Root: View {
    @ObservedObject var model: Model
    let overlay: Overlay
    @ObservedObject var live: Live
    @StateObject private var player = Player()
    @StateObject private var desk = Desk()
    @Namespace private var pill

    var body: some View {
        GeometryReader { g in
            let k = min(g.size.width, g.size.height) / 880
            ZStack {
                page
                switch live.tab {
                case 1: SpriteSheet(model: model, k: k)
                case 2: Mechanism(model: model, player: player, k: k)
                case 3: Studio(model: model).padding(.top, 58 * k)
                default: Playground(model: model, overlay: overlay, live: live, desk: desk, k: k)
                }
                header(k)
            }.frame(width: 880 * k, height: 880 * k).frame(maxWidth: .infinity, maxHeight: .infinity)
        }.background(page).preferredColorScheme(.light)
    }

    private func header(_ k: CGFloat) -> some View {
        ZStack {
            HStack(spacing: 8 * k) {
                Image(nsImage: Still.logo(model.current, px: 120).map { NSImage(cgImage: $0, size: NSSize(width: 30, height: 30)) } ?? NSImage()).resizable().size(30, 30, k).accessibilityHidden(true)
                Text("Cat cursor").font(fig(16.5 * k, .bold))
            }.fixedSize().frame(maxWidth: .infinity, alignment: .leading).padding(.leading, max(84, 84 * k)).at(440, 28.5, k)
            HStack(spacing: 0) {
                ForEach(Array(["Playground", "Sprite sheet", "Mechanism", "Customize"].enumerated()), id: \.0) { i, t in
                    let on = live.tab == i
                    Button { withAnimation(.snappy(duration: 0.22)) { live.tab = i } } label: {
                        Text(t).font(fig(13 * k, on ? .bold : .medium)).foregroundStyle(on ? .black : ink).padding(.horizontal, 12.5 * k).frame(height: 32 * k)
                            .background { if on { Capsule().fill(card).matchedGeometryEffect(id: "tab", in: pill) } }.contentShape(Capsule())
                    }.buttonStyle(.plain).accessibilityAddTraits(on ? .isSelected : [])
                }
            }.padding(2.5 * k).background(Capsule().fill(rail)).fixedSize().frame(maxWidth: .infinity, alignment: .trailing).padding(.trailing, 13 * k).at(440, 28.5, k)
        }
    }
}

// MARK: - Playing a move

/// Changes many times a second, so only the few views that show it listen to it.
final class Counter: ObservableObject { @Published var frame = 0 }

/// Plays one move frame by frame.
final class Player: ObservableObject {
    @Published var act = Act.walk { didSet { pos = 0; frame = 0 } }
    @Published var heading = Clip.facing
    let counter = Counter()
    private(set) var frame: Int { get { counter.frame } set { if counter.frame != newValue { counter.frame = newValue } } }
    @Published var playing = true
    @Published var speed = 1.0
    @Published var bones = false
    private var pos = 0.0                    // in frames
    let anim = Animator()

    init(_ a: Act = .walk) { act = a; anim.loudness = Clip.quiet }
    func show(_ n: Int) { playing = false; let c = act.frames; pos = Double(((n % c) + c) % c); frame = Int(pos) }
    func tick(_ dt: Double) {
        if playing {
            pos = (pos + dt * speed * Double(act.frames) / Double(act.seconds)).truncatingRemainder(dividingBy: Double(act.frames))
            frame = Int(pos)
        }
        anim.heading = heading; anim.cel = Clip.of(act, heading).at(pos)
    }
}

struct Reel: NSViewRepresentable {
    let player: Player, model: Model
    var style: Style?
    final class Host: NSView {
        let cat = CatView(frame: .zero); var link: CADisplayLink?, last: CFTimeInterval = 0, player: Player!, model: Model!, style: Style?
        override init(frame: NSRect) { super.init(frame: frame); addSubview(cat) }
        required init?(coder: NSCoder) { fatalError() }
        override func layout() { super.layout(); cat.frame = bounds }
        override func hitTest(_ p: NSPoint) -> NSView? { nil }
        override func viewDidMoveToWindow() {
            link?.invalidate(); link = nil
            if window != nil { link = displayLink(target: self, selector: #selector(tick(_:))); link?.add(to: .main, forMode: .common) }
        }
        @objc func tick(_ l: CADisplayLink) {
            let dt = last == 0 ? 0 : min(0.05, l.timestamp - last); last = l.timestamp
            player.tick(dt); cat.render(player.anim, style ?? model.current, bones: player.bones)
        }
    }
    func makeNSView(context: Context) -> Host { let h = Host(frame: .zero); h.player = player; h.model = model; h.style = style; return h }
    func updateNSView(_ v: Host, context: Context) { v.player = player; v.style = style }
}

/// A cat standing with its feet on (x, y).
private extension View {
    func feet(_ x: CGFloat, _ y: CGFloat, _ s: CGFloat, _ k: CGFloat) -> some View { size(240 * s, 220 * s, k).at(x, y - (110 - 58) * s, k) }
}
private func still(_ s: Style, _ a: Act, _ n: Int, _ scale: CGFloat) -> Image { Image(nsImage: Thumbs.frame(s, a, n, scale)).resizable() }

// MARK: - Playground

private struct Cell: Identifiable {
    let id: String, act: Act, frame: Int
    static let all = [Cell(id: "Move", act: .walk, frame: 4), Cell(id: "Left click", act: .leftPaw, frame: 4), Cell(id: "Right click", act: .rightPaw, frame: 4), Cell(id: "Middle click", act: .bothPaws, frame: 5), Cell(id: "Drag yarn", act: .drag, frame: 3), Cell(id: "Load", act: .loading, frame: 3),
                      Cell(id: "Scroll", act: .roll, frame: 1), Cell(id: "Volume", act: .meow, frame: 9), Cell(id: "Shake gently", act: .purr, frame: 1), Cell(id: "Shake hard", act: .fall, frame: 27), Cell(id: "Rest", act: .sleep, frame: 10)]
    static func name(_ a: Act) -> String {
        switch a {
        case .idle, .walk, .run, .stretch, .wake: return "Move"
        case .sit, .lie, .sleep: return "Rest"
        default: return all.first { $0.act == a }!.id
        }
    }
}

private struct Pie: Shape {
    var part: CGFloat
    var animatableData: CGFloat { get { part } set { part = newValue } }
    func path(in r: CGRect) -> Path {
        guard part < 1 else { return Path(ellipseIn: r) }
        var p = Path(); p.move(to: .zero); p.addArc(center: .zero, radius: 1, startAngle: .degrees(-90), endAngle: .degrees(-90 + 360 * part), clockwise: false); p.closeSubpath()
        return p.applying(CGAffineTransform(translationX: r.midX, y: r.midY).scaledBy(x: r.width / 2, y: r.height / 2))
    }
}

struct Playground: View {
    @ObservedObject var model: Model
    let overlay: Overlay
    @ObservedObject var live: Live
    @ObservedObject var desk: Desk
    let k: CGFloat
    @StateObject private var player = Player(.walk)
    @State private var loaded: CGFloat = 0

    var body: some View {
        let on = model.enabled ? Cell.name(live.act) : ""
        ZStack {
            page.contentShape(Rectangle()).onTapGesture { desk.done() }
            ForEach(Array(Cell.all.enumerated()), id: \.1.id) { i, c in cell(c, i, c.id == on) }
            next
            if !live.yarn { BallView { p in overlay.yarn.take(at: p) }.size(64, 64, k).at(650, 480, k).help("Drag the yarn. Right-click it on the desktop to put it back.") }
            if let v = live.volume { VolumeBar(v: CGFloat(v), k: k).at(62, 367, k).transition(.opacity) }
            ForEach(desk.docs) { DocView(desk: desk, doc: $0, k: k) }
            ForEach(desk.panes) { PaneView(desk: desk, pane: $0, k: k) }
            if !model.enabled { Button("Turn the cat on") { model.enabled = true }.buttonStyle(BigPill(k: k, on: true)).fixedSize().at(440, 340, k) } else { Badge(k: k).allowsHitTesting(false) }
        }
        .animation(.easeOut(duration: 0.2), value: live.volume == nil)
        .onChange(of: live.act, initial: true) { _, a in
            player.act = a == .idle || a == .run ? .walk : a; player.heading = a == .fall ? Clip.flat : Clip.facing
            loaded = 0; if a == .loading { withAnimation(.linear(duration: Overlay.loadTime)) { loaded = 1 } }
        }
    }

    private func spot(_ i: Int) -> CGPoint { CGPoint(x: 80 + 143.6 * CGFloat(i % 6), y: i < 6 ? 698 : 797) }
    private func label(_ t: String, _ p: CGPoint, _ on: Bool) -> some View { Text(t).font(fig(11.5 * k, on ? .bold : .medium)).foregroundStyle(on ? .black : ink).lineLimit(1).at(p.x, p.y + 20, k) }
    private func cell(_ c: Cell, _ i: Int, _ on: Bool) -> some View {
        let p = spot(i), load = c.act == .loading
        return ZStack {
            if load { Ellipse().fill(rail).size(71, 24, k).at(p.x, p.y - 3, k).opacity(on ? 1 : 0) }
            Group { if load { Pie(part: loaded).fill(gold) } else { Ellipse().fill(gold) } }.size(71, 24, k).at(p.x, p.y - 3, k).opacity(on ? 1 : 0).animation(.easeOut(duration: 0.25), value: on)
            if on { Reel(player: player, model: model).feet(p.x, p.y, 0.5, k) } else { still(model.current, c.act, c.frame, 0.5).feet(p.x, p.y, 0.5, k) }
            label(c.id, p, on)
            Button { act(c) } label: { Color.clear.contentShape(Rectangle()) }.buttonStyle(.plain).size(120, 92, k).at(p.x, p.y - 18, k).accessibilityLabel(c.id).help("Show what the cat does")
        }
    }
    private func act(_ c: Cell) {
        desk.done()
        if c.act == .walk { return }
        if c.act == .drag { overlay.yarn.toss(from: NSEvent.mouseLocation) } else { overlay.demo(c.act) }
    }
    /// The last place always holds another cat to switch to.
    private var next: some View {
        let s = model.current.nextCat, p = spot(11)
        return ZStack {
            still(s, .idle, 0, 0.5).feet(p.x, p.y, 0.5, k)
            label(s.name, p, false)
            Button { model.selected = s.id } label: { Color.clear.contentShape(Rectangle()) }.buttonStyle(.plain).size(120, 92, k).at(p.x, p.y - 18, k).accessibilityLabel("Switch to \(s.name)")
        }
    }
}

private struct VolumeBar: View {
    let v: CGFloat, k: CGFloat
    var body: some View {
        ZStack(alignment: .bottom) {
            card
            gold.frame(height: 280 * k * v).animation(.easeOut(duration: 0.12), value: v)
            Image(systemName: v == 0 ? "speaker.slash.fill" : "speaker.wave.2.fill").font(.system(size: 13 * k)).foregroundStyle(.black).padding(.bottom, 11 * k)
        }.size(38, 280, k).clipShape(Capsule()).shadow(color: .black.opacity(0.1), radius: 10 * k, y: 3 * k).accessibilityLabel("Volume \(Int(v * 100)) percent")
    }
}

/// The ball of yarn while it is at home. Picking it up hands it to the overlay, so it can be thrown anywhere.
private struct BallView: NSViewRepresentable {
    let grab: (CGPoint) -> Void
    func makeNSView(context: Context) -> YarnView { let v = YarnView(frame: .zero); v.onGrab = { grab(NSEvent.mouseLocation) }; return v }
    func updateNSView(_ v: YarnView, context: Context) {}
}

/// A small mouse beside the pointer that shows which button is down.
private struct Badge: NSViewRepresentable {
    let k: CGFloat
    final class Host: NSView {
        let mark = Mark(); var link: CADisplayLink?, k: CGFloat = 1
        override init(frame: NSRect) { super.init(frame: frame); addSubview(mark) }
        required init?(coder: NSCoder) { fatalError() }
        override func hitTest(_ p: NSPoint) -> NSView? { nil }
        override func viewDidMoveToWindow() {
            link?.invalidate(); link = nil
            if window != nil { link = displayLink(target: self, selector: #selector(tick)); link?.add(to: .main, forMode: .common) }
        }
        @objc func tick() {
            guard let w = window else { return }
            let p = convert(w.convertPoint(fromScreen: NSEvent.mouseLocation), from: nil), z = CGSize(width: 44 * k, height: 47 * k)
            mark.isHidden = !bounds.contains(p)
            let f = CGRect(x: p.x + 38 * k, y: p.y - 62 * k - z.height / 2, width: z.width, height: z.height); if mark.frame != f { mark.frame = f }
            let b = NSEvent.pressedMouseButtons; if b != mark.buttons { mark.buttons = b; mark.needsDisplay = true }
        }
    }
    final class Mark: NSView {
        var buttons = 0
        override func draw(_ r: NSRect) {
            let c = NSGraphicsContext.current!.cgContext; c.scaleBy(x: bounds.width / 44, y: bounds.height / 47)
            NSColor(white: 0.46, alpha: 1).setFill(); NSBezierPath(roundedRect: NSRect(x: 0, y: 0, width: 44, height: 47), xRadius: 20, yRadius: 20).fill()
            let body = NSBezierPath(roundedRect: NSRect(x: 12, y: 10, width: 20, height: 27), xRadius: 9.5, yRadius: 9.5)
            NSGraphicsContext.saveGraphicsState(); body.addClip(); NSColor(hex: "3FD07A").setFill()
            if buttons & 1 != 0 { NSRect(x: 12, y: 24, width: 10, height: 13).fill() }
            if buttons & 2 != 0 { NSRect(x: 22, y: 24, width: 10, height: 13).fill() }
            NSGraphicsContext.restoreGraphicsState()
            NSColor.white.setStroke(); body.lineWidth = 2; body.stroke()
            let wheel = NSBezierPath(roundedRect: NSRect(x: 19.5, y: 25.5, width: 5, height: 8.5), xRadius: 2.5, yRadius: 2.5); wheel.lineWidth = 1.6
            if buttons & 4 != 0 { NSColor(hex: "3FD07A").setFill(); wheel.fill() }; wheel.stroke()
            let top = NSBezierPath(); top.move(to: NSPoint(x: 22, y: 34)); top.line(to: NSPoint(x: 22, y: 37)); top.lineWidth = 1.6; top.stroke()
        }
    }
    func makeNSView(context: Context) -> Host { let h = Host(frame: .zero); h.k = k; return h }
    func updateNSView(_ v: Host, context: Context) { v.k = k }
}

// MARK: - The pretend desktop

struct Doc: Identifiable {
    let id = UUID()
    var name = "meow.txt", at = CGPoint(x: 834, y: 87), tag = -1
    var text = "meow\nmeow meow\nmeow meow meow\n\nTo do\n1. Nap\n2. Catch the yarn\n3. Nap again"
}
struct Pane: Identifiable { let id = UUID(), doc: UUID, info: Bool; var at: CGPoint }

final class Desk: ObservableObject {
    static let tags = ["Red", "Orange", "Yellow", "Green", "Blue", "Purple", "Gray"], colors = ["F0484E", "F5A623", "F7D925", "47D860", "3B8DF7", "B14BEA", "979799"]
    @Published var docs = [Doc()]
    @Published var panes: [Pane] = []
    @Published var picked: UUID?
    @Published var renaming: UUID?

    func done() { picked = nil; renaming = nil }
    func open(_ d: Doc, info: Bool = false) {
        if let i = panes.firstIndex(where: { $0.doc == d.id && $0.info == info }) { panes.append(panes.remove(at: i)) }
        else { let n = CGFloat(panes.count % 5) * 22; panes.append(Pane(doc: d.id, info: info, at: CGPoint(x: 440 + n, y: 300 + n))) }
    }
    func trash(_ d: Doc) { panes.removeAll { $0.doc == d.id }; docs.removeAll { $0.id == d.id } }
    func duplicate(_ d: Doc) {
        let dot = d.name.range(of: ".", options: .backwards)?.lowerBound ?? d.name.endIndex, base = d.name[..<dot], ext = d.name[dot...]
        var n = 1, name = "\(base) copy\(ext)"
        while docs.contains(where: { $0.name == name }) { n += 1; name = "\(base) copy \(n)\(ext)" }
        let c = Doc(name: name, at: CGPoint(x: d.at.x, y: d.at.y > 460 ? d.at.y - 110 : d.at.y + 110), tag: d.tag, text: d.text); docs.append(c); picked = c.id
    }
    func edit(_ id: UUID, _ f: (inout Doc) -> Void) { if let i = docs.firstIndex(where: { $0.id == id }) { f(&docs[i]) } }

    func menu(_ d: Doc) -> NSMenu {
        let m = NSMenu(); m.autoenablesItems = false
        func add(_ t: String, to: NSMenu? = nil, _ f: (() -> Void)?) { (to ?? m).addItem(Item(t, f)) }
        func more(_ t: String) -> NSMenu { let i = NSMenuItem(title: t, action: nil, keyEquivalent: ""), s = NSMenu(); s.autoenablesItems = false; i.submenu = s; m.addItem(i); return s }
        add("Open") { self.open(d) }
        let w = more("Open With"); add("TextEdit (default)", to: w) { self.open(d) }; w.addItem(.separator()); add("App Store…", to: w, nil); add("Other…", to: w, nil)
        m.addItem(.separator()); add("Move to Trash") { self.trash(d) }
        m.addItem(.separator()); add("Get Info") { self.open(d, info: true) }; add("Rename") { self.renaming = d.id }; add("Compress “\(d.name)”", nil); add("Duplicate") { self.duplicate(d) }; add("Make Alias", nil); add("Quick Look") { self.open(d) }
        m.addItem(.separator()); add("Copy") { NSPasteboard.general.clearContents(); NSPasteboard.general.setString(d.text, forType: .string) }; add("Share…", nil)
        m.addItem(.separator())
        let row = NSMenuItem(), dots = NSMenu.palette(colors: Self.colors.map { NSColor(hex: $0) }, titles: Self.tags) { [weak self] p in
            let l = p.items.indices.filter { p.items[$0].state == .on }; self?.edit(d.id) { $0.tag = l.first { $0 != d.tag } ?? -1 }
        }
        dots.selectionMode = .selectAny; if d.tag >= 0 { dots.items[d.tag].state = .on }
        row.submenu = dots; m.addItem(row); add("Tags…", nil)
        m.addItem(.separator()); _ = more("Quick Actions"); _ = more("Services")
        for i in m.items.suffix(2) { i.isEnabled = false }
        return m
    }
    private final class Item: NSMenuItem {
        private let run: (() -> Void)?
        init(_ t: String, _ f: (() -> Void)?) { run = f; super.init(title: t, action: #selector(go), keyEquivalent: ""); target = self; isEnabled = f != nil }
        required init(coder: NSCoder) { fatalError() }
        @objc private func go() { run?() }
    }
}

private struct DocView: View {
    @ObservedObject var desk: Desk
    let doc: Doc, k: CGFloat
    @State private var from: CGPoint?
    @State private var name = ""
    @FocusState private var typing: Bool

    var body: some View {
        let on = desk.picked == doc.id
        ZStack(alignment: .top) {
            Sheet(k: k).padding(5 * k).background(RoundedRectangle(cornerRadius: 5 * k).fill(.black.opacity(on ? 0.13 : 0)))
                .overlay { RightClick { desk.picked = doc.id; return desk.menu(doc) } }
            Group {
                if desk.renaming == doc.id {
                    TextField("", text: $name).textFieldStyle(.plain).multilineTextAlignment(.center).focused($typing).background(.white).frame(width: 84 * k)
                        .onAppear { name = doc.name; typing = true }.onSubmit { commit() }.onChange(of: typing) { _, t in if !t { commit() } }
                } else {
                    HStack(spacing: 3 * k) {
                        if doc.tag >= 0 { Circle().fill(Color(nsColor: NSColor(hex: Desk.colors[doc.tag]))).size(7, 7, k) }
                        Text(doc.name).multilineTextAlignment(.center).lineLimit(2)
                    }.foregroundStyle(on ? .white : .black).padding(.horizontal, 4 * k).padding(.vertical, 1 * k).background(RoundedRectangle(cornerRadius: 3 * k).fill(on ? Color(nsColor: NSColor(hex: "1D63D1")) : .clear))
                }
            }.font(.system(size: 10.5 * k)).frame(maxWidth: 74 * k).padding(.top, 60 * k)
        }
        .contentShape(Rectangle())
        .gesture(TapGesture(count: 2).onEnded { desk.open(doc) })
        .simultaneousGesture(DragGesture(minimumDistance: 0, coordinateSpace: .global).onChanged { g in
            desk.picked = doc.id; let o = from ?? doc.at; from = o
            if hypot(g.translation.width, g.translation.height) > 3 { desk.edit(doc.id) { $0.at = CGPoint(x: min(850, max(30, o.x + g.translation.width / k)), y: min(840, max(85, o.y + g.translation.height / k))) } }
        }.onEnded { _ in from = nil })
        .size(80, 94, k).at(doc.at.x, doc.at.y + 18, k)
        .accessibilityElement(children: .combine).accessibilityLabel(doc.name).accessibilityAction { desk.open(doc) }
    }
    private func commit() { let n = name.trimmingCharacters(in: .whitespaces); if !n.isEmpty { desk.edit(doc.id) { $0.name = String(n.prefix(40)) } }; if desk.renaming == doc.id { desk.renaming = nil } }
}

/// A sheet of paper with a folded corner.
private struct Sheet: View {
    let k: CGFloat
    var body: some View {
        Canvas { c, z in
            let s = z.width / 40, fold: CGFloat = 11
            var p = Path(); p.move(to: CGPoint(x: 0, y: 2)); p.addQuadCurve(to: CGPoint(x: 2, y: 0), control: .zero); p.addLine(to: CGPoint(x: 40 - fold, y: 0)); p.addLine(to: CGPoint(x: 40, y: fold)); p.addLine(to: CGPoint(x: 40, y: 48)); p.addQuadCurve(to: CGPoint(x: 38, y: 50), control: CGPoint(x: 40, y: 50)); p.addLine(to: CGPoint(x: 2, y: 50)); p.addQuadCurve(to: CGPoint(x: 0, y: 48), control: CGPoint(x: 0, y: 50)); p.closeSubpath()
            var f = Path(); f.move(to: CGPoint(x: 40 - fold, y: 0)); f.addLine(to: CGPoint(x: 40 - fold, y: fold - 1)); f.addLine(to: CGPoint(x: 41 - fold, y: fold)); f.addLine(to: CGPoint(x: 40, y: fold)); f.closeSubpath()
            c.scaleBy(x: s, y: s)
            c.fill(p, with: .color(.white)); c.fill(f, with: .color(Color(white: 0.9))); c.stroke(p, with: .color(Color(white: 0.82)), lineWidth: 0.7)
            for (i, w) in [17, 25, 25, 20].enumerated() { c.fill(Path(CGRect(x: 7, y: 15 + CGFloat(i) * 4.6, width: CGFloat(w), height: 1.4)), with: .color(Color(white: 0.8))) }
            c.draw(Text("TXT").font(.system(size: 7.5, weight: .medium)).foregroundStyle(Color(white: 0.5)), at: CGPoint(x: 20, y: 41))
        }.size(38, 47.5, k).shadow(color: .black.opacity(0.12), radius: 1.5 * k, y: 0.8 * k)
    }
}

/// Lets everything through except the click that opens a menu.
private struct RightClick: NSViewRepresentable {
    let make: () -> NSMenu
    final class Host: NSView {
        var make: (() -> NSMenu)?
        override func hitTest(_ p: NSPoint) -> NSView? {
            guard let e = NSApp.currentEvent, e.type == .rightMouseDown || (e.type == .leftMouseDown && e.modifierFlags.contains(.control)) else { return nil }
            return super.hitTest(p)
        }
        override func menu(for e: NSEvent) -> NSMenu? { make?() }
    }
    func makeNSView(context: Context) -> Host { let h = Host(frame: .zero); h.make = make; return h }
    func updateNSView(_ v: Host, context: Context) { v.make = make }
}

private struct PaneView: View {
    @ObservedObject var desk: Desk
    let pane: Pane, k: CGFloat
    @State private var from: CGPoint?

    var body: some View {
        if let d = desk.docs.first(where: { $0.id == pane.doc }) {
            let z = pane.info ? CGSize(width: 245, height: 122) : CGSize(width: 257, height: 168)
            VStack(spacing: 0) {
                ZStack {
                    LinearGradient(colors: [Color(white: 0.955), Color(white: 0.925)], startPoint: .top, endPoint: .bottom)
                    Text(pane.info ? "\(d.name) Info" : d.name).font(.system(size: 10 * k, weight: .semibold)).foregroundStyle(Color(white: 0.25)).lineLimit(1).padding(.horizontal, 50 * k)
                    HStack(spacing: 6 * k) {
                        Button { desk.panes.removeAll { $0.id == pane.id } } label: { Circle().fill(Color(nsColor: NSColor(hex: "F25056"))).size(10, 10, k) }.buttonStyle(.plain).accessibilityLabel("Close")
                        ForEach(["F6BE3F", "3DD04A"], id: \.self) { Circle().fill(Color(nsColor: NSColor(hex: $0))).size(10, 10, k) }
                        Spacer()
                    }.padding(.leading, 8 * k)
                }.frame(height: 22 * k)
                .gesture(DragGesture(minimumDistance: 1, coordinateSpace: .global).onChanged { g in
                    let o = from ?? pane.at; from = o
                    if let i = desk.panes.firstIndex(where: { $0.id == pane.id }) { desk.panes[i].at = CGPoint(x: min(860, max(20, o.x + g.translation.width / k)), y: min(900, max(140, o.y + g.translation.height / k))) }
                }.onEnded { _ in from = nil })
                Divider()
                if pane.info { info(d) } else {
                    TextEditor(text: Binding(get: { d.text }, set: { t in desk.edit(d.id) { $0.text = t } })).font(.system(size: 10.5 * k)).lineSpacing(1.5 * k).scrollContentBackground(.hidden).scrollIndicators(.never).padding(.top, 7 * k).padding(.leading, 3 * k).background(.white)
                }
            }.size(z.width, z.height, k).background(card).clipShape(RoundedRectangle(cornerRadius: 7 * k)).overlay(RoundedRectangle(cornerRadius: 7 * k).stroke(.black.opacity(0.14), lineWidth: 0.7))
            .shadow(color: .black.opacity(0.22), radius: 16 * k, y: 9 * k).at(pane.at.x, pane.at.y, k)
        }
    }
    private func info(_ d: Doc) -> some View {
        let n = d.text.utf8.count
        let rows = [("Kind", "Plain Text Document"), ("Size", "\(n) bytes (\(max(1, (n + 4095) / 4096) * 4) KB on disk)"), ("Where", "Macintosh HD · Users · cat · Desktop"), ("Created", Date.now.formatted(Date.FormatStyle(date: .complete, time: .omitted, locale: Locale(identifier: "en_US")))), ("Tags", d.tag < 0 ? "None" : Desk.tags[d.tag])]
        return Grid(alignment: .leading, horizontalSpacing: 5 * k, verticalSpacing: 4 * k) {
            ForEach(rows, id: \.0) { r in GridRow { Text(r.0 + ":").fontWeight(.semibold).gridColumnAlignment(.trailing); Text(r.1) } }
        }.font(.system(size: 9.3 * k)).frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .leading).padding(.leading, 12 * k)
    }
}

// MARK: - Sprite sheet

struct SpriteSheet: View {
    @ObservedObject var model: Model
    let k: CGFloat
    @State private var open: Act?
    @State private var over: Act?

    var body: some View {
        ZStack { if let a = open { detail(a) } else { ForEach(Array(Act.reel.enumerated()), id: \.1) { i, a in row(a, i) } } }
    }
    /// The gold disc under whichever of the n pictures is being played right now. Only this redraws as time passes.
    private func disc(_ a: Act, _ n: Int, _ s: CGFloat, _ place: @escaping (Int) -> CGPoint) -> some View {
        TimelineView(.animation(minimumInterval: Double(a.seconds) / Double(n) / 2)) { tl in
            let p = place(Int((tl.date.timeIntervalSinceReferenceDate / Double(a.seconds)).truncatingRemainder(dividingBy: 1) * Double(n)))
            Ellipse().fill(gold).size(62 * s, 21 * s, k).at(p.x, p.y, k)
        }
    }

    private func row(_ a: Act, _ i: Int) -> some View {
        let x = i % 2 == 0 ? CGFloat(18) : 440, y = 59 + 101.5 * CGFloat(i / 2)
        return ZStack {
            Rectangle().fill(rail).size(422, 100, k).at(x + 211, y + 48, k).opacity(over == a ? 1 : 0)
            Text(a.label).font(fig(11.5 * k, .bold)).fixedSize().frame(width: 200 * k, alignment: .leading).at(x + 111, y + 3, k)
            disc(a, 4, 0.86) { CGPoint(x: x + 47 + 106 * CGFloat($0), y: y + 77) }
            ForEach(0..<4) { n in still(model.current, a, n * a.frames / 4 + a.frames / 8, 0.53).feet(x + 47 + 106 * CGFloat(n), y + 81, 0.53, k) }
            Button { open = a } label: { Color.clear.contentShape(Rectangle()) }.buttonStyle(.plain).size(422, 100, k).onHover { over = $0 ? a : over == a ? nil : over }.at(x + 211, y + 48, k).accessibilityLabel(a.label)
        }
    }
    private func detail(_ a: Act) -> some View {
        ZStack {
            Text(a.label).font(fig(16.5 * k, .bold)).fixedSize().frame(width: 400 * k, alignment: .leading).at(218, 74, k)
            Button("All animations") { open = nil; over = nil }.buttonStyle(BigPill(k: k * 0.76)).fixedSize().frame(width: 400 * k, alignment: .trailing).at(667, 74, k)
            disc(a, 16, 1.38) { CGPoint(x: 118 + 213 * CGFloat($0 % 4), y: 254 + 191 * CGFloat($0 / 4)) }
            ForEach(0..<16) { n in still(model.current, a, n * a.frames / 16, 0.86).feet(118 + 213 * CGFloat(n % 4), 260 + 191 * CGFloat(n / 4), 0.86, k) }
        }
    }
}

// MARK: - Mechanism

struct BigPill: ButtonStyle {
    let k: CGFloat
    var on = false, pad: CGFloat = 20, high: CGFloat = 50
    private struct Face: View {
        let c: Configuration, s: BigPill
        @State private var over = false
        var body: some View {
            c.label.font(fig(16.5 * s.k, s.on ? .bold : .medium)).lineLimit(1).fixedSize().padding(.horizontal, s.pad * s.k).frame(maxWidth: .infinity).frame(height: s.high * s.k)
                .background(Capsule().fill(c.isPressed ? (s.on ? gold.opacity(0.8) : rail) : s.on ? gold : over ? .white : card)).foregroundStyle(.black).contentShape(Capsule()).onHover { over = $0 }
        }
    }
    func makeBody(configuration c: Configuration) -> some View { Face(c: c, s: self) }
}

/// One row that fills the width, giving every button the same extra room.
private struct Justified: Layout {
    let gap: CGFloat
    func sizeThatFits(proposal p: ProposedViewSize, subviews s: Subviews, cache: inout ()) -> CGSize { CGSize(width: p.width ?? 0, height: s.map { $0.sizeThatFits(.unspecified).height }.max() ?? 0) }
    func placeSubviews(in b: CGRect, proposal: ProposedViewSize, subviews s: Subviews, cache: inout ()) {
        let w = s.map { $0.sizeThatFits(.unspecified).width }, extra = (b.width - w.reduce(0, +) - gap * CGFloat(s.count - 1)) / CGFloat(max(1, s.count)); var x = b.minX
        for (i, v) in s.enumerated() { v.place(at: CGPoint(x: x, y: b.minY), proposal: .init(width: w[i] + extra, height: b.height)); x += w[i] + extra + gap }
    }
}

struct Mechanism: View {
    @ObservedObject var model: Model
    @ObservedObject var player: Player
    let k: CGFloat
    private static let rows: [[Act]] = [[.idle, .walk, .run, .sit, .loading, .lie, .sleep], [.wake, .leftPaw, .rightPaw, .bothPaws], [.fall, .purr, .stretch, .meow, .roll]]
    /// Column, row, picture, name. The angle follows from the place in the pad.
    private static let ways: [(Int, Int, String, String)] = [(-1, -1, "arrow.up.left", "Face away left"), (0, -1, "arrow.up", "Face away"), (1, -1, "arrow.up.right", "Face away right"), (-1, 0, "arrow.left", "Face left"), (1, 0, "arrow.right", "Face right"), (-1, 1, "arrow.down.left", "Face front left"), (0, 1, "arrow.down", "Face front"), (1, 1, "arrow.down.right", "Face front right")]

    var body: some View {
        ZStack {
            Ellipse().fill(Color(nsColor: NSColor(hex: "DFDFDD"))).size(337, 123, k).at(440, 367, k)
            ForEach(0..<8) { i in
                let a = Float(i) * .pi / 4, on = abs(wrapAngle(a - player.heading)) < 0.1
                Ellipse().fill(on ? gold : Color(white: 0.72)).size(on ? 15.5 : 7, on ? 5.6 : 2.8, k).at(440 + 151.7 * CGFloat(cos(a)), 367 - 56.5 * CGFloat(sin(a)), k)
            }
            Reel(player: player, model: model).feet(440, 367, 2.15, k)
            VStack(spacing: 8.4 * k) {
                ForEach(Self.rows, id: \.self) { r in Justified(gap: 7 * k) { ForEach(r) { a in Button(a.label) { player.act = a; player.playing = true; model.sound(a) }.buttonStyle(BigPill(k: k, on: player.act == a)) } } }
            }.frame(width: 616 * k).at(440, 560.5, k)
            pad
            controls
        }
    }

    private var pad: some View {
        ZStack {
            Circle().fill(Color(white: 0.72)).size(9.5, 9.5, k).at(214, 749, k)
            ForEach(Self.ways, id: \.2) { w in
                let a = atan2(Float(-w.1), Float(w.0))
                Button { player.heading = a } label: { Image(systemName: w.2).font(.system(size: 15 * k, weight: .bold)) }
                    .buttonStyle(BigPill(k: k, on: abs(wrapAngle(a - player.heading)) < 0.1, pad: 0)).size(50, 50, k).at(214 + 57 * CGFloat(w.0), 749 + 57 * CGFloat(w.1), k).accessibilityLabel(w.3)
            }
        }
    }
    private var controls: some View {
        ZStack {
            icon("chevron.left", "Previous frame", 351) { player.show(player.frame - 1) }
            icon(player.playing ? "pause.fill" : "play.fill", player.playing ? "Pause" : "Play", 413) { player.playing.toggle() }
            icon("chevron.right", "Next frame", 474.5) { player.show(player.frame + 1) }
            FrameLabel(player: player, counter: player.counter, k: k).at(617, 693.5, k)
            FrameSlider(player: player, counter: player.counter, k: k).size(424, 30, k).at(536, 747, k)
            HStack(spacing: 7 * k) {
                ForEach([0.25, 0.5, 1], id: \.self) { s in Button(s == 1 ? "1x" : "\(s.formatted(.number.locale(Locale(identifier: "en_US"))))x") { player.speed = s }.buttonStyle(BigPill(k: k, on: player.speed == s, pad: 16.5)).fixedSize() }
                Spacer(minLength: 0)
                Button("Show bones") { player.bones.toggle() }.buttonStyle(BigPill(k: k, on: player.bones, pad: 16.5)).fixedSize().disabled(model.current.animal == .picture)
            }.frame(width: 424 * k).at(536, 804, k)
        }
    }
    private func icon(_ n: String, _ t: String, _ x: CGFloat, _ f: @escaping () -> Void) -> some View {
        Button(action: f) { Image(systemName: n).font(.system(size: 16 * k, weight: .bold)) }.buttonStyle(BigPill(k: k, pad: 0)).size(54.5, 50, k).at(x, 693.5, k).accessibilityLabel(t)
    }
}

private struct FrameLabel: View {
    @ObservedObject var player: Player
    @ObservedObject var counter: Counter
    let k: CGFloat
    var body: some View { Text("Frame \(counter.frame + 1) of \(player.act.frames)").font(fig(16.5 * k, .regular)).monospacedDigit().foregroundStyle(ink).fixedSize().frame(width: 200 * k, alignment: .leading) }
}

private struct FrameSlider: View {
    @ObservedObject var player: Player
    @ObservedObject var counter: Counter
    let k: CGFloat
    var body: some View {
        GeometryReader { g in
            let r = 13 * k, w = g.size.width - 2 * r, n = player.act.frames
            ZStack(alignment: .leading) {
                Capsule().fill(Color(nsColor: NSColor(hex: "CFCFCE"))).frame(height: 6.5 * k)
                Circle().fill(.black).size(19, 19, k).padding(3.5 * k).background(Circle().fill(card)).offset(x: w * CGFloat(counter.frame) / CGFloat(max(1, n - 1)))
            }.frame(maxHeight: .infinity).contentShape(Rectangle())
            .gesture(DragGesture(minimumDistance: 0).onChanged { player.show(Int((min(1, max(0, ($0.location.x - r) / w)) * CGFloat(n - 1)).rounded())) })
        }.accessibilityElement().accessibilityLabel("Frame").accessibilityValue("\(counter.frame + 1) of \(player.act.frames)")
        .accessibilityAdjustableAction { player.show(player.frame + ($0 == .increment ? 1 : -1)) }
    }
}
