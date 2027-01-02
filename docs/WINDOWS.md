# curado on Windows

Install, build, run and debug curado on Windows 10/11 x64. Start with [Setup](SETUP.md) for the general workflow and [Platforms](PLATFORMS.md) for how each OS differs. This page is the Windows detail: exact prerequisites, commands for PowerShell, which features have a Windows adapter, which are macOS only, and how to debug.

**First verified on 2026-11-06**, Windows 11 Pro 26200, x64, Rust 1.99.1 MSVC, Bun 1.4.4, LLVM 23.1.5, Visual Studio Build Tools 2022 17.14 and WebView2 156. Those checks passed on the November revision. For fixes awaiting a Windows run see [the checks](#3-install-dependencies-and-run-the-checks). **Installed, opened and heard on 2026-12-23** on a second PC: Windows 11 Pro 21H2 (22000), AMD FX-6100, 8 GB, Rust 1.99.1, Bun 1.4.5, LLVM 23.1.7 and Visual Studio Community 2026 (MSVC 14.52). See [Status](STATUS.md) for what was tried and [What is still unverified](#what-is-still-unverified).

## 1. Prerequisites

| Tool                      | Why                                                  | Install                                                                 |
| ------------------------- | ---------------------------------------------------- | ----------------------------------------------------------------------- |
| Git for Windows           | Source checkout                                      | `winget install --id Git.Git -e`                                        |
| Rust, MSVC toolchain      | Engine and app (`x86_64-pc-windows-msvc`)            | `winget install --id Rustlang.Rustup -e`, then `rustup default stable`  |
| Visual Studio Build Tools | MSVC linker, C++ compiler for Signalsmith and SQLite | Workload **Desktop development with C++** with a **Windows 10/11 SDK**  |
| LLVM (libclang)           | `bindgen` for Signalsmith Stretch                    | `winget install --id LLVM.LLVM -e`                                      |
| Bun 1.4+                  | Frontend, scripts and Tauri CLI                      | `winget install --id Oven-sh.Bun -e`                                    |
| WebView2 Runtime          | The app's WebView                                    | Preinstalled on Windows 11; on Windows 10 install the Evergreen runtime |

Build Tools from the command line, if they are missing:

```powershell
winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

The LLVM folder that Visual Studio Build Tools ships under `VC\Tools\Llvm` usually only holds `clang-format` and `clang-tidy`, without `libclang.dll`. Install LLVM separately as above. curado's build finds `C:\Program Files\LLVM\bin\libclang.dll` on its own; set `LIBCLANG_PATH` only if LLVM lives elsewhere.

Visual Studio 2026 with the same workload also works. Bun 1.4 runs on x64 processors without AVX2.

`bun run check` also calls `python3`, which Python's Windows installer does not provide: without it the reference validator of the command catalog fails. A copy of `python.exe` named `python3.exe` in a virtual environment, first in `PATH`, is enough.

**Open a new terminal after installing.** winget changes `PATH`, and a terminal opened before does not see `bun` or `clang`. Check:

```powershell
git --version
rustc -vV          # host: x86_64-pc-windows-msvc
bun --version      # 1.4 or newer
clang --version
Test-Path "C:\Program Files\LLVM\bin\libclang.dll"
```

## 2. Get the source

```powershell
git clone https://github.com/nu9ve/curado.git
cd curado
```

The repository keeps LF line endings through `.gitattributes`, whatever `core.autocrlf` says; Git for Windows sets it to `true` by default. **A checkout made before `.gitattributes` existed** has CRLF files, and `bun run format:check` then fails on every file. Fix it without losing work: commit or stash your changes, then

```powershell
git rm -r --cached -q .
git reset --hard
```

or, with local changes you want to keep, convert only the tracked text files from Git Bash: `git ls-files --eol | awk '$2=="w/crlf"{sub(/^[^\t]*\t/,"");print}' | xargs sed -i 's/\r$//'` and then `git add --renormalize .`.

## 3. Install dependencies and run the checks

```powershell
bun install --frozen-lockfile
bun run check
bun run core:check
bun run build
bun run format:check
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

The first Rust build compiles Signalsmith's C++ and takes several minutes; later ones are incremental. Keep `Cargo.lock` and `bun.lock` unchanged.

On 2026-12-23, 141 audio and 30 MIDI tests passed on Windows. The app tests could only start with a sidecar manifest. One path test then failed. Clippy reported 22 unused items and the theme matrix timed out on the slower PC. The following changes need a native rerun.

| Check                                                      | Expected result on x64 MSVC                                                                                                                                                                                                                                                                                         |
| ---------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `cargo test -p curado --lib --locked`                      | Run from a fresh target directory without a sidecar. The test executable should load `TaskDialogIndirect` using Common Controls 6. The harness links Tauri's `resource.lib` only under `cfg(test)`. If startup fails, inspect manifest resource 1 with `mt.exe` and check the generated resource name in `OUT_DIR`. |
| `only_an_installed_copy_writes_without_an_explicit_folder` | A drive-less `/Users/a` cannot supply an absolute Windows home. The shared Applications root still covers direct installs, one subfolder and rejection of deeper paths. Windows publishing stays disabled.                                                                                                          |
| Workspace Clippy                                           | The Unix controller adapter and Mac registry writer compile only where used. The platform-neutral tests still run.                                                                                                                                                                                                  |
| `bun run check`                                            | The full contrast matrix alone gets 20 seconds. All other tests retain their usual limits.                                                                                                                                                                                                                          |

On Mac, a temporary copy with the Unix and Mac branches disabled in the three affected modules reproduced all 22 diagnostics and passed after the changes. A minimal x64 PE linked with LLVM carried Tauri's Common Controls 6 manifest. Both checks are diagnostic. The actual Rust harness and Windows loader still need the run above.

Some tests are ignored because they need real data. That is fewer than on macOS on purpose: tests that drive a `#!/bin/sh` stand-in process (stems, camera helper), or use Unix symbolic links (drive browsing, rekordbox XML) only exist on Unix. The callback allocation audit runs here for Rust allocations; only its hook on the C++ system allocator is macOS only.

## 4. Develop

```powershell
bun run desktop
```

Starts Vite on `127.0.0.1:1420` and the native app in debug, with a console that shows Rust's output. `bun run dev` alone is a browser preview **without native audio**, as on every OS.

## 5. Build and install

```powershell
bun run windows:release
```

It generates the icons and the third-party notices, builds `curado.exe` and the public agent `nu9ve.exe` with the pinned toolchain for the agent, packs both in an MSIX, signs it with the self-signed `CN=nu9ve.xyz` certificate and puts the setup around it. It prints the size, the SHA-256 and who signed it. `bun run windows:release --package` repeats only the package and the setup. Do not use `bun run desktop:build` or `bun run desktop:install`: they are macOS only. `bun tauri build` alone makes the [earlier NSIS installer](INSTALLER.md#the-earlier-installer).

Besides the [prerequisites](#1-prerequisites) it needs the .NET 10 SDK, a Windows SDK with `makeappx` (10.0.22000 or later) and Python 3 with `py -3 -m pip install Pillow fontTools resvg-py`. If `cargo` says that the `stable` toolchain is missing its manifest, reinstall it, or build with another for that terminal: `$env:RUSTUP_TOOLCHAIN = "1.99.1"`.

`.cargo/config.toml` links the C and C++ runtimes into `curado.exe` (ADR-059). Without it the app needs `MSVCP140.dll`, which Windows does not include, and would not open on a PC without Microsoft's redistributable. After a toolchain change, `dumpbin /dependents target\release\curado.exe` must list neither `MSVCP140.dll` nor `VCRUNTIME140.dll`.

Output, under `target\`:

| File                                | What it is                                                      |
| ----------------------------------- | --------------------------------------------------------------- |
| `windows\setup\CuradoSetup.exe`     | The one file to give someone: the setup with the package inside |
| `windows\SHA256SUMS.txt`            | Its SHA-256, to publish beside it                               |
| `windows\curado-<version>-x64.msix` | The package alone. Its fourth number goes up with each build    |
| `release\curado.exe`                | The app itself, runnable in place for a quick try               |

[The installers](INSTALLER.md) describes the setup, its switches and what is verified. It installs per user, adds curado to the Start menu and to **Settings → Apps**, and keeps the library. On first use Windows may warn and the setup may request administrator approval to trust the certificate. An earlier package signed for local development has a different publisher identity. A public signature is a release gate in [Quality](QUALITY.md).

To update, run the new setup. **If curado is open it waits for you to close it; it never closes it**, so a set is not cut. Do not end the process from Task Manager during a set either. If the PC still has the 0.1.0 of the earlier installer, the setup removes it after installing, and says so first.

To look at the setup without installing anything:

```powershell
target\windows\setup\CuradoSetup.exe --demo
```

**Install yourself, from Explorer or your own terminal.** Some agent apps on Windows, including the Claude desktop app, are MSIX packages, and Windows redirects what their child processes write under `AppData` into the package's own folder. An agent can build the setup; installing is better done by hand.

**Trying a build without installing.** Run `target\release\curado.exe` in place. From your own terminal or Explorer it uses the real library in `%APPDATA%\studio.curado.player`. Started by an agent app packaged as MSIX, its library, settings and MIDI mappings land in that package's folder instead, so a try from an agent is a clean QA run that never touches your library; close it like any app. To try a MIDI controller this way, close other DJ software first and choose its port in **Configuración → MIDI** ([MIDI](MIDI.md)).

## Suite integration

Run a full `bun run windows:release` first. The `--package` shortcut reuses the previous player, agent, notices and icons. Use the x64 Rust toolchain from `vendor/nu9ve-core/rust/rust-toolchain.toml`. The installed MSIX is required for these checks.

1. Check the payload and notices for both executables. Confirm the manifest has one execution alias, `curado-engine.exe`. Verify the package signature and the real `%LOCALAPPDATA%/nu9ve/installed/curado.json` after opening the installed app. Compare its publisher ID, package path, version and orange color. From outside the package send an `engine_info` request through the alias with `serve`. Expect `curado-engine/1` and no window.
2. On a clean test account, decline the first-use offer and restart. It must stay dismissed. Activate through Settings → MIDI and check the per-user scheduled task and real agent folder. Verify update, start and failure states. An unpackaged copy must never run an adjacent `nu9ve.exe`.
3. With a suite page targeting a test playlist, try ordered and shuffled play with curado closed and already open. Check `--background`, no focus theft and a normal open afterward. Repeat with the grid disabled. Verify saved playlist order and repeat-all.
4. Test the named pipe with the agent present, absent, disconnected during a held pad and restarted. Check direct MIDI fallback, release and LED ownership, reconnection and no doubled actions. Repeat with a class-mapped controller. Confirm normal library import and playback with no nüün installed.

## Where curado keeps things

| What                      | Where                                                                   |
| ------------------------- | ----------------------------------------------------------------------- |
| Library and settings      | `%APPDATA%\studio.curado.player\curado.sqlite` (with `-wal` and `-shm`) |
| Demo session, stems, etc. | `%APPDATA%\studio.curado.player\`                                       |
| Caches                    | `%LOCALAPPDATA%\studio.curado.player\`                                  |
| WebView2 profile          | `%LOCALAPPDATA%\studio.curado.player\EBWebView\`                        |

Copy the SQLite file only with curado closed. Uninstalling does not remove these folders, and removing tracks from the library never deletes your music.

## What works on Windows, and how

| Area                     | On Windows                                                                                                                                                                                      |
| ------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Audio output             | CPAL over **WASAPI**, shared mode. ASIO is not enabled. Without any output at launch, curado tries the default output every 2 s and starts the engine once one appears.                         |
| Pitch and key lock       | Signalsmith Stretch, compiled with MSVC and bindgen/libclang. Builds and passes the engine tests.                                                                                               |
| MIDI and MIDI Learn      | midir over **WinMM**. A Pioneer DDJ-SB was captured here and has a preset; see [MIDI](MIDI.md).                                                                                                 |
| Keyboard                 | The same keys. **Option is Alt**: Alt with a hot cue's number fires a sample, Alt with a control's key and arrows sets the mixer. Badges and help say `Alt` and `Ctrl`, as the keys print them. |
| Window                   | Native Windows title bar. The integrated header with traffic lights is macOS only, by design.                                                                                                   |
| Tray and single instance | Tauri tray icon in the notification area; a second launch focuses the first.                                                                                                                    |
| Drives and rekordbox USB | Letters `D:` to `Z:` are listed as drives. rekordbox XML writes `file://localhost/C:/…` locations.                                                                                              |
| Moved files and drives   | Size and fingerprint as everywhere; the drive's id is the **volume serial number** (`GetVolumeInformationW`), so a USB that comes back under another letter heals.                              |
| Free space for stems     | `GetDiskFreeSpaceExW`, space available to the user.                                                                                                                                             |
| Stems                    | Demucs on PyTorch through `scripts\setup-separation.ps1`, verified end to end; see [Stems on Windows](#stems-on-windows).                                                                       |
| Integrated web explorer  | WebView2 child WebView, same isolation and CSP as on macOS.                                                                                                                                     |
| Integrated viewer        | Canvas renders reduced versions of the ten scenes. Verify docking, scaling and keyboard controls on Windows. Metal is macOS-only.                                                               |
| Camera hands and face    | **macOS only** (Vision). The XY pads work by pointer and finger.                                                                                                                                |
| Force Touch haptics      | **macOS only.** No haptics; controls work without them.                                                                                                                                         |

## Stems on Windows

Optional, and outside the app: Demucs 4 on PyTorch, on the CPU. With [uv](https://docs.astral.sh/uv/), which brings its own Python, from your own terminal in the checkout:

```powershell
winget install --id astral-sh.uv -e
# open a new terminal, then:
powershell -ExecutionPolicy Bypass -File scripts\setup-separation.ps1
```

It makes `%APPDATA%\studio.curado.player\separation` with the versions pinned in `scripts\requirements-separation-windows.txt` (Demucs 4.0.1, torch 2.15.0 CPU, torchaudio 2.11.1, numpy 2.5.4), about 700 MB, and touches no global Python. curado finds it by itself; any other Python with Demucs can be chosen in **Configuración → Audio**. The model, about 80 MB, downloads into curado's cache (`%LOCALAPPDATA%\studio.curado.player\separation\torch`) on the first separation, not into `~\.cache\torch`.

**Verified 2026-11-06 on Windows 11, through curado's real process path (`real_stems`, `real_cancel`):** an 8 s signal became four stems in 49 s including the model download; cancelling during the separation ended the worker in 14 ms with no process left behind and the job folder gone. A real track, its time and memory on a CPU, and a separation started from the app's interface are not tried.

How it differs from macOS:

- **Stems stay WAV.** macOS compresses them to FLAC with `afconvert`; Windows has no such tool, so stems take about three times the space and count that way against the limit.
- **CPU unless CUDA.** PyPI's torch for Windows is CPU only. A CUDA build of torch on an NVIDIA GPU is used automatically when present; that is untried.
- **The worker watches curado's process, not its standard input.** A thread blocked reading a synchronous pipe made numpy's DLL load wait forever (its C runtime asks Windows about standard input), so the worker hung before loading the model. On Windows it now waits on curado's process handle instead, which also works through a venv's launcher `python.exe`.
- **No console windows.** Python starts with `CREATE_NO_WINDOW`.
- **Run the setup script yourself.** From an agent app packaged as MSIX, `uv` fails with "Missing expected target directory for Python minor version link", because Windows redirects its `AppData` writes into the package.

## Debugging

| Symptom                                                                                                        | What to do                                                                                                                                                                                                                                                                          |
| -------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `bun` or `clang` not recognized right after installing                                                         | Open a new terminal; winget updated `PATH` for new ones only.                                                                                                                                                                                                                       |
| `Unable to find libclang` / `couldn't find any valid shared libraries matching: ['clang.dll', 'libclang.dll']` | Install LLVM (`winget install LLVM.LLVM`). If it is not in `C:\Program Files\LLVM`, set `$env:LIBCLANG_PATH = "<LLVM>\bin"` before building.                                                                                                                                        |
| `link.exe` not found, `cl.exe` not found, missing `windows.h`                                                  | Build Tools lack the C++ workload or a Windows SDK. Add **Desktop development with C++** in the Visual Studio Installer.                                                                                                                                                            |
| `bun run format:check` fails on almost every file                                                              | CRLF checkout from before `.gitattributes`: see [Get the source](#2-get-the-source).                                                                                                                                                                                                |
| `error[E0433]: cannot find unix in os` in a test                                                               | A new test uses a Unix-only API. Gate it with `#[cfg(unix)]`, as the process tests in `stems.rs` and `tracking.rs` are.                                                                                                                                                             |
| The installed app prints nothing                                                                               | Release builds are GUI apps without a console. Run `bun run desktop` for Rust output, or `$env:RUST_BACKTRACE = "1"; .\target\debug\curado.exe` after `cargo build -p curado`.                                                                                                      |
| Inspecting the interface                                                                                       | In `bun run desktop`, right-click → **Inspect** opens WebView2's DevTools. Release builds do not have them.                                                                                                                                                                         |
| Footer says **sin salida de audio**; loading a track says "Sin salida de audio…"                               | Windows has no output device: nothing in the headphone jack and no speakers enabled. Plug something in, or enable it in **Settings → System → Sound**; curado starts the engine within 2 s. Check with `Get-PnpDevice -Class AudioEndpoint`: an output must be `OK`, not `Unknown`. |
| No sound, or the device list is empty                                                                          | Choose the device in **Configuración → Audio**. Check it is the default and not held in exclusive mode by another app (**Sound → Device properties → Advanced → Exclusive mode**).                                                                                                  |
| Crackles                                                                                                       | Raise the buffer in **Configuración → Audio**. Bluetooth and some USB devices resample in Windows' audio engine; a wired interface at 48 kHz is a fairer test.                                                                                                                      |
| A MIDI controller does not appear                                                                              | WinMM lets only one program open a MIDI port. Close other DJ software, then reconnect the controller.                                                                                                                                                                               |
| Alt opens nothing but a key combination does nothing either                                                    | Report it with the exact keys: Alt combinations reaching WebView2 are not verified yet.                                                                                                                                                                                             |
| SmartScreen blocks the setup                                                                                   | It has no public signature yet: **More info → Run anyway**.                                                                                                                                                                                                                         |
| The setup says curado is open                                                                                  | Close curado yourself, from its window or its tray icon, and the setup goes on. It never ends it. A silent run fails with code 1 instead.                                                                                                                                           |
| Windows does not trust the package                                                                             | Check the publisher and download source. Trusting the self-signed certificate requires administrator approval.                                                                                                                                                                      |
| Builds are very slow                                                                                           | Windows Defender scans every object file. Excluding the checkout's `target\` folder from real-time scanning speeds it up markedly; it is your security decision.                                                                                                                    |
| The library looks empty after reinstalling                                                                     | Check `%APPDATA%\studio.curado.player\curado.sqlite` exists. The identifier is the same on every OS and version, so it is reused.                                                                                                                                                   |

Report a Windows problem with: Windows version (`winver`), `rustc -vV`, `bun --version`, the full error, the audio device and driver, and whether it happens in `bun run desktop` or only in the installed app.

## What is still unverified

Track the [native test rerun](#3-install-dependencies-and-run-the-checks) separately. Record each manual result with the package version in [Status](STATUS.md).

1. ~~Launch the installed app, run **sesión de prueba**, play both decks and move the crossfader.~~ Done 2026-12-23. Not measured: latency, dropouts over a long session, and a PC without Microsoft's C++ redistributable.
2. WASAPI with built-in, USB, Bluetooth and a 4-channel interface (cue bus), sample rates other than 48 kHz, unplugging and the default device changing.
3. Sleep and resume during playback.
4. Alt combinations in WebView2, Spanish and US layouts, and many keys at once.
5. Playing from a MIDI controller through WinMM: the DDJ-SB preset's faders, jogs, pads, browse and load, and unplugging it during a set. Its messages were captured and match the preset; nothing has been played from it.
6. The same rekordbox USB coming back under another letter. Under `D:` it opened with its playlists, and two of its tracks loaded and played (2026-12-23).
7. The integrated web explorer in WebView2: fractos radio, SoundCloud and login.
8. Display scaling at 125 %, 150 % and 200 %, and the always-on-top mini player.
9. C++ allocations in the callback on Windows: the audit sees every Rust allocation here and passes, but its hook on the system allocator, which also sees Signalsmith's C++, is macOS only. x86 denormals inside Signalsmith are unreviewed.
10. Stems from the interface on a real track: time and memory on a CPU, and a CUDA build of torch.
11. Start with `--demo`, which writes nothing. Then work through the [remaining Windows installer checks](INSTALLER.md#what-is-verified), starting with the upgrade over an installed package.
