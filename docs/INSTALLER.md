# The installers

On Windows, curado installs from **`CuradoSetup.exe`**: one file with a window shaped like a turntable, music and two styles, that carries curado's package inside. It says what it installs, where and which version before anything happens, needs no administrator to install, never closes curado, and leaves an app that is removed from **Settings → Apps**. Decision: [ADR-060](DECISIONS.md). Evidence and limits: [Status](STATUS.md). How to build it: [curado on Windows](WINDOWS.md#5-build-and-install). For the Mac, see [below](#on-macos).

**It has installed curado on one real PC** (2026-12-25). What was seen and what is missing: [What is verified](#what-is-verified).

## What the user meets

| Page     | What it shows                                                                                                                            | Buttons                                   |
| -------- | ---------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------- |
| Welcome  | What it is, the version (and the installed one it goes over), where, your music, the style and **Detalles**                              | **Instalar** or **Actualizar** · Ahora no |
| Progress | Windows' real percentage; the record gains speed and the needle shows how much is left                                                   | Cancelar                                  |
| Finish   | Where it opens, how it is removed, that the library stays and, only if the earlier installation could not be removed, why and its button | **Abrir** · Quitarla · Cerrar             |

- **The style** (Moderno or Sonidero) is only the setup's. curado keeps its own theme, and nothing promises otherwise.
- **The record can be played.** A click on the vinyl stops it or starts it, holding it brakes it, and dragging it scratches the music at the speed of the hand, also while installing. In silence it stays still and only the dust lives; while installing it turns anyway, because it advances. It only plays: the install, its percentage and the needle do not depend on it. The letters and the base move the window. The engraved text turns with the hand. The needle follows progress. On opening, the grooves draw inward and pixels disperse to the sound of the opening cue. Muting, high contrast or disabling animations skips the visual transition.
- **curado is open:** the welcome page says so and waits, looking every second, and goes on by itself when you close it. It offers no button to close it, because curado may be playing.
- **The earlier installer's curado (0.1.0, NSIS).** Only one curado stays. The first page says that it replaces it and, once the new one is installed, the setup removes it, also with `--quiet`. It runs that version's own uninstaller with `/S`: removing the library is a check box of its window, which `/S` never shows. Both versions use the same library.
- **Its file can have any name.** A browser adds «(1)» and a release adds the version. The setup rehearsed is the one published, with its published name and pressing **Instalar**: 0.2.0.5 was rehearsed as `CuradoSetup.exe` and its window closed by itself under its published name.
- **WebView2 is missing:** it says so before offering to install. Windows 11 brings it.
- **The first time on a PC,** Windows does not know the certificate, `CN=nu9ve.xyz`, which nu9ve makes itself: its name is what Windows shows. The setup offers to trust it, the only step that asks for an administrator, and says so. A public signature removes that step.

## Command line

| Run                             | Does                                                                                                |
| ------------------------------- | --------------------------------------------------------------------------------------------------- |
| `CuradoSetup.exe`               | The pages above                                                                                     |
| `… --demo`                      | Walks every page and writes nothing; the first page says it is a demonstration                      |
| `… --quiet` or `/quiet`         | No window: installs and writes one line. With curado open it does not install and does not close it |
| `… --skin curado` or `sonidero` | Opens in that style                                                                                 |
| `… --package <file.msix>`       | Installs another package of curado, never of another app                                            |

Exit codes: `0` installed, `1` failed (also "curado is open" without a window), `2` arguments or package refused, `3` cancelled. `NU9VE_SETUP_SILENT=1` opens it without sound. A silent run never removes the earlier installation: its line says it is there.

## Behaviour

| Rule                            | How                                                                                                                                                                                                      |
| ------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Per user, no administrator      | An MSIX installed with Windows' own package API                                                                                                                                                          |
| All or nothing                  | Windows undoes a cancelled or failed install                                                                                                                                                             |
| Never ends a running app        | `InstalledCurado.Wait` looks for a curado running from either installation and only waits. A test fails if the setup's code learns to end a process                                                      |
| Installs only what it carries   | The package and the certificate are checked against SHA-256 compiled into the setup, and held open until it finishes. The package leaves the setup once its window is open: the antivirus reads it whole |
| The library is not its business | The package virtualizes no writes, so the library stays in `%APPDATA%\studio.curado.player`, where the earlier installer had it. Uninstalling leaves it there                                            |
| Asks for nothing more           | The package declares no camera, microphone, file types, background task or start with Windows                                                                                                            |
| Can be quieted and stopped      | Mute is on every page; motion stops with Windows' animations off; it starts silent with a screen reader                                                                                                  |

## Files

| File                                                  | What it is                                                                                                      |
| ----------------------------------------------------- | --------------------------------------------------------------------------------------------------------------- |
| `installer/windows/Curado.Setup/CuradoSetup.cs`       | Words, colors, outline and where the page goes                                                                  |
| `installer/windows/Curado.Setup/InstalledCurado.cs`   | What this PC already has: a curado that is open, the earlier installation, WebView2                             |
| `installer/windows/Curado.Setup/RecordScene.cs`       | The drawing: one screen of dots, the legend and the arm                                                         |
| `installer/windows/Curado.Setup/Assets/<style>`       | Two takes of the same music, a strip of effects (the last one, `open`, is the entrance to the app) and the icon |
| `installer/windows/Package/AppxManifest.template.xml` | The package's manifest                                                                                          |
| `scripts/windows-release.ts`                          | Icons, notices, `curado.exe`, the package and the setup around it                                               |
| `scripts/setup.test.ts`                               | The rules above as tests, part of `bun run check`                                                               |
| `vendor/nu9ve-core/windows/Nu9ve.Stage`               | The window, pages, sound and package checks, shared by the suite. Never edited here                             |
| `vendor/nu9ve-core/scripts/windows/package-msix.ps1`  | Packs and signs. Never edited here                                                                              |

```powershell
bun run installer:check              # the setup and the earlier installer compile
bun run windows:release              # everything, into target\windows\setup\CuradoSetup.exe
bun run windows:release --package    # only the package and the setup, with the last curado.exe
```

What it builds names no person: compilers write the paths they saw into a program, so `windows-release.ts` maps the checkout to `curado` and the rest of the home folder to `home`, and stops if either is still inside.

It carries .NET and the Windows App SDK uncompressed, because the suite's rules for Windows do not allow executable packers: 226 MiB, against 4.7 MiB for the NSIS installer.

## The earlier installer

The NSIS installer of [ADR-034](DECISIONS.md) made curado 0.1.0's setup: 4.7 MiB, in Spanish and English, into `%LOCALAPPDATA%\curado`. It stays in `src-tauri/windows/` until `CuradoSetup.exe` has installed curado for real and passed the list below; then it goes. `bun tauri build` still makes it, unsigned, as `target\release\bundle\nsis\curado_<version>_x64-setup.exe`. `/DEMO` walks its pages and writes nothing, `/S` installs silently, and it never closes curado either.

`scripts/installer-art.ts` generates its art, colors and font from the theme, and the Mac's disk image takes its drawing tools and the nu9ve signature from there. `installer.nsi` is Tauri's template (tauri-cli 2.12.4) with every change marked `curado:`; `scripts/installer-check.ts` compiles it and `scripts/installer.test.ts` holds its rules.

## How it talks

Both installers now start in the system language and offer ES and EN. The published Windows 0.2.0.8 still speaks Spanish only. Its voice:

1. **Facts first.** What, where, which version, your data and permissions are each said once, plainly.
2. **A button says what it does.** Instalar, Actualizar, Quitarla. Nothing playful on something that removes.
3. **Mexican and light.** Sayings and wordplay: _pásale a lo barrido_, _la toco, pero no la muevo_, _ahí nos vidrios_. Nothing crude, nothing at the user's expense, nothing that must be explained to be understood. When the joke and the fact compete, the fact wins.
4. **Errors say what to do.** A light title (_Algo tronó_), then the next step.
5. **The setup is "I", the user is "tú".** _Yo no lo cierro._

## What is verified

On Windows 11 Pro 21H2 (22000) at 100 % (2026-12-25):

- The maintainer installed 0.2.0 from Explorer and reports that it went very well. Windows lists the package as healthy, and curado opened from it with the library that 0.1.0 used, in the same folder.

Before that, without installing:

- The demonstration of the finished setup runs to the end in both styles. Its window goes at once and the entrance sounds whole.
- With `--quiet`, a wrong argument, another app's package and a damaged one are refused in words, and nothing is written.
- The setup finds the 0.1.0 of the earlier installer. The offer to remove it was seen on the last page with a stand-in for the uninstaller: working, failing and done.
- The package has curado's identity, its licenses and third-party notices, and `curado.exe` asks for no component that Windows lacks.
- `scripts/setup.test.ts` passes.
- By the maintainer, with 0.2.0.7 downloaded: past SmartScreen, trusting the certificate, installing, opening, the record under the hand and its sound. Running it again with the same version installed ends well too.

**Not verified**, all of it for a person at the PC, from Explorer:

- Any of it on another PC than the maintainer's.
- Playing, a MIDI controller and stem separation in the packaged curado, one by one.
- The setup removing the earlier installation by itself. On that PC the same uninstaller was run by hand with `/S`: only the 0.2.0 stayed, and every file of the library was identical. The setup did only offer it then.
- The wait with curado open, cancelling a real install, an update over an earlier package, and uninstalling.
- 150 %, high contrast, keyboard and Narrator.

## On macOS

The download is a disk image with only curado on the record's label. A double click opens the turntable, which installs curado in Applications, or wherever it already is, and ejects the disk on leaving ([ADR-061](DECISIONS.md)). Whoever prefers to drag has **Prefiero arrastrar** inside.

It starts in the system language. ES and EN switch the installer between Spanish and English at any step, keeping the music, chosen style and progress. This choice applies to the installer alone. The two styles and the music come from the Windows setup. Installing asks for no password and waits for the person to quit curado.

The lower right console holds the language switch and the primary action, including Install again, Cancel and Open curado. The page stays centered on the label. The legend and grooves follow the same angle, including when dragged backwards. The record accelerates with progress to 33⅓ rpm. Holding the record changes the music without slowing down the copy. The installer style does not set the app theme.

Open curado starts the player under the window. With sound and motion enabled, the window follows the actual playback position of the selected style's open effect. On the accent around 830 ms the center starts breaking up. A spiral of dots carries the edges away as the sound fades. Closing normally skips this. A failed launch restores the controls.

In demo mode, try switching languages halfway through, cancelling, going back and completing the demo in the other style. Follow one word around the ring while dragging and releasing. Open curado ends the demo without launching the player.

| File                                              | What it is                                                                                        |
| ------------------------------------------------- | ------------------------------------------------------------------------------------------------- |
| `installer/macos/Installer/CuradoInstaller.swift` | Words in both languages, colors, and when it has nothing to do                                    |
| `installer/macos/Installer/RecordExit.swift`      | The dither and dust that follow the playback cursor of the opening sting                           |
| `installer/macos/Installer/RecordScene.swift`     | The turntable of `RecordScene.cs`, with a wider label                                             |
| `src-tauri/src/self_install.rs`                   | When curado hands over to it: opened from a read-only volume                                      |
| `scripts/build-installer.ts`                      | Compiles it for macOS 12 and says what it carries; `sign-local.ts` puts it in the bundle          |
| `installer/macos/window.json`                     | The disk window's size and where the icon goes, for the generator and for the core                |
| `installer/macos/window@2x.png`                   | **Generated** by `scripts/dmg-art.ts`. Do not edit                                                |
| `vendor/nu9ve-core/swift/Sources/Nu9veStage`      | The window, the copy, the signature check and the sound. Never edited here                        |
| `vendor/nu9ve-core/…/nu9ve_dmg.py`                | Builds the image and its window. Checks that the name below the icon reads in light and dark mode |

```bash
bun run dmg:art            # after changing the colors, the mark or window.json
bun run desktop:release    # build, sign, send to Apple, and leave the .dmg in releases/
bun run installer:mac --pictures /some/folder    # every page, in both languages and styles

# the built app: show it without installing, or install in a folder
open -n --env CURADO_INSTALLER=demo target/release/bundle/macos/curado.app
open -n --env CURADO_INSTALLER=/absolute/folder target/release/bundle/macos/curado.app
```

`CURADO_INSTALLER_SILENT=1` opens it without sound, and `--no-install` opens curado from the disk.

To look at the window without signing or sending anything: `python3 -I vendor/nu9ve-core/scripts/nu9ve_dmg.py curado.app test.dmg --window installer/macos`.

For development, `bun run desktop:install` still puts the app in `~/Applications`.
