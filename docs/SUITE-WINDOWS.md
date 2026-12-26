# curado on Windows within the nu9ve suite

Status: **proposal** (2026-11-09). **Section 2 was carried out on 2026-11-11**. See [The Windows installer](INSTALLER.md) and [ADR-034](DECISIONS.md). Sections 3 to 6 are still proposals from a review of curado, nove and nüün on Windows 11. See [Status](STATUS.md) and [curado on Windows](WINDOWS.md) for verified results. The suite contracts are pinned in this repo: [Windows apps](../vendor/nu9ve-core/contracts/windows-app-v1.md), [theme](../vendor/nu9ve-core/contracts/nu9ve-theme-v1.md) and [keyboard and interaction](../vendor/nu9ve-core/contracts/nu9ve-interaction-v1.md).

## 1. Where curado stands

curado is the suite's **Tauri** case on Windows. It builds and passes `cargo test`, `clippy` and `bun run check` on Windows 11, and `bun run windows:release` packages it (MSIX in its own setup, 2026-12-25). It has not been heard on Windows yet. It brings three lessons the suite has adopted:

- The installer must be run by hand. An agent app packaged as MSIX virtualizes its children's `AppData`, so an installer started from it lands in `Packages\…\LocalCache`.
- `.gitattributes` with LF is required; Git for Windows checks out CRLF by default.
- A Python worker must watch its parent process, not a blocking stdin. Otherwise numpy's DLL load hangs.

What it lacks relative to the suite standards is mostly **identity at install time** and **parity of the common skins**. The native window is already right: it keeps the system title bar on Windows by design.

## 2. Installer with identity (windows-app-v1 §9)

Done as the suite's other apps: an MSIX inside curado's own shaped setup, in one file. [The installers](INSTALLER.md) describes it and [ADR-060](DECISIONS.md) says why it replaced the NSIS installer, which had been branded first (ADR-034).

## 3. Window on Windows (windows-app-v1 §1–§3)

- **Keep the native title bar.** Do not set `decorations: false` to draw custom buttons. On Windows the caption and its buttons belong to the system and stay on the right, with Snap Layouts.
- **Mode.** Pass curado's resolved mode (`nativeWindowTheme()` in `theme.ts`) to the window theme on Windows too, so the caption follows Dark, Light or System. Verify it in the installed app: «system» must not fall back to a generic theme (theme §4).
- **Mica (optional).** Tauri 2 offers `windowEffects: { effects: ["mica"] }` with a transparent window, without a new dependency. Use it only for a glass look like the one the suite gives Cristal. Fall back to solid when Windows' transparency effects are off. Do not use it for the «curado» dither chrome, which is opaque by design.
- **High contrast.** In WebView2, add a `@media (forced-colors: active)` block that maps the roles to system colors (`Canvas`, `CanvasText`, `Highlight`, `HighlightText`, `GrayText`) and drops dither and gradients. The suite contract makes system colors mandatory in high contrast.
- **Scaling.** 125/150/200 % and the always-on-top mini player are already on the [unverified list](WINDOWS.md#what-is-still-unverified).

## 4. Theme parity (nu9ve-theme-v1)

| Item                                              | curado today                                                                    | Suite                                                                   | Proposal                                                                                                                                               |
| ------------------------------------------------- | ------------------------------------------------------------------------------- | ----------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Palette as a pure function with a contrast matrix | Yes (`palette()`, 5×10×3×3)                                                     | Same rule                                                               | Keep. It is the TypeScript reference                                                                                                                   |
| Shared test vectors                               | 110 cases for `accent` and `onAccent`, with all 11 bases in the contrast matrix | [Pinned theme vectors](../vendor/nu9ve-core/data/theme-vectors-v1.json) | Compare the other role colors when the common palettes are adopted                                                                                     |
| Common skins Macintosh, Windows 9x, Terminal      | Missing                                                                         | The same in every app (theme §5)                                        | Port the measures from nüün (`ThemeSkin`, `SurfaceChrome`: 1-bit edges, Win9x bevel highlight/light shadow/dark shadow, Terminal phosphor) to `STYLES` |
| Contrast skin                                     | To be asked                                                                     | One opposite of the original                                            | Ask the maintainer (gothic, y2k, pixel or minimal)                                                                                                     |
| Fonts                                             | Local OFL (Fontsource)                                                          | Packaged OFL, system fallback                                           | Already right. nüün on Windows still lacks them                                                                                                        |

## 5. Keyboard (nu9ve-interaction-v1)

curado is the suite's most complete keyboard app: a catalog, badges with an Option layer, remapping and a context footer. On Windows, labels already say `Alt` and `Ctrl`. Two items remain:

- Alt combinations reaching WebView2 are unverified. Alt alone may open nothing, because WebView2 has no menu bar, so it does not conflict with KeyTips.
- The suite's common keys on Windows: Ctrl+, for Settings, Ctrl+/ for shortcuts, F1 for Help, F11 for full screen. Check that the keyboard map lists them and that none collides with the two-hand deck layout.

## 6. QA isolation and diagnosis

- Propose a `CURADO_QA_ROOT`, following `NOVE_QA_ROOT` and `NUUN_QA_ROOT`. It would point the library, preferences and caches to a temporary root, so visual checks on Windows never touch `%APPDATA%\studio.curado.player`. This needs a decision because curado's maintainer limits visual tests; the variable only enables them on request.
- When the maintainer asks for a GUI check, the suite's scripts already work on any top-level window: `scripts/windows/capture-window.ps1` (PrintWindow) and `ui-invoke.ps1` (UI Automation, the tree Narrator uses). WebView2 content appears as a separate fragment, which `ui-invoke.ps1` walks node by node.

## 7. Suggested order

1. ~~The installer~~ Done 2026-12-25 as an MSIX in its own setup, installed for real once; next is the rest of its list.
2. `forced-colors` block and the native window theme on Windows.
3. Common skins with their measures from nüün, then shared vectors for them.
4. Decide on `CURADO_QA_ROOT`.

None of these touches the audio callback, the engine or the library. Follow [Quality](QUALITY.md) before calling any of it shipped.
