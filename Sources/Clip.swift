import Foundation

/// The moves in the order the window shows them, and how each one is cut into frames.
extension Act {
    static let reel: [Act] = [.idle, .walk, .run, .sit, .loading, .lie, .sleep, .wake, .leftPaw, .rightPaw, .bothPaws, .fall, .purr, .stretch, .meow, .roll]
    var frames: Int {
        switch self {
        case .idle, .sit, .sleep: return 32
        case .loading, .lie, .wake, .stretch: return 24
        case .run: return 12
        case .bothPaws: return 20
        case .fall: return 48
        case .purr: return 40
        case .meow: return 28
        default: return 16
        }
    }
    var loops: Bool { duration == nil && self != .lie }
    /// One play, or one turn of the loop.
    var seconds: Float {
        switch self {
        case .walk, .drag: return 0.7
        case .run: return 0.42
        case .sit: return 2.99
        case .loading: return 3 / 1.1      // three turns of the spinner on the forehead
        case .sleep: return 2.7            // one round of Zs
        case .roll: return 2 * .pi / 5
        case .lie: return 1.8
        default: return duration ?? 3.7
        }
    }
}

/// One move played through the real springs and written down, so it can be stepped, slowed and looped.
final class Clip {
    static let facing: Float = -3 * .pi / 4       // towards the viewer and a little to the left
    static let flat: Float = -2.95                 // sideways, so a cat on its back reads well
    static let quiet: Float = 0.2                  // a small speech bubble
    static let fine = 4                    // stored moments per shown frame, for smooth slow motion
    let cels: [Cel]                        // the last one is where the next round begins
    private static var cache: [String: Clip] = [:]

    static func of(_ a: Act, _ heading: Float) -> Clip {
        let key = "\(a.rawValue) \(Int((heading * 100).rounded()))"; if let c = cache[key] { return c }
        if cache.count > 200 { cache.removeAll() }
        let c = Clip(a, heading); cache[key] = c; return c
    }
    func at(_ frame: Double) -> Cel { cels[max(0, min(cels.count - 1, Int(frame * Double(Self.fine) + 0.001)))] }

    private init(_ act: Act, _ heading: Float) {
        let a = Animator(), n = act.frames * Self.fine, h = act.seconds / Float(n)
        a.lifelike = false; a.heading = heading
        func run(_ secs: Float) { for _ in 0..<Int(secs * 120) { a.step(1 / 120) } }
        if act == .wake { a.play(.sleep) }
        run(2)
        a.play(act, restart: true)
        switch act { case .walk, .drag, .run: a.gait = 1 / act.seconds; a.phase = 0; default: break }
        guard act.loops else { var l = [a.cel]; for _ in 0..<n { a.step(h); l.append(a.cel) }; cels = l; return }
        // Let it settle, record two rounds, and fade the end of the second into the end of the first.
        for _ in 0..<n * Int((5 / act.seconds).rounded(.up)) { a.step(h) }
        var before = [a.cel]; for _ in 0..<n { a.step(h); before.append(a.cel) }
        var l = [a.cel]; for _ in 0..<n { a.step(h); l.append(a.cel) }
        for i in 0...n {
            let k = smooth((Float(i) / Float(n) - 0.7) / 0.3), y = l[i].pose.rollY
            l[i].pose = Pose.mix(l[i].pose, before[i].pose, k); l[i].pose.rollY = y
        }
        cels = l
    }
}
