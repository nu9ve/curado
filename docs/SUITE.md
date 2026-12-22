# Integration with nu9ve/core

curado is a Tauri application with a TypeScript interface and a Rust audio engine.
macOS provides the native window and uses CoreAudio for output and CoreMIDI for
controller input. The Metal visuals run in a separate AppKit helper. The suite's
Swift and C# implementations target their own UI stacks. The shared contracts and
vectors can drive a TypeScript implementation with the same appearance across
curado's platforms.

## Current adoption

| Area                         | In curado                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              | Next validation                                                                                                                                                                                           |
| ---------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Pin and gate                 | The [pin](../vendor/nu9ve-core/SOURCE) lists the exact revision. The [path list](../vendor/nu9ve-core.paths) selects the app, theme, interaction, action and notification contracts, the theme and era vectors, the action, commands, notification and stems worker examples, the commands, stems worker, surface, controller-map and profile contracts, the commands validator, the stems worker, twelve Rust crates, the engine and registry contracts, the DDJ-SB and Launchpad Pro profiles plus the nanoKONTROL2, APC mini and MPK mini profiles (all embedded by `nu9ve-midi` 0.3.1) and the icon contract with its generator. Pinned at `3f04861` (2026-12-14). | `bun run core:check` verifies the copy. Run the sync script with `--strict` to compare the selected content with the local core checkout.                                                                 |
| Files and jobs               | `nu9ve-fs` makes rekordbox XML export durable. `nu9ve-json` is vendored as its dependency. `nu9ve-stems` probes, runs and reads the core's stems worker (`nu9ve-stems-worker-v1`, ADR-049), under `nu9ve-jobs` on macOS and Linux.                                                                                                                                                                                                                                                                                                                                                                                                                                     | Confirm XML interchange in rekordbox. Run a real separation and cancel it (`real_cancel`). Windows keeps its own runner until the suite has one.                                                          |
| Installed app                | `installed/curado.json` with `color: "orange"` (the suite page's `left-1`) (registry §10, `nu9ve-ipc`), written at each start from `/Applications` or `~/Applications`, so the agent's suite page can open curado. Its engine is `curado serve`, which only answers `engine_info` (`nu9ve-engine`, ADR-053).                                                                                                                                                                                                                                                                                                                                                           | Not on Windows yet (registry §10.6). Suite actions (ADR-056) and device classes (ADR-054) are in.                                                                                                         |
| Suite agent                  | `Contents/Helpers/nu9ve` 0.15.1, built from the pin and signed by the same team (ADR-057). curado runs `agent install --by curado --auto` at launch, offers it once with the suite's shared words, and again in Settings → MIDI                                                                                                                                                                                                                                                                                                                                                                                                                                        | The sheet in the installed app on a Mac without an agent: focus, VoiceOver, «Activar» and the login item notice                                                                                           |
| Suite page actions           | Surface §12.3 (ADR-056): `playlist.play` and `playlist.shuffle`, with a playlist's name, start the player queue with `via: "suite"`, without a dialog. curado connects for them even with its grid off (its map written off) when `suite.json` sends it a `suite.app.action` (`nu9ve_surface::suite_link`), and says `"hidden": true` in its `hello` when the agent opened it with `open -g -j`.                                                                                                                                                                                                                                                                       | Press one from the suite page with curado closed and open; check that a normal start still shows the window.                                                                                              |
| MIDI                         | `nu9ve-midi` v0.3.1 (pinned; device classes, roles, `resolve` and `Discovery` map any controller without a preset, through the agent or directly (map §7, ADR-054); curado uses its reader, detection, the DDJ-SB v1 profile, tempo pickup (`Pickups`, ADR-047), and for the Launchpad Pro its profile v2 and `LightBoard` (ADR-050); not its CoreMIDI port or effects). `nu9ve-surface` 0.1.0 makes curado a client of the agent for the Launchpad, with direct mode as the fallback (ADR-051). curado supplies the 95 default DDJ-SB mappings and the Launchpad's grid pages.                                                                                        | Verify listening, jog calibration, reconnection and the unidentified CH 7 note 0x65 on hardware.                                                                                                          |
| Theme                        | Five local styles; `suite-theme.ts` gives every shared role exactly in the 110 skin and 44 era vectors. Every role has its CSS token (`SUITE_ROLE_TOKENS`), and states derive from the shared semantic colors. SQLite holds curado's Theme v2.                                                                                                                                                                                                                                                                                                                                                                                                                         | Review the new danger, success, warning and info colors in each style. See [Appearance](THEMES.md#suite-theme-integration).                                                                               |
| Long actions                 | Import, re-analysis and separation write `nu9ve-action/1` records, with the rules of `nu9ve-progress` (ADR-044), read with `action_progress` (a Tauri command); a compact panel and a large view show them. `action.ts` passes the contract's examples.                                                                                                                                                                                                                                                                                                                                                                                                                | See them in the app. A title-bar chip, Dock progress, one attention request and system notifications on macOS (ADR-043, through `nu9ve-notify` since ADR-048) exist; sound and per-skin animation do not. |
| Icon                         | The `.app` carries the BeatBender icon, generated at packaging from the pinned `brand/` generator into `target/brand-icons` (ADR-040). Committed `src-tauri/icons` remain the fallback for dev, tests and Windows.                                                                                                                                                                                                                                                                                                                                                                                                                                                     | Appearance → Icon (`icon` in the theme), the original in the Dock while running, the menu-bar template (S8) and the `.ico` from a Windows build.                                                          |
| Native shell and interaction | Integrated native macOS controls, system title bars on Windows/Linux, local keyboard catalog, remapping and contextual help. Commands as data (`nu9ve-commands/1`, ADR-045): stable ids with the deck as an argument, checked against the pinned examples and validator.                                                                                                                                                                                                                                                                                                                                                                                               | Review native menus, window lifecycle and accessibility against the pinned contracts.                                                                                                                     |
| Language                     | Spanish fallback and an in-progress English interface, stored in WebView local storage.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                | Cover dynamic UI, accessibility labels, menus and errors in both languages. See [Appearance](THEMES.md#localization).                                                                                     |
| Audio                        | `nu9ve-loudness` measures LUFS offline and `nu9ve-music` analyzes grid and key (`ANALYSIS_VERSION` 3). The real-time limiter is curado's.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              | Listen to auto gain with the new meter (up to about 0.3 dB more reduction). Limiter DSP is separate work.                                                                                                 |
| Volumes and interchange      | Local file identity and relinking, read-only rekordbox access and XML export.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          | The new device and volume contracts are proposals. Evaluate compatibility and read-only discovery before introducing any suite marker or catalog integration.                                             |

## Suggested delivery order

1. Establish the Mac hardware baseline with [DDJ-SB and LPLBZ](MIDI.md#macos-hardware-check).
   Use the same transport, pads, routing and reconnect checklist on Windows.
2. ~~Shared loudness meter~~ (2026-11-27, ADR-038): the old meter read
   0.07–0.26 LU lower on curado's own comparison. Listen to auto gain.
3. ~~Shared theme roles in TypeScript~~ and ~~their CSS tokens~~ (2026-11-27,
   ADR-039). ~~Long actions as `nu9ve-action/1`~~ (ADR-039).
   Add macOS appearance and bilingual coverage with the
   existing Tauri window, then validate the common skins on each OS. Keep the
   interface catalogs and native message keys independent of the theme calculation.
4. ~~Bender icon in the bundle~~ (2026-11-30, ADR-040). Then Appearance →
   Icon, the menu-bar template (S8) and ~~system notifications at the end of a
   long action~~ (2026-12-04, ADR-043; macOS only).
5. Revisit relinking with stable volume identity once the suite supplies a
   shared reader and migration policy. A read-only engine/catalog interface,
   shared stems supervision and multi-machine features can follow independently.

## Shared MIDI handoff

The extraction used the curado working tree based on `bb6f780`, including the
CoreMIDI baseline work from 2026-11-22. The [capture fixture](../vendor/nu9ve-core/rust/nu9ve-midi/tests/fixtures/ddj-sb-2026-11-22.txt)
has SHA-256 `d13ed8b92ab7ec56f68fa5fa99e3f370951e6b616dade2508ce296d41f627651`.
The source is the timestamped fixture that ships with the tests. The full
terminal capture and the earlier untracked Windows capture are unnecessary.

### Core extraction

Core delivered the portable reader and versioned DDJ-SB profile in
`1114e0244f496bb62367e3097935061776e69c97`. The crate documents the
[profile and calibration precedence](../vendor/nu9ve-core/rust/nu9ve-midi/README.md)
and provides a [control ID crosswalk](../vendor/nu9ve-core/rust/nu9ve-midi/ddj-sb-control-ids.md).
The profile records the captured Browse press (CH 7 note `0x41`) and the
unidentified WinMM gesture (CH 7 note `0x65`).

### curado adoption

The pin includes `rust/nu9ve-midi` and `data/midi/pioneer-ddj-sb-v1.json`.
See [Status](STATUS.md#shared-midi-adoption--2026-11-22) for local verification
and the remaining hardware checks.

- Pin that exact commit via `sync-core.sh` and consume its path dependency.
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

After curado adopts the common reader, validate it with a second app. Use one
hardware profile with multiple mappings identified by app and context. Each
app declares its own action IDs and supported value types. A shared format can
carry those IDs, transforms and user overrides, while the app validates them.
Start with local import/export and explicit profile selection. Device ownership
across running apps and LED feedback need a later decision informed by native
port behavior. No Swift/C# bridge is required until a client needs one.

### Absolute control pickup

Moved to `nu9ve-midi` (`83c50a2`) and adopted on 2026-12-08 (ADR-047); what
follows is what was handed over. `crates/midi/src/pickup.rs` was a candidate for `nu9ve-midi`. It accepts
normalized positions and a target, waits for proximity or a crossing, and
returns the exact target on capture. It keeps waiting if the parameter is
outside the current range. The app decides when to reset pickup, which
normalized range represents the parameter, and how to report the waiting
state. curado additionally rejects stale MIDI tempo commands at the engine
boundary using a revision. Test the primitive with a second parameter or
app before moving it to the shared crate.
