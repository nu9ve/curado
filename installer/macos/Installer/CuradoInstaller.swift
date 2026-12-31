import AppKit
import CoreText
import SwiftUI

/// curado installs itself on the Mac: opened from its disk image, `curado` hands over to this program, which lives
/// beside it in the same bundle (src-tauri/src/self_install.rs). It shows the turntable of the Windows setup and copies
/// the bundle to Applications. The copy, the window and the music are the core's (`Nu9veStage`, compiled here from the
/// pinned copy because curado supports macOS 12); here go the words. With nothing to install it gives curado back.
@main
@MainActor
enum CuradoInstaller {
    static let variable = "CURADO_INSTALLER"

    static func main() {
        let environment = ProcessInfo.processInfo.environment
        guard let assets = Bundle.main.url(forResource: "Installer", withExtension: nil) else { return openCurado() }
        CTFontManagerRegisterFontsForURL(assets.appendingPathComponent("Jersey15-Regular.ttf") as CFURL, .process, nil)
        if #available(macOS 13, *), let folder = environment["CURADO_INSTALLER_PICTURES"] { return pictures(assets, URL(fileURLWithPath: folder, isDirectory: true)) }
        guard let install = SelfInstall.offered(app: "curado", variable: variable) else { return openCurado() }
        let page = spec(assets, StageLanguage.of(.main), install: install)
        StageInstaller.run(install, page, silent: environment["\(variable)_SILENT"] != nil)
    }

    /// The same process becomes curado again, which then does not ask for the installer.
    private static func openCurado() {
        let curado = Bundle.main.bundleURL.appendingPathComponent("Contents/MacOS/curado").path
        var arguments: [UnsafeMutablePointer<CChar>?] = ([curado, "--no-install"] + CommandLine.arguments.dropFirst()).map { strdup($0) }
        arguments.append(nil)
        execv(curado, &arguments)
        exit(1)
    }

    /// It may be playing, and quitting would cut the music: the installer never asks it to quit.
    static func open(_ say: StageLanguage) -> StageWait {
        StageWait(title: say("curado está abierto", "curado is open"),
                  text: say("Puede estar sonando, así que yo no lo cierro. Ciérralo cuando quieras y sigo aquí mismo.",
                            "It may be playing, so I won’t quit it. Quit it whenever you like and I’ll go on from here."))
    }

    static func spec(_ assets: URL, _ say: StageLanguage, install: SelfInstall? = nil) -> StageSpec {
        func style(_ id: String, _ label: String, bpm: Double, _ look: StageLook) -> StageStyle {
            let folder = assets.appendingPathComponent(id, isDirectory: true)
            return StageStyle(id: id, label: label, look: look, track: StageTrack(folder: folder, bpm: bpm), open: say("Abrir curado", "Open curado"),
                              ready: say("ya suena", "is playing"), picture: folder.appendingPathComponent("AppIcon.icns"), record: RecordScene.record) {
                RecordScene.painter(assets, sonidero: id == "sonidero")
            }
        }
        var page = StageSpec(
            language: say,
            styles: [
                style("curado", say("Moderno", "Modern"), bpm: 102,
                      StageLook(ink: 0xFFEAF2, paper: 0x260D26, accent: 0xFF6F9A, line: 0x8C4478, selected: 0x4D1B46,
                                go: (0xFF8DB2, 0xFF5D93, 0x2A0716), radius: 14, titleFont: "Jersey15-Regular", titleSize: 34)),
                style("sonidero", "Sonidero", bpm: 84,
                      StageLook(ink: 0xF9EFE6, paper: 0x211514, accent: 0xE0695B, line: 0x86645A, selected: 0x4A261F,
                                go: (0xE37A6C, 0xD66154, 0x1B0B09), radius: 3, titleFont: "Jersey15-Regular", titleSize: 34))
            ],
            size: RecordScene.size, page: RecordScene.page, buttons: RecordScene.buttons,
            what: say("Toca y mezcla la música que ya tienes.", "Play and mix the music you already have."),
            facts: [StageFact(say("Tu música", "Your music"), say("No se mueve", "It stays where it is"))],
            details: [
                StageFact(say("Si ya lo tienes", "If you have it"),
                          say("La nueva reemplaza a la anterior. Si está abierto, espero a que lo cierres.",
                              "The new one replaces the old one. If it is open, I wait until you quit it.")),
                StageFact(say("Tu música", "Your music"),
                          say("Ni tus archivos, ni tu biblioteca, ni tus ajustes se tocan.", "Your files, your library and your settings are not touched.")),
                StageFact("Internet", say("Instalar no lo usa.", "Installing does not use it."))
            ],
            // curado does not read this style: nothing promises that it will look like it.
            question: say("¿Con qué estilo lo instalamos?", "Which style do we install it in?"),
            doing: say("La aguja marca cuánto falta.", "The needle shows how much is left."),
            before: install.map { install in
                { @MainActor in install.running() == nil ? nil : open(say) }
            })
        page.main = RecordScene.main
        page.centered = true
        page.departure = { scene, style, seconds, duration in
            AnyView(RecordExit(scene: scene, style: style, seconds: seconds, duration: duration))
        }
        page.languagePicker = (RecordScene.languages, { spec(assets, $0, install: install) })
        return page
    }

    /// `CURADO_INSTALLER_PICTURES=<folder>` draws every page in both languages there, without opening a window.
    @available(macOS 13, *)
    private static func pictures(_ assets: URL, _ folder: URL) {
        let demo = SelfInstall(app: "curado", source: Bundle.main.bundleURL, folder: URL(fileURLWithPath: "/Applications"), demo: false)
        var missing = 0
        for say in StageLanguage.allCases {
            let all = spec(assets, say)
            for style in all.styles {
                var spec = all
                spec.first = style.id
                let error = SelfInstall.Failure(app: "curado", reason: .space).text(say)
                var waiting = spec
                waiting.before = { open(say) }
                let stills: [(String, StageSpec, StageInstaller.Still)] = [
                    ("inicio", spec, .welcome), ("abierto", waiting, .welcome), ("arrastrar", spec, .drag), ("instalando", spec, .installing(0.6)),
                    ("listo", spec, .done), ("error", spec, .failed(error))
                ]
                for (name, spec, still) in stills {
                    guard let picture = StageInstaller.picture(demo, spec, still), let png = NSBitmapImageRep(cgImage: picture).representation(using: .png, properties: [:]),
                          (try? png.write(to: folder.appendingPathComponent("\(style.id)-\(name)-\(say.rawValue).png"))) != nil else { missing += 1; continue }
                }
            }
        }
        exit(missing == 0 ? 0 : 1)
    }
}
