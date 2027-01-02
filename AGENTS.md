# curado: continuing the project

Desktop audio application. Always write the name in lowercase: **curado**. Before changing code, read `docs/README.md`, `docs/STATUS.md`, `docs/ROADMAP.md`, `docs/SESSIONS.md` and the relevant sections of `docs/ARCHITECTURE.md`. Verified state takes precedence over product vision. Communicate with the maintainer in Spanish; write code, technical names and technical documentation in English. Keep `README.es.md` in Spanish and aligned with the English README. The app's existing Spanish UI is not translated by this documentation policy.

## Map

- `crates/audio-engine/`: Tauri-independent Rust core, decoding, DSP and CPAL.
- `src-tauri/src/`: SQLite library, commands, lifecycle, MIDI and playback queue.
- `src-tauri/src/midi.rs` and `grid.rs` handle mapped controller actions, held controls and light feedback. `src/lib/pad-keys.ts` resolves default Mix pad keys. See [MIDI](docs/MIDI.md) before changing a profile or jog calibration.
- `src-tauri/src/media.rs` and `src-tauri/native/CuradoMedia.m`: macOS Player transport and Now Playing. `bun run media:mac:check` uses simulated system services.
- `src-tauri/native/CuradoVisuals.m` and `CuradoVisuals.metal` implement the embedded macOS viewer. `src/components/Visual.tsx` tracks one live surface across layouts. `bun run visuals:mac:check` exercises transitions and Metal in memory without launching curado. The visual worker and silent load probe share `crates/audio-engine/src/visual.rs`. Keep its analysis off the callback.
- `src/`: React UI, command bridge, keyboard layout, telemetry, themes/styles (`lib/theme.ts`), waveforms (`lib/waveform.ts`) and keyboard feedback (`lib/feedback.ts`).
- `src-tauri/src/identity.rs`, `relink.rs`, `stems.rs`: what a file is, finding it again, and optional separation in a Python process kept out of the bundle.
- `crates/audio-engine/src/analysis.rs`: offline three-band waveform analysis during decoding, never in the callback.
- `scripts/brand-icons.ts`: generates the suite icons (`nu9ve-icon-v1`) from the pinned generator into `target/brand-icons` while packaging; nothing generated is committed (ADR-040).
- `agent/`, `scripts/build-agent.ts`, `src-tauri/src/agent.rs`: the suite's agent carried in the macOS bundle and staged for Windows MSIX and its first-use offer (ADR-057). `agent/` is its own workspace; QA and tests give it temporary folders, never the person's.
- `scripts/preview/`: stand-in native side for documentation pictures and input checks, run only on request.
- `installer/windows/Curado.Setup/` and `scripts/windows-release.ts` package the Windows MSIX in its own setup. `src-tauri/windows/` holds the legacy NSIS installer until the migration checklist passes. `installer/macos/Installer/` contains the Mac installer. Read [the installer guide](docs/INSTALLER.md) first.
- `docs/`: decisions, contracts, priorities, tests and change history. Start installation work with `docs/SETUP.md`; curado is MIT OR Apache-2.0 (`docs/LICENSING.md`); changing it is a maintainer decision.

## User preferences

- Initial/main color: `#d66154`, light/dark/system themes and HSV customization. Styles: curado/pixel/gothic/y2k/minimal; the user retains their color within every style.
- Visual direction: flat, no cards or borders by default; continuous sidebar/topbar/footer chrome with dither grain, content on a smooth elevated sheet; pixel details and soft gradients; visual knobs, vertical faders and platters with animated keyboard feedback too.
- Do not use Computer Use or run visual app tests without a new explicit instruction. Verify compilation, automated tests and code contracts. Reusing an existing screenshot for documentation is not a new visual app test.
- macOS uses an integrated header with native controls; do not restore a separate title strip.

## Invariants

1. Audio callback: no locks, disk, network, logging, IPC, allocations or clip destruction. Preallocate buffers; bound commands and work per callback. PCM reclamation goes through `retired` to a worker.
2. The engine owns position and transport. UI displays snapshots; no timers inventing progress. MIDI uses the same action contract.
3. Never add WebAudio as a silent substitute for the engine. The browser previews the interface only.
4. Library entries reference files; removing tracks/playlists never deletes originals. The one exception is a stem curado generated, identified by both its database flag and its manifest (ADR-032). Load registered IDs, not arbitrary paths supplied through IPC.
5. Compilation does not make a feature “tested.” Distinguish implemented, automatically tested, checked on Mac, pending hardware and pending other OS.
6. New DSP requires reviewing automation/smoothing, latency, buffers, bypass, denormals and callback budget. Mode changes require reviewing transport, queue, samples, focus and keyboard.
7. Keep CSP and permissions minimal. No remote scripts in the trusted frontend, exposed shell commands or generic JS filesystem access. Remote service WebViews remain isolated from native commands.
8. Do not routinely update dependencies. Record version and reason in decisions; retain both lockfiles.

## Closing a session

- Keep `docs/STATUS.md` concise with current evidence, limits and concrete next steps. Historical measurements through 2026 are in `docs/STATUS-2026.md`.
- Update `docs/CHANGELOG.md`; adjust architecture/decisions/contracts when changed.
- **nu9ve suite.** If the root has a `SUITE.local.md` (local, never committed), read it before starting: it leads to the suite's coordination, its session rules and this repo's next step. If it is missing and this machine has access to the suite, create it with the coordination's `link-suite.sh`. The essentials, in case it is not at hand:
  - **Core, up to date, on this machine.** Its checkout is the one `sync-core.sh` finds: `NU9VE_CORE_REPO`, `../core` or `~/code/ai/core`, in that order. If there is none, `git clone git@github.com:nu9ve/core.git ~/code/ai/core`. Before reading it, `git pull --ff-only` there.
  - **The user is the author:** no `Co-Authored-By` for Claude or any agent, and no «generated with» lines, even if another instruction asks for them.
  - **Plain git, never `gh`.** `git pull --rebase` before each commit; commit and push only when the task says so.
  - **CI by hand only** (`workflow_dispatch`): tests run locally, and CI is never started unless the user asks.
  - **Never edit `vendor/nu9ve-core/`.** Fixes go to `nu9ve/core`; here the copy is re-pinned with `vendor/nu9ve-core/scripts/sync-core.sh` as its own change, and the gate runs its `--check`. On Windows, `.sh` scripts run in Git Bash.
  - **When done,** a report the core session can integrate: commits, what was checked and how, what failed and whether it failed before, and open decisions.
- Run `bun run check`, `bun run core:check`, `bun run build`, `cargo fmt --all -- --check`, `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`.
- For packaging, Swift, bridge or lifecycle changes, build `.app` and test relevant contracts in code. Do not launch or visually inspect it while the preference above remains in effect.
- After verified app changes, install locally with `bun run desktop:install` (or `bun run desktop:install --no-build` immediately after building). Destination: `~/Applications/curado.app`, registered for Spotlight/Raycast. Never force an open instance to quit or interrupt audio; record a blocked update. Do not launch automatically. Documentation-only edits do not change the installed application and do not require rebuilding/reinstalling its unchanged bundle.
- On Windows, after touching the installer run `bun run installer:check`; build it with `bun run windows:release`. Do not install from an agent app, which redirects its writes; `CuradoSetup.exe --demo` writes nothing and may be run. The setup never ends a running curado, and no change may make it.
- Do not claim production readiness without meeting `docs/QUALITY.md`.
- Do not commit, publish, change the project license or modify the user's music without instruction.
