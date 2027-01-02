# curado on Windows within the nu9ve suite

The [Windows guide](WINDOWS.md) records build and test evidence. Sections 3–6 below describe proposals and checks against the pinned [Windows](../vendor/nu9ve-core/contracts/windows-app-v1.md), [theme](../vendor/nu9ve-core/contracts/nu9ve-theme-v1.md) and [interaction](../vendor/nu9ve-core/contracts/nu9ve-interaction-v1.md) contracts.

## 1. Where curado stands

curado uses Tauri. The maintainer played music on Windows 11 and installed an MSIX in December 2026. The [test and Clippy fixes](WINDOWS.md#3-install-dependencies-and-run-the-checks) still need a native run. Keep these platform lessons in mind.

- The installer must be run by hand. An agent app packaged as MSIX virtualizes its children's `AppData`, so an installer started from it lands in `Packages\…\LocalCache`.
- `.gitattributes` with LF is required; Git for Windows checks out CRLF by default.
- A Python worker must watch its parent process, not a blocking stdin. Otherwise numpy's DLL load hangs.

The app uses the system title bar. High contrast is pending. The registry and controller integration now need [native package verification](WINDOWS.md#suite-integration).

## 2. Installer with identity (windows-app-v1 §9)

Done as the suite's other apps: an MSIX inside curado's own shaped setup, in one file. [The installers](INSTALLER.md) describes it and [ADR-060](DECISIONS.md) says why it replaced the NSIS installer, which had been branded first (ADR-034).

## 3. Window on Windows (windows-app-v1 §1–§3)

- **Keep the native title bar.** Do not set `decorations: false` to draw custom buttons. On Windows the caption and its buttons belong to the system and stay on the right, with Snap Layouts.
- **Mode.** Pass curado's resolved mode (`nativeWindowTheme()` in `theme.ts`) to the window theme on Windows too, so the caption follows Dark, Light or System. Verify it in the installed app: «system» must not fall back to a generic theme (theme §4).
- **Mica (optional).** Tauri 2 offers `windowEffects: { effects: ["mica"] }` with a transparent window, without a new dependency. Use it only for a glass look like the one the suite gives Cristal. Fall back to solid when Windows' transparency effects are off. Do not use it for the «curado» dither chrome, which is opaque by design.
- **High contrast.** In WebView2, add a `@media (forced-colors: active)` block that maps the roles to system colors (`Canvas`, `CanvasText`, `Highlight`, `HighlightText`, `GrayText`) and drops dither and gradients. The suite contract makes system colors mandatory in high contrast.
- **Scaling.** 125/150/200 % and the always-on-top mini player are already on the [unverified list](WINDOWS.md#what-is-still-unverified).

## 4. Theme parity (nu9ve-theme-v1)

| Item                                              | curado today                                                    | Suite                                                                   | Proposal                                                                                                                                               |
| ------------------------------------------------- | --------------------------------------------------------------- | ----------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Palette as a pure function with a contrast matrix | Yes (`palette()`, 5×10×3×3)                                     | Same rule                                                               | Keep. It is the TypeScript reference                                                                                                                   |
| Shared test vectors                               | Tests cover shared roles in 110 skin vectors and 44 era vectors | [Pinned theme vectors](../vendor/nu9ve-core/data/theme-vectors-v1.json) | Check native appearance and high contrast on Windows                                                                                                   |
| Common skins Macintosh, Windows 9x, Terminal      | Missing                                                         | The same in every app (theme §5)                                        | Port the measures from nüün (`ThemeSkin`, `SurfaceChrome`: 1-bit edges, Win9x bevel highlight/light shadow/dark shadow, Terminal phosphor) to `STYLES` |
| Contrast skin                                     | To be asked                                                     | One opposite of the original                                            | Ask the maintainer (gothic, y2k, pixel or minimal)                                                                                                     |
| Fonts                                             | Local OFL (Fontsource)                                          | Packaged OFL, system fallback                                           | Already right. nüün on Windows still lacks them                                                                                                        |

## 5. Keyboard (nu9ve-interaction-v1)

curado is the suite's most complete keyboard app: a catalog, badges with an Option layer, remapping and a context footer. On Windows, labels already say `Alt` and `Ctrl`. Two items remain:

- Alt combinations reaching WebView2 are unverified. Alt alone may open nothing, because WebView2 has no menu bar, so it does not conflict with KeyTips.
- The suite's common keys on Windows: Ctrl+, for Settings, Ctrl+/ for shortcuts, F1 for Help, F11 for full screen. Check that the keyboard map lists them and that none collides with the two-hand deck layout.

## 6. QA isolation and diagnosis

- Propose a `CURADO_QA_ROOT`, following `NOVE_QA_ROOT` and `NUUN_QA_ROOT`. It would point the library, preferences and caches to a temporary root, so visual checks on Windows never touch `%APPDATA%\studio.curado.player`. This needs a decision because curado's maintainer limits visual tests; the variable only enables them on request.
- When the maintainer asks for a GUI check, the suite's scripts already work on any top-level window: `scripts/windows/capture-window.ps1` (PrintWindow) and `ui-invoke.ps1` (UI Automation, the tree Narrator uses). WebView2 content appears as a separate fragment, which `ui-invoke.ps1` walks node by node.

## 7. Suggested order

Follow the [roadmap](ROADMAP.md#delivery-order). Validate the current setup first. Then address high contrast, keyboard access and native window behavior. For the registry, agent, controller and stem worker changes see [suite integration](SUITE.md#suggested-delivery-order). Keep the QA root and additional skins as proposals.
