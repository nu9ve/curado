# Platforms, dependencies and distribution

Start with [Setup](SETUP.md) for the install workflow and agent prompt.

## macOS / Apple Silicon

Bun, stable Rust, full Xcode, CLI tools and macOS SDK. The build uses `xcrun swiftc` for the camera helper and `xcrun clang` with `libtool` to link the viewer and [media controls](ARCHITECTURE.md#mac-media-transport) into the player. The app compiles embedded shader source on the GPU device at runtime. Current local builds are native ARM64. The macOS 12 deployment target still needs verification on older systems.

Signalsmith Stretch 0.1.3 requires C++ compilation and bindgen/libclang. Full Xcode supplies tools on this Mac; if bindgen cannot locate libclang, set `LIBCLANG_PATH` to the actual LLVM/Xcode library directory. These are build requirements, not runtime services/permissions.

```sh
bun install --frozen-lockfile
bun run desktop
bun run desktop:build
bun run installer:mac:check
bun run media:mac:check
```

Output: `target/release/bundle/macos/curado.app`. Lowercase product name; identifier remains `studio.curado.player`, preserving data/preferences. The build signs with the suite's `nu9ve_sign.py` (ADR-041): the only «Apple Development» identity in the keychain (or `CURADO_SIGNING_IDENTITY`, `APPLE_SIGNING_IDENTITY`, `NU9VE_SIGN_IDENTITY`), hardened runtime, `src-tauri/curado.entitlements` (camera only) and a designated requirement by team, so the camera grant survives rebuilds and certificate renewals. Without an identity it falls back to ad hoc and says so; then macOS asks again after every build. This is not notarization. Public distribution needs Developer ID, a signed in-bundle helper and notarization (`nu9ve_sign.py notarize`). No microphone permission: app only plays. Current focused hotkeys need neither Accessibility nor Input Monitoring.

Mac packaging remaps Rust source paths and omits the linker debug map. The [package check](INSTALLER.md#check-a-development-disk-without-launching-curado) runs before release signing. The build also compiles the suite's agent from the pin (`bun run agent:build`) and signs it into `Contents/Helpers/nu9ve` (ADR-057). It needs the core's compiler: `rustup toolchain install 1.99.1`. `bun run desktop:release` signs with Developer ID, notarizes and leaves the `.dmg`, its hash and manifest in `releases/`; it refuses without that certificate and a notary profile (`CURADO_NOTARY_PROFILE`, by default `nu9ve-notary`), and publishes nothing.

The database and demo files live in `~/Library/Application Support/studio.curado.player/`. Use a consistent SQLite backup or quit before copying the database and its sidecars. Older versions may have left `curado visuals.app` in the cache. The embedded viewer neither launches nor deletes it.

Per-user installation/update, without sudo or automatic launch:

```sh
bun run desktop:install
bun run desktop:install --no-build
bun run desktop:install --check
```

Destination: `~/Applications/curado.app`. Script validates signature/identifier, rejects symlink/other-app destinations, verifies copied executable SHA-256, stages then renames with rollback and registers LaunchServices. It refuses to interrupt an open installed app. Identifier/data remain unchanged. Spotlight/Raycast indexing may lag; registration does not prove launch. Quit any other checkout instance before launching installed app or single-instance may focus the old process. `--check` validates the bundle/intended destination without installing; it still checks running-instance safety.

## Windows

Full guide: [curado on Windows](WINDOWS.md), with winget commands, data paths, the feature table and debugging.

Use Bun, Rust MSVC, Microsoft C++ Build Tools, the Windows SDK, LLVM and WebView2. CPAL uses shared WASAPI, midir uses WinMM and Tauri hosts the tray. ASIO is disabled. See [Windows packaging prerequisites](WINDOWS.md#5-build-and-install) for .NET, Python and signing.

`bun run windows:release` builds `CuradoSetup.exe` with an MSIX inside. `bun tauri build` still builds the [legacy NSIS package](INSTALLER.md#the-earlier-installer). The `desktop:build` and `desktop:install` scripts target macOS.

The maintainer played tracks from a rekordbox drive on Windows 11 and installed the MSIX with the existing library. The volume adapter reads serial numbers and free space through kernel32. A Python worker test exercised Demucs on PyTorch. [Open checks](WINDOWS.md#what-is-still-unverified) include packaged playback, controller input, CPU separation, device changes, sleep and scaling. Metal, camera tracking and haptics remain Mac-only.

## Linux

Bun, Rust, C/C++ tools, Tauri GTK/WebKit dependencies and ALSA. Ubuntu 24.04 example:

```sh
sudo apt-get update
sudo apt-get install build-essential pkg-config libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev libasound2-dev libclang-dev patchelf
bun install --frozen-lockfile
bun run desktop
```

This build uses ALSA; PipeWire/Pulse compatibility depends on system configuration. CPAL 0.16 native PipeWire/JACK are not enabled. midir uses ALSA MIDI. Tray availability depends on desktop/extensions, especially GNOME. Wayland can restrict global shortcuts; these shortcuts are focused. Validate explicit exit behavior without a working indicator: close-to-hide applies if tray was created.

The [integrated viewer](CONTROLS.md#integrated-viewer) uses Canvas outside macOS. Verify geometry, playback and shortcuts on each platform. Multi-WebView behavior in the integrated browser also needs platform verification.

## Cross-platform validation

`.github/workflows/check.yml` runs the gates and a no-bundle Tauri build on macOS, Windows and Ubuntu. It runs only by hand (`workflow_dispatch`, Actions › Run workflow), never on push or pull request: the suite decided on 2026-11-16 that the gates run locally before each commit and paid runner minutes are spent only on request. No completed three-platform run is recorded here. A workflow file does not prove execution, and a CI build does not validate drivers, hotplug, hardware or tray. Record runs and the hardware matrix in STATUS/QUALITY.

General requirements: [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/). App does not install drivers/system services. Tauri's integrated child WebView currently requires its `unstable` feature; see ADR-012 before upgrades.

## Icons and fonts

The macOS bundle carries the suite's **Bender** icon (BeatBender), generated while packaging from the pinned nu9ve/core generator (`nu9ve-icon-v1`, ADR-040): `bun run desktop:build` runs `bun run brand:icons`, which writes the icons and a Tauri config overlay to `target/brand-icons`, outside git. That machine needs `brew install librsvg imagemagick`, Pillow and fontTools; the OFL fonts download once to the user's cache.

`scripts/icon.py` still generates curado's own 1024 px icon and `docs/assets/logo.svg` from the same geometry as `src/components/Logo.tsx`: pixel c-ring/axle, coral-to-amber dither, dark squircle. `bun tauri icon <png>` regenerates `src-tauri/icons`, which remain the fallback for `tauri dev`, tests and builds without the generated overlay. Windows release packaging runs the generator.

Fonts are bundled (`@fontsource/*` 5.3.0, Latin, OFL 1.1), never fetched at runtime. Include each family's exact notices when distributing. Signalsmith notices live in `licenses/` and the five font families' OFL texts in `licenses/fonts`; this is not a complete dependency audit. See [Licensing](LICENSING.md).
