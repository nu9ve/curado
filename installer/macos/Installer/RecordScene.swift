import AppKit
import SwiftUI

/// The turntable of the Windows setup (installer/windows/Curado.Setup/RecordScene.cs) in one screen of dots three
/// points wide: record, letters, base and dust. Its whole pace comes from `StageFrame.drive`: while it waits the record
/// takes over a minute per turn; it gains speed with the install and ends at 33⅓. What differs from Windows: the label
/// is wider, because the Mac's page has more buttons, and the legend is engraved in the dead wax around it.
@MainActor
final class RecordScene {
    static let size = CGSize(width: 760, height: 770)
    /// Inside the label.
    static let page = CGRect(x: 170, y: 258, width: 364, height: 296)
    /// On the base, over the arm.
    static let buttons = CGPoint(x: 646, y: 74)
    /// The vinyl a hand can push: beside the label and under it.
    static let pads = [CGRect(x: 44, y: 270, width: 64, height: 272), CGRect(x: 216, y: 654, width: 272, height: 60)]

    nonisolated private static let cell = 3, wide = 254, high = 257, count = wide * high
    nonisolated private static let x = 352.0, y = 406.0, radius = 318.0, label = 236.0, wax = 264.0
    private enum Zone: UInt8, Sendable { case air, disc, wax, label, base, face, block, edge }

    /// Everything that does not change between frames, made once.
    private struct Dots: Sendable {
        var zone = [Zone](repeating: .air, count: count)
        var radius = [Float](repeating: 0, count: count), angle = [Float](repeating: 0, count: count), depth = [Float](repeating: 0, count: count)
        var face = [Float](repeating: 0, count: count), fall = [Float](repeating: 0, count: count), speed = [Float](repeating: 0, count: count)
        var threshold = [Float](repeating: 0, count: count), away = [Float](repeating: 99, count: count)
        var lane = [Int](repeating: 0, count: count)
        /// The dead wax that shows, by runs of a row: what is engraved in it goes behind the letters.
        var open = Path()
        var groove = [Float](repeating: 0, count: 48 * 256), chance = [Float](repeating: 0, count: 65536)

        init() {
            let bayer = [0, 32, 8, 40, 2, 34, 10, 42, 48, 16, 56, 24, 50, 18, 58, 26, 12, 44, 4, 36, 14, 46, 6, 38, 60, 28, 52, 20, 62, 30, 54, 22,
                         3, 35, 11, 43, 1, 33, 9, 41, 51, 19, 59, 27, 49, 17, 57, 25, 15, 47, 7, 39, 13, 45, 5, 37, 63, 31, 55, 23, 61, 29, 53, 21]
            func hash(_ a: Int, _ b: Int) -> Float {
                let s = sin(Double(a) * 127.1 + Double(b) * 311.7) * 43758.5453
                return Float(s - s.rounded(.down))
            }
            func inside(_ x: Double, _ y: Double, _ r: CGRect, _ corner: Double) -> Bool {
                let dx = max(r.minX + corner - x, x - (r.maxX - corner), 0), dy = max(r.minY + corner - y, y - (r.maxY - corner), 0)
                return dx * dx + dy * dy <= corner * corner
            }
            let bases = [CGRect(x: 590, y: 44, width: 162, height: 206), CGRect(x: 590, y: 566, width: 162, height: 178)]
            for y in 0..<high {
                for x in 0..<wide {
                    let i = y * wide + x, px = (Double(x) + 0.5) * Double(cell), py = (Double(y) + 0.5) * Double(cell)
                    let dx = px - RecordScene.x, dy = py - RecordScene.y, r = (dx * dx + dy * dy).squareRoot()
                    radius[i] = Float(r)
                    angle[i] = Float(atan2(dy, dx) / (2 * .pi) + 0.5)
                    threshold[i] = (Float(bayer[(y & 7) * 8 + (x & 7)]) + 0.5) / 64
                    zone[i] = r < label ? .label : r < wax ? .wax : r < RecordScene.radius ? .disc : bases.contains { inside(px, py, $0, 24) } ? .base : .air
                }
            }
            let foot = Int(((RecordScene.y - label - 13) / Double(cell)).rounded()), left = Int(((RecordScene.x - 213) / Double(cell)).rounded())
            var letter = [Bool](repeating: false, count: count)
            for (j, character) in "curado".enumerated() {
                let rows = RecordScene.glyphs[character] ?? []
                for (a, row) in rows.enumerated() {
                    for (b, dot) in row.enumerated() where dot == "#" {
                        for k in 0..<4 {
                            let x = left + j * 24 + b * 2 + (k & 1), y = foot + (a - rows.count) * 2 + (k >> 1)
                            letter[y * wide + x] = true
                            face[y * wide + x] = Float(y - foot) / 24 + 1
                        }
                    }
                }
            }
            for y in 6..<(high - 3) {
                for x in 6..<(wide - 3) where !letter[y * wide + x] {
                    let i = y * wide + x
                    if let d = (1...6).first(where: { letter[i - $0 * wide - $0] }) { (zone[i], depth[i]) = (.block, Float(d) / 6) }
                }
            }
            let solid = (0..<count).map { letter[$0] || zone[$0] == .block }
            for y in 3..<(high - 3) {
                for x in 3..<(wide - 3) where !solid[y * wide + x] {
                    let i = y * wide + x
                    for a in -2...2 { for b in -2...2 where a * a + b * b < 7 && solid[i + a * wide + b] { zone[i] = .edge } }
                }
            }
            for i in 0..<count where letter[i] { zone[i] = .face }
            for y in 0..<high {
                var from: Int?
                for x in 0...wide {
                    let waxed = x < wide && zone[y * wide + x] == .wax
                    if waxed, from == nil { from = x }
                    if !waxed, let start = from {
                        open.addRect(CGRect(x: start * cell, y: y * cell, width: (x - start) * cell, height: cell))
                        from = nil
                    }
                }
            }

            // Distance to the edge of the whole silhouette: dust leaves the record and the letters alike.
            var queue: [Int] = []
            for i in 0..<count where zone[i] != .air && zone[i] != .base { away[i] = 0; queue.append(i) }
            var head = 0
            while head < queue.count {
                let i = queue[head]; head += 1
                if away[i] > 30 { continue }
                let x = i % wide, y = i / wide
                for a in -1...1 {
                    for b in -1...1 where (a != 0 || b != 0) && x + b >= 0 && x + b < wide && y + a >= 0 && y + a < high {
                        let j = i + a * wide + b, next = away[i] + (a != 0 && b != 0 ? 1.4 : 1)
                        if away[j] > next { away[j] = next; queue.append(j) }
                    }
                }
            }
            for i in groove.indices { groove[i] = hash(i >> 8, (i & 255) >> 1) }
            for i in chance.indices { chance[i] = hash(i & 255, i >> 8) }
            for i in 0..<count {
                if zone[i] != .air || away[i] >= 30 { continue }
                lane[i] = Int(angle[i] * 900)
                speed[i] = 2 + 5 * chance[lane[i] * 7 & 65535]
                fall[i] = exp(-away[i] / 7) * ((i % wide ^ i / wide) & 1 != 0 ? 0.35 : 1)
            }
        }
    }
    private static let dots = Dots()

    private let sonidero: Bool, legend: Image
    private var pixels = [UInt32](repeating: 0, count: count)
    private var turn = 0.0, push = 0.0, dust = 0.0, sparkle = 0.0, arm = 0.0, sweep = 0.0, near = false

    /// Nil when the legend is missing.
    static func painter(_ folder: URL, sonidero: Bool) -> StagePainter? {
        guard let source = CGImageSourceCreateWithURL(folder.appendingPathComponent("leyenda.png") as CFURL, nil),
              let legend = CGImageSourceCreateImageAtIndex(source, 0, nil) else { return nil }
        let scene = RecordScene(sonidero, Image(decorative: legend, scale: 2))
        return { AnyView(scene.view($0)) }
    }
    private init(_ sonidero: Bool, _ legend: Image) { (self.sonidero, self.legend) = (sonidero, legend) }

    private func view(_ frame: StageFrame) -> some View {
        advance(frame)
        paint(frame)
        let screen = picture()
        return ZStack(alignment: .topLeading) {
            if let screen {
                Image(decorative: screen, scale: 1).resizable().interpolation(.none)
                    .frame(width: Double(Self.wide * Self.cell), height: Double(Self.high * Self.cell))
            }
            Canvas { context, _ in
                self.engrave(context)
                self.tonearm(context, frame)
            }
            .frame(width: Self.size.width, height: Self.size.height)
        }
        .frame(width: Self.size.width, height: Self.size.height, alignment: .topLeading)
    }

    /// With Reducir movimiento `delta` is 0 and only the arm goes to its place.
    private func advance(_ frame: StageFrame) {
        if frame.press != nil { push = min(push + 0.9, 2); frame.sound("select") }
        let over = frame.pointer.map { at in Self.pads.contains { $0.contains(at) } } ?? false
        if over, !near { frame.sound("hover", gain: 0.6) }
        near = over
        push *= exp(-frame.delta * 1.6)
        // 33⅓ rpm is 0.555 turns per second: only at the end.
        turn = (turn + frame.delta * (0.010 + 0.545 * pow(frame.drive, 1.7) + push)).truncatingRemainder(dividingBy: 1)
        dust += frame.delta * (0.16 + 0.95 * frame.drive + push)
        sparkle += frame.delta * (1.6 + 7.5 * frame.drive)
        sweep += frame.delta * (0.09 + 0.30 * frame.drive)
        let goal: Double = switch frame.step { case .done: 15; case .installing: 8 + 7 * frame.progress; default: 0 }
        arm = frame.delta <= 0 ? goal : arm + (goal - arm) * (1 - exp(-frame.delta / 0.45))
    }

    private func paint(_ frame: StageFrame) {
        let s = Self.dots, old = sonidero, wide = Self.wide, high = Double(Self.high)
        func p(_ modern: UInt32, _ retro: UInt32) -> UInt32 { 0xFF000000 | (old ? retro : modern) }
        let accent = p(0xFF5D93, 0xD66154), bright = p(0xFFF0F6, 0xFFD9B0), back = p(0x170817, 0x170D0C), label = p(0x260D26, 0x211514)
        let dark = p(0x0C030D, 0x0B0605), wood = p(0x3A1440, 0x3A2019), block = p(0x8F6BFF, 0xD66154)
        let light = Float(0.11 + 0.012 * sin(dust * 2.2)), beat = Float(frame.beat * (0.25 + 0.75 * frame.drive))
        let played = Float(Self.radius - 12 - frame.progress * (Self.radius - Self.wax - 16)), drive = Float(frame.drive), advanced = frame.progress > 0
        let amount = 0.30 + (0.8 * Float(frame.level) + 0.3 * beat) * (0.35 + 0.65 * drive) + 0.35 * drive + 0.3 * Float(min(push, 1))
        let spark = Int(sparkle), bands = frame.bands.map(Float.init), turned = Float(turn), swept = Float(sweep), dusted = Float(dust)
        pixels.withUnsafeMutableBufferPointer { pixels in
            for i in 0..<Self.count {
                let th = s.threshold[i]
                var c: UInt32 = 0
                switch s.zone[i] {
                case .disc:
                    let r = s.radius[i], a = s.angle[i], ring = Int((r - Float(Self.wax)) / 3)
                    let d = abs((((a - light) * 2).truncatingRemainder(dividingBy: 1) + 1.5).truncatingRemainder(dividingBy: 1) - 0.5)
                    let shine = max(0, 1 - d * 5.5)
                    let grain = s.groove[(ring >> 1) % 48 * 256 + (Int(((a - turned) * 256).rounded(.down)) & 255)]
                    let level = ring % 9 == 0 ? 0.02 : 0.05 + shine * shine * 0.72 + grain * grain * (0.2 + 0.55 * bands[min(15, ring * 15 / 18)])
                        + (advanced && r > played ? 0.3 : 0) + (r > Float(Self.radius) - 6 ? 0.6 : 0)
                    c = level > th ? (level > 0.72 && th < level - 0.62 ? bright : accent) : back
                case .wax: c = back
                case .label:
                    let r = s.radius[i]
                    c = (r > Float(Self.label) - 5 ? 0.8 : (r - 214) / 120 * (0.55 + 0.5 * beat)) > th ? accent : label
                case .base:
                    c = 0.16 + 0.22 * (1 - Float(Double(i / wide) / high)) + (s.radius[i] < Float(Self.radius) + 12 ? -0.3 : 0) > th ? wood : dark
                case .face:
                    var q = ((Float(i % wide) + Float(i / wide) * 0.6) / 90 - swept).truncatingRemainder(dividingBy: 2.4)
                    if q < 0 { q += 2.4 }
                    let shine = max(0, 1 - abs(q - 0.5) * 5)
                    c = s.face[i] * 0.95 - 0.22 - shine * 0.7 - 0.15 * beat > th ? accent : bright
                case .block: c = 1 - s.depth[i] * 0.62 > th ? block : dark
                case .edge: c = dark
                case .air:
                    // The dust: it leaves the edge and comes apart.
                    if s.fall[i] > 0, s.chance[(s.lane[i] * 263 + Int((s.away[i] - dusted * s.speed[i]).rounded(.down)) * 7919) & 65535] < s.fall[i] * amount {
                        c = s.chance[(i * 31 + spark * 4093) & 65535] > 0.86 ? bright : accent
                    }
                }
                pixels[i] = c
            }
        }
    }

    private func picture() -> CGImage? {
        guard let space = CGColorSpace(name: CGColorSpace.sRGB),
              let data = CGDataProvider(data: pixels.withUnsafeBytes { Data($0) } as CFData) else { return nil }
        let info = CGBitmapInfo(rawValue: CGImageAlphaInfo.premultipliedFirst.rawValue | CGBitmapInfo.byteOrder32Little.rawValue)
        return CGImage(width: Self.wide, height: Self.high, bitsPerComponent: 8, bitsPerPixel: 32, bytesPerRow: Self.wide * 4, space: space,
                       bitmapInfo: info, provider: data, decode: nil, shouldInterpolate: false, intent: .defaultIntent)
    }

    /// The legend, around the label, turns with the record.
    private func engrave(_ context: GraphicsContext) {
        var context = context
        context.clip(to: Self.dots.open)
        context.translateBy(x: Self.x, y: Self.y)
        context.rotate(by: .radians(turn * 2 * .pi))
        context.opacity = 0.9
        if sonidero { context.addFilter(.colorMultiply(Color(.sRGB, red: 1, green: 0.85, blue: 0.69))) }
        // Its letters go from 184 to 200 of its 210, and here from 240 to 261.
        context.draw(legend, in: CGRect(x: -274, y: -274, width: 548, height: 548))
    }

    /// The arm: it rests outside, drops on the groove when installing and moves in with the progress.
    private func tonearm(_ context: GraphicsContext, _ frame: StageFrame) {
        func rgb(_ hex: UInt32, _ opacity: Double = 1) -> GraphicsContext.Shading {
            .color(Color(.sRGB, red: Double(hex >> 16 & 0xFF) / 255, green: Double(hex >> 8 & 0xFF) / 255, blue: Double(hex & 0xFF) / 255, opacity: opacity))
        }
        let pivot = CGPoint(x: 690, y: 156), metal: UInt32 = sonidero ? 0xCFC4B8 : 0xD9D3EA, ink: UInt32 = 0x0A0607
        let bright: UInt32 = sonidero ? 0xFFD9B0 : 0xFFF0F6
        let tremble = arm > 5 && frame.moves ? 0.22 * sin(frame.time * 9) * frame.level : 0
        func turned(_ dx: Double, _ dy: Double) -> GraphicsContext {
            var context = context
            context.translateBy(x: pivot.x + dx, y: pivot.y + dy)
            context.rotate(by: .degrees(arm + tremble))
            return context
        }
        func tube(_ context: GraphicsContext, _ width: Double, _ shade: GraphicsContext.Shading, _ dx: Double = 0) {
            var path = Path()
            path.addLines([CGPoint(x: dx, y: 0), CGPoint(x: 16 + dx, y: 280), CGPoint(x: -14 + dx, y: 356)])
            context.stroke(path, with: shade, style: StrokeStyle(lineWidth: width, lineCap: .round, lineJoin: .round))
        }
        func box(_ context: GraphicsContext, _ x: Double, _ y: Double, _ w: Double, _ h: Double, _ corner: Double, _ shade: GraphicsContext.Shading) {
            context.fill(Path(roundedRect: CGRect(x: x, y: y, width: w, height: h), cornerRadius: corner), with: shade)
        }
        tube(turned(9, 11), 13, rgb(0, 0.4))
        var hand = turned(0, 0)
        box(hand, -15, -54, 30, 38, 6, rgb(ink)); box(hand, -12, -51, 24, 32, 4, rgb(0x6D6460)); box(hand, -8, -51, 4, 32, 0, rgb(0xFFFFFF, 0.25))
        tube(hand, 15, rgb(ink)); tube(hand, 9.5, rgb(sonidero ? 0x8F8377 : 0x9088A8)); tube(hand, 6.5, rgb(metal), -1); tube(hand, 2, rgb(0xFFFFFF), -2.4)
        hand.translateBy(x: -14, y: 356)
        hand.rotate(by: .radians(0.38))
        box(hand, -17, -10, 34, 54, 6, rgb(ink)); box(hand, -12, -5, 24, 44, 4, rgb(sonidero ? 0xD66154 : 0xFF5D93)); box(hand, -12, -1, 5, 36, 0, rgb(0xFFFFFF, 0.22))
        box(hand, -7, 4, 14, 4, 0, rgb(bright)); box(hand, -7, 12, 14, 4, 0, rgb(bright))
        for (r, hex) in [(33.0, ink), (28, sonidero ? 0x3A2019 : 0x3A1440), (17, ink), (13, metal)] {
            context.fill(Path(ellipseIn: CGRect(x: pivot.x - r, y: pivot.y - r, width: r * 2, height: r * 2)), with: rgb(hex))
        }
        context.fill(Path(ellipseIn: CGRect(x: pivot.x - 8, y: pivot.y - 9, width: 8, height: 8)), with: rgb(0xFFFFFF))
    }

    nonisolated private static let glyphs: [Character: [String]] = [
        "c": ["..#######..", ".#########.", "####...####", "###.....###", "###........", "###........", "###........", "###........", "###.....###", "####...####", ".#########.", "..#######.."],
        "u": ["###.....###", "###.....###", "###.....###", "###.....###", "###.....###", "###.....###", "###.....###", "###.....###", "###.....###", "####...####", ".##########", "..#####.###"],
        "r": ["###..#####.", "###.#######", "#######.###", "#####...###", "####.......", "###........", "###........", "###........", "###........", "###........", "###........", "###........"],
        "a": ["..#######..", ".#########.", "###.....###", "........###", "..#########", ".##########", "####....###", "###.....###", "###.....###", "####...####", ".##########", "..#####.###"],
        "d": ["........###", "........###", "........###", "........###", "........###", "........###", "..#####.###", ".##########", "####...####", "###.....###", "###.....###", "###.....###", "###.....###", "###.....###", "###.....###", "####...####", ".##########", "..#####.###"],
        "o": ["..#######..", ".#########.", "####...####", "###.....###", "###.....###", "###.....###", "###.....###", "###.....###", "###.....###", "####...####", ".#########.", "..#######.."]
    ]
}
