import SwiftUI

/// The opening sting pulls the grooves towards the spindle, then breaks the whole turntable into its own dots.
/// The player starts underneath. The last flecks follow the tail of the actual voice, even after the music stops.
struct RecordExit: View {
    let scene: AnyView
    let style: StageStyle
    let seconds, duration: Double

    nonisolated private static let cell = 6, columns = 127, rows = 129
    private struct Dot: Sendable {
        let x, y, release, dx, dy, spin, life: Double
        let bright: Bool
    }
    private struct Pattern: Sendable {
        var threshold: [Double] = []
        var dust: [Dot] = []
        init() {
            // An ordered screen, with a slight twist so the break follows the rotation of the vinyl.
            let bayer = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5]
            var seed: UInt32 = 491
            func random() -> Double {
                seed = seed &* 1664525 &+ 1013904223
                return Double(seed) / 4294967296
            }
            for row in 0..<rows {
                for col in 0..<columns {
                    let x = Double(col * cell + 3), y = Double(row * cell + 3)
                    let u = x - RecordScene.x, v = y - RecordScene.y, r = max(1, hypot(u, v))
                    let screen = Double(bayer[(row % 4) * 4 + col % 4]) / 16
                    let wave = 0.04 * sin(atan2(v, u) * 3 - r * 0.022)
                    let release = 0.04 + 0.60 * min(r / 410, 1) + 0.28 * screen + wave + 0.04 * random()
                    threshold.append(release)
                    let onRing = r > RecordScene.label - 8 && r <= RecordScene.radius
                    let onDeck = (605...735).contains(x) && (584...706).contains(y)
                    let onType = (155...544).contains(x) && (93...148).contains(y)
                    guard r < RecordScene.radius || onDeck || onType else { continue }
                    guard random() < (onRing || onType || onDeck ? 0.35 : 0.075) else { continue }
                    let radial = 15 + random() * 78, tangential = 22 + random() * 98
                    dust.append(Dot(x: x, y: y, release: release, dx: (u * radial - v * tangential) / r,
                                    dy: (v * radial + u * tangential) / r, spin: random() * 40 - 20,
                                    life: 0.36 + random() * 0.58, bright: random() > 0.76))
                }
            }
        }
    }
    private static let pattern = Pattern()

    var body: some View {
        // Both takes have the accent about 830 ms after the trimmed attack.
        let hit = min(0.83, duration * 0.32)
        let rise = min(1, seconds / max(hit, 0.01))
        let phase = max(0, (seconds - hit) / max(0.01, duration - hit))
        let wave = phase / 0.60
        let ink = Color(stage: style.look.ink), accent = Color(stage: style.look.accent)
        let highlight = style.id == "sonidero" ? Color(stage: 0xFFBE66) : Color(stage: 0xAC8BFF)
        return ZStack {
            scene
                .overlay {
                    Canvas { context, _ in
                        let center = CGPoint(x: RecordScene.x, y: RecordScene.y)
                        for i in 0..<3 {
                            let radius = 305 - 61 * rise + Double(i) * 9
                            let ring = CGRect(x: center.x - radius, y: center.y - radius, width: radius * 2, height: radius * 2)
                            context.opacity = (0.5 - Double(i) * 0.11) * rise * max(0, 1 - phase * 6)
                            context.stroke(Path(ellipseIn: ring), with: .color(i == 0 ? ink : accent),
                                           style: StrokeStyle(lineWidth: 3, dash: [3, 6], dashPhase: -rise * 95))
                        }
                    }
                }
                .brightness(0.045 * rise * rise + 0.12 * exp(-abs(seconds - hit) * 14))
                .mask { screen(wave) }
            Canvas { context, _ in
                guard wave > 0 else { return }
                var lights = [Path](repeating: Path(), count: 3)
                for dot in Self.pattern.dust {
                    let age = (wave - dot.release) / dot.life
                    guard age >= 0, age < 1 else { continue }
                    let t = age * (2 - age)
                    let x = dot.x + dot.dx * t + dot.spin * age * age
                    let y = dot.y + dot.dy * t - 65 * age * age
                    let side = age < 0.15 ? 6.0 : age < 0.58 ? 3 : 1.5
                    let color = age < 0.09 || dot.bright ? 0 : dot.spin > 0 ? 1 : 2
                    lights[color].addRect(CGRect(x: (x / 1.5).rounded() * 1.5, y: (y / 1.5).rounded() * 1.5, width: side, height: side))
                }
                context.opacity = min(1, max(0, (1 - phase) * 3))
                for (index, color) in [ink, accent, highlight].enumerated() {
                    context.fill(lights[index], with: .color(color))
                }
            }
        }
        .scaleEffect(1 - 0.022 * rise * rise + 0.026 * min(1, phase * 10))
        .frame(width: RecordScene.size.width, height: RecordScene.size.height)
        .accessibilityHidden(true)
    }

    /// One path of horizontal runs, rather than thousands of SwiftUI cells.
    private func screen(_ wave: Double) -> some View {
        Canvas { context, size in
            if wave <= 0 {
                context.fill(Path(CGRect(origin: .zero, size: size)), with: .color(.white))
                return
            }
            guard wave < 1 else { return }
            var path = Path()
            for row in 0..<Self.rows {
                var start = 0
                for col in 0...Self.columns {
                    if col < Self.columns && Self.pattern.threshold[row * Self.columns + col] > wave { continue }
                    if col > start {
                        path.addRect(CGRect(x: start * Self.cell, y: row * Self.cell, width: (col - start) * Self.cell, height: Self.cell))
                    }
                    start = col + 1
                }
            }
            context.fill(path, with: .color(.white))
        }
    }
}
