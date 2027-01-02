# Integration with nu9ve/core

curado is a Tauri application with a TypeScript interface and a Rust audio engine.
macOS provides the native window and uses CoreAudio for output and CoreMIDI for
controller input. Metal draws inside the main window. The suite's
Swift and C# implementations target their own UI stacks. The shared contracts and
vectors can drive a TypeScript implementation with the same appearance across
curado's platforms.

## Current adoption

| Area                         | In curado                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       | Next validation                                                                                                                                                                                                                              |
| ---------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Pin and gate                 | [SOURCE](../vendor/nu9ve-core/SOURCE) records the exact revision (currently `1b9bc8d`). [Selected paths](../vendor/nu9ve-core.paths) cover the contracts, data, Rust dependencies, agent, icons and installer sources.                                                                                                                                                                                                                                                                                                                                                          | `bun run core:check` checks integrity. Compare upstream separately before a pin change.                                                                                                                                                      |
| Files and jobs               | `nu9ve-fs` makes rekordbox XML export durable. `nu9ve-json` is vendored as its dependency. `nu9ve-stems` probes, runs and reads the core's stems worker (`nu9ve-stems-worker-v1`, ADR-049), under `nu9ve-jobs` on macOS and Linux.                                                                                                                                                                                                                                                                                                                                              | Confirm XML interchange in rekordbox. [Real separation and cancellation](QUALITY.md#stems-and-rekordbox) passed with Demucs MLX on Mac. Check a full song. Windows still uses a local runner. The pinned crate already supports Job Objects. |
| Installed app                | `installed/curado.json` with `color: "orange"` from Applications on Mac or the installed MSIX on Windows. `curado serve` only answers `engine_info` (ADR-053, ADR-070).                                                                                                                                                                                                                                                                                                                                                                                                         | Verify package publisher, execution alias and background activation on Windows.                                                                                                                                                              |
| Suite agent                  | `Contents/Helpers/nu9ve` 0.26.1 on Mac and `nu9ve.exe` in the Windows packaging script, built from the pin. `agent install --by curado --auto` checks eligibility and updates. First install requires activation. Settings → MIDI remains available.                                                                                                                                                                                                                                                                                                                            | Test the offer on a clean account, accessible focus, login item or scheduled task and agent updates.                                                                                                                                         |
| Suite page actions           | Surface §12.3 (ADR-056): `playlist.play` and `playlist.shuffle`, with a playlist's name, start the player queue with `via: "suite"`, without a dialog. curado connects for them even with its grid off (its map written off) when `suite.json` sends it a `suite.app.action` (`nu9ve_surface::suite_link`), and says `"hidden": true` in its `hello` when the agent opened it with `open -g -j` or `--background` on Windows.                                                                                                                                                   | Press one from the suite page with curado closed and open; check that a normal start still shows the window.                                                                                                                                 |
| MIDI                         | `nu9ve-midi` v0.3.1 (pinned; device classes, roles, `resolve` and `Discovery` map any controller without a preset, through the agent or directly (map §7, ADR-054); curado uses its reader, detection, the DDJ-SB v1 profile, tempo pickup (`Pickups`, ADR-047), and for the Launchpad Pro its profile v2 and `LightBoard` (ADR-050); not its CoreMIDI port or effects). `nu9ve-surface` 0.1.0 makes curado a client of the agent for the Launchpad, with direct mode as the fallback (ADR-051). curado supplies the 95 default DDJ-SB mappings and the Launchpad's grid pages. | Verify listening, jog calibration, reconnection and the unidentified CH 7 note 0x65 on hardware.                                                                                                                                             |
| Theme                        | Five local styles; `suite-theme.ts` gives every shared role exactly in the 110 skin and 44 era vectors. Every role has its CSS token (`SUITE_ROLE_TOKENS`), and states derive from the shared semantic colors. SQLite holds curado's Theme v2.                                                                                                                                                                                                                                                                                                                                  | Review the new danger, success, warning and info colors in each style. See [Appearance](THEMES.md#suite-theme-integration).                                                                                                                  |
| Long actions                 | Import, re-analysis and separation write `nu9ve-action/1` records, with the rules of `nu9ve-progress` (ADR-044), read with `action_progress` (a Tauri command); a compact panel and a large view show them. `action.ts` passes the contract's examples.                                                                                                                                                                                                                                                                                                                         | See them in the app. A title-bar chip, Dock progress, one attention request and system notifications on macOS (ADR-043, through `nu9ve-notify` since ADR-048) exist; sound and per-skin animation do not.                                    |
| Icon                         | The `.app` carries the BeatBender icon, generated at packaging from the pinned `brand/` generator into `target/brand-icons` (ADR-040). Committed `src-tauri/icons` remain a fallback for development and tests. Windows packaging generates the icons too. Mac search aliases follow [macOS §9](../vendor/nu9ve-core/contracts/macos-app-v1.md#nombres-de-búsqueda).                                                                                                                                                                                                            | Appearance → Icon (`icon` in the theme), the original in the Dock while running, the menu-bar template (S8) and the installed Windows taskbar icon.                                                                                          |
| Native shell and interaction | Integrated native macOS controls, system title bars on Windows/Linux, local keyboard catalog, remapping and contextual help. Commands as data (`nu9ve-commands/1`, ADR-045): stable ids with the deck as an argument, checked against the pinned examples and validator.                                                                                                                                                                                                                                                                                                        | Check [Mac media keys and Now Playing](QUALITY.md#playlist-order-and-mac-media-controls) on hardware, plus menus, lifecycle and accessibility.                                                                                               |
| Language                     | The player starts in the system language until the user chooses one. The installer has its own ES/EN switch.                                                                                                                                                                                                                                                                                                                                                                                                                                                                    | Cover dynamic UI, accessibility labels, menus and errors in both languages. See [Appearance](THEMES.md#localization).                                                                                                                        |
| Audio                        | `nu9ve-loudness` measures LUFS offline and `nu9ve-music` analyzes grid and key (`ANALYSIS_VERSION` 3). curado refines [4/4 grids](QUALITY.md#dj-grid-comparison) offline and owns the real-time limiter and [key lock](AUDIO-TIMING.md).                                                                                                                                                                                                                                                                                                                                        | Listen to auto gain with the new meter (up to about 0.3 dB more reduction). Limiter DSP is separate work.                                                                                                                                    |
| Volumes and interchange      | Read-only [nüün project audio](ARCHITECTURE.md#audio-from-nüün), full hash matching, local relink, read-only rekordbox USB access and [XML import](CONTROLS.md#importing-from-rekordbox) and export.                                                                                                                                                                                                                                                                                                                                                                            | Exercise physical drive removal and remount. Dependency reporting remains separate.                                                                                                                                                          |

## Suggested delivery order

The [roadmap](ROADMAP.md#delivery-order) sets the sequence. curado builds from the public pin. Keep app-specific playback, DSP, mapping policy and UI here. Shared fixes belong in [nu9ve/core](https://github.com/nu9ve/core). Use `vendor/nu9ve-core/scripts/sync-core.sh` to take a reviewed commit as a separate change. Never edit the copy.

1. **Validate the Windows package** with [the StageContext fix](https://github.com/nu9ve/core/commit/1b9bc8db0386fb1c745afe78511bc86ad7750267). The pin includes the change to waits on the window thread. Alternate focus while both styles play audio. The setup leaves `Keep` and `Opens` unset because style choice belongs to the installer. The portable update library in the pin does not enable update checks in curado. `--check` compares against the local core HEAD. `--strict` fails on selected differences. Neither fetches upstream.
2. **During audio and controller validation**, keep [the pinned loudness vectors](../vendor/nu9ve-core/data/audio/loudness-vectors-v1.json) in the workspace checks. The dedicated sync at `1b9bc8d` added `data/audio`. All 23 recordings pass through curado’s stereo adapter. The shared EBU tests also passed in an isolated copy. Listen to auto gain and test the local limiter separately. Check DDJ-SB playback, jogs and cue with the [hardware procedure](MIDI.md#macos-hardware-check).
3. **On Mac**, verify normal and hidden startup, saved playlist order and shuffle from the suite page, Launchpad pages, a class-mapped device without a preset, first-use agent controls on an account without it, and notifications while in the background.
4. **On Windows**, run the [installed package checks](WINDOWS.md#suite-integration) before release. Exercise the CPU stem worker and cancellation before replacing the local runner with `nu9ve-jobs`. Check that stopping a job leaves no children or partial output.
5. **With nüün**, repeat [catalog checks](QUALITY.md#suite-integration) from packaged apps on two physical volumes. Design dependency reporting separately so shared copies in use are retained.
6. **Later evaluations.** The [command catalog](../src/lib/commands.ts) generated 93 entries at `42eb798`. The app has no MCP server and `curado serve` answers only `engine_info`. Start with read and show operations for library and player state. Check the Mac search aliases after installation. Evaluate update notices, shared interface sounds and the Windows notification adapter separately. Interface sounds must never mute the program audio.

At each pin review, check which selected paths changed, run the relevant integration tests and record remaining hardware and platform checks. Do not infer adoption from the presence of a vendored crate.

## Shared MIDI handoff

The extraction used the curado working tree based on `bb6f780`, including the
CoreMIDI baseline work from 2026-11-22. The [capture fixture](../vendor/nu9ve-core/rust/nu9ve-midi/tests/fixtures/ddj-sb-2026-11-22.txt)
has SHA-256 `d13ed8b92ab7ec56f68fa5fa99e3f370951e6b616dade2508ce296d41f627651`.
The source is the timestamped fixture that ships with the tests. The full
terminal capture and the earlier untracked Windows capture are unnecessary.

Session 5 exercised the pin again. [Controller tests](QUALITY.md#controllers-and-sound) cover the preset and agent-compatible grid actions without requiring a live port. The [marked-turn probe](MIDI.md#measure-a-ddj-sb-jog) uses the shared profile and relative decoder. No calibration, shared protocol or vendored file changed in this step.

### Core extraction

Core delivered the portable reader and versioned DDJ-SB profile in
`1114e0244f496bb62367e3097935061776e69c97`. The crate documents the
[profile and calibration precedence](../vendor/nu9ve-core/rust/nu9ve-midi/README.md)
and provides a [control ID crosswalk](../vendor/nu9ve-core/rust/nu9ve-midi/ddj-sb-control-ids.md).
The profile records the captured Browse press (CH 7 note `0x41`) and the
unidentified WinMM gesture (CH 7 note `0x65`).

### curado adoption

The pin includes `rust/nu9ve-midi` and `data/midi/pioneer-ddj-sb-v1.json`.
See the [verification archive](STATUS-2026.md#shared-midi-adoption--2026-11-22) for local verification
and the remaining hardware checks.

- Keep the reader as a pinned path dependency.
  Keep the `bun run midi:probe` entry point working. Keep native port ownership,
  reconnect, bounded queues, Tauri events, engine validation and actions in
  the curado adapter.
- Map the current default preset to shared control IDs and compare parity
  against the existing 125 control entries and 95 action bindings. In particular,
  preserve both LOAD targets, jog touch/release, encodings, filter initialization
  once per output generation, and Deck B's Mix-mode gating.
- Preserve saved custom bindings, legacy rows and remembered ports in
  `settings.midi` and `settings.midi-device`. A fresh device may get the default
  mapping. A previously customized device keeps its mappings until the person
  explicitly restores the preset. Verify presets, replay, app action tests and
  the frontend learning contract before building and installing locally.
- Track physical verification separately with the [DDJ-SB checklist](MIDI.md#macos-hardware-check).
  The open listening and reconnection checks do not block the offline extraction.

### Mapping profiles across apps

Validate the common reader with a second app when extending profiles. Use one
hardware profile with multiple mappings identified by app and context. Each
app declares its own action IDs and supported value types. A shared format can
carry those IDs, transforms and user overrides, while the app validates them.
Start with local import/export and explicit profile selection. Device ownership
across running apps and LED feedback need a later decision informed by native
port behavior. No Swift/C# bridge is required until a client needs one.

### Absolute control pickup

The shared `nu9ve-midi` pickup logic was adopted on 2026-12-08 (ADR-047). It accepts normalized positions and a target, waits for proximity or a crossing, and
returns the exact target on capture. It keeps waiting if the parameter is
outside the current range. The app decides when to reset pickup, which
normalized range represents the parameter, and how to report the waiting
state. curado additionally rejects stale MIDI tempo commands at the engine
boundary using a revision. Test a second parameter before broadening pickup beyond tempo.
