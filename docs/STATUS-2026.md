# curado verification archive · 2026

This archive retains the session notes through December 31 with one private coordination link removed. References to the current release, next steps and pending checks describe the date of each entry. For today's priorities, see [Status](STATUS.md) and the [Roadmap](ROADMAP.md).

## Windows installer · local source

The turntable uses the Mac layout, bilingual controls and the same pixel dissolve on Open. The record tracks the install and the engraved text tracks the hand. This does not change the public 0.2.0.8. Next, verify both styles, language switching during progress and during a wait, the scratch angle and focus on a real launch. Check keyboard navigation, Narrator, high contrast and animations off before packaging.

## Mac installer · core `88638ed` · 2026-12-31

The main button follows the installed version in both languages. A local build with the same version number offers **Install again**, even when its commit differs. The console keeps the ES/EN switch, centered text and separate action area. Changing languages or styles here does not change the player's preferences.

The record accelerates with progress. Opening curado starts the player while the turntable dissolves to the playback position of the existing sound effect. Muting the installer or enabling Reduce Motion skips the dissolve. The demo stops at the transition. When opening the installed player, the installer now passes `--no-install`. The player and the Swift installer both honor it even when macOS forwards the `CURADO_INSTALLER` destination. An explicit demo still works on the first launch.

Apple Silicon checks passed for the pinned sources, the frontend build, Rust formatting and Clippy, 341 Rust tests (13 ignored) and 32 shared installer tests, including the inherited destination case. The theme contrast test exceeded five seconds on the first run. All 214 Bun tests passed on a full rerun with the same timeout. The agent build warned that `rust-objcopy` could not strip debug information. The signed desktop build installed locally. The installed player and installer matched the built executables. No release was published.

**Manual checks still open.** The previous transition was approved. This update was installed without launching the player. From a notarized disk, verify that the player takes focus as the last pixels fade in both styles and languages. Check scratch response, keyboard navigation, VoiceOver, contrast, cancellation and Reduce Motion. The Windows installer needs a native build and a separate run on Windows.

## On the Mac, curado installs itself from its disk; core `3430d27` · 2026-12-30

ADR-061. The disk image holds only curado, and a double click opens the turntable of the
Windows setup, with its two styles and its music, in Spanish or English. `curado` hands
over to `Contents/MacOS/curado-installer` when it runs from a read-only volume, before
Tauri starts. The pin moves from `ad7c467` to `3430d27` and adds `Nu9veStage`.

The record can be played as on Windows: a touch stops it, holding it brakes it and
dragging it scratches the music. The core tests it through a real window, at two sizes;
it has not been tried by hand on curado's disk.

curado now starts in the language of the system until the person chooses one; it used to
start in Spanish always.

**Not published.** The public 0.2.0 for the Mac is still the one that is dragged, and both
READMEs describe it. They change with the next version.

## Windows: the shaped setup carries curado's package, and it has installed it; core `ad7c467` · 2026-12-25

ADR-060. `bun run windows:release` leaves `target\windows\setup\CuradoSetup.exe`:
one file, the turntable, with curado's MSIX inside. It keeps the library where it
is, waits while curado is open, and replaces the NSIS 0.1.0: only one curado stays.
Its effects gained an entrance that sounds as curado opens. The build carries the
third-party notices, which the Windows installer lacked. The NSIS installer stays
in the repository until this one passes its list.

The pin moves from `95af576` to `ad7c467`, which adds the core's packaging scripts,
what a setup does after installing, and a window that does not wait for the package. The agent in the next macOS bundle goes from
0.18.0 to 0.26.1; it was not built here.

**Installed for real** by the maintainer, from Explorer, who reports that it went very
well. Windows lists package 0.2.0.1 as healthy, and curado opened with the library that
0.1.0 used. That setup only offered to remove the 0.1.0, and two curado were left in
Start. The 0.1.0 was then removed with its own uninstaller and `/S`, with every file of
the library identical, and the setup now does that by itself, after installing.

**0.2.0.8 is public** as [v0.2.0.8](https://github.com/nu9ve/curado/releases/tag/v0.2.0.8) (2026-12-29, setup SHA-256
`d1cf5004…`), the same app and scene. It carries the terms of the Visual C++ runtime
linked into `curado.exe` and the notices of what the setup is made with
(`licenses/THIRD-PARTY-SETUP.txt`), both missing before, and the setup's details say
the terms. Its files were inspected: no program asks for a component that Windows
lacks, and none names the folder of who built it. `bun test` passes (208), audio and
MIDI 171, and curado 145 with the failure already listed. Nobody has installed it yet.

**0.2.0.7 is public too,** as [v0.2.0.7](https://github.com/nu9ve/curado/releases/tag/v0.2.0.7) (2026-12-27, setup SHA-256
`23bb6165…`), for people who want to try it. 0.2.0.6, the same app without the record
that can be played, stays there too. 0.2.0.5 was withdrawn the same
day: the maintainer downloaded that one and its window closed by itself after
**Instalar**, although Windows did install curado. WinUI looks for its resources under
the name of the `.exe`, and the published file had another name than the one rehearsed.
The core's setup now carries them under a fixed name. The app is the same program.
It is signed as `CN=nu9ve.xyz`, a certificate nu9ve makes itself: for Windows it is
another app than the packages signed as `nu9ve dev (local)`, so those are uninstalled
first; the library stays. The demonstration runs to the end in both styles, under the
published name and with the «(1)» of a browser. The maintainer
downloaded and installed 0.2.0.7: SmartScreen let it go on, Windows refused the unknown
certificate, the setup trusted it and installed 33 seconds later, and curado opened. The
record and its sound are approved. No other PC has installed it yet.

**Its record can be played.** A click stops
or starts it, holding it brakes it and dragging it scratches the music, also while
installing. In silence it stays still, except while installing. Seen with a real
pointer: a quarter turn of the hand turns the record a quarter. The music was mixed
without a speaker: untouched it is the same sample by sample, stopped it is silence,
and a scratch neither jumps nor clips.

Neither the program nor the
setup carries the paths of the PC that built them any more: the build maps them and
refuses to finish if one is left. A setup whose package was altered refuses in words, and with `--quiet`
returns 1. The demonstration, its entrance and the refusal of a wrong argument were
seen with 0.2.0.2.

**Verified** on Windows 11 (22000), at 100 %, installing nothing. Package 0.2.0.1,
setup 226 MiB (SHA-256 `89ce2701…`), signed with the development certificate. The
demonstration runs to the end in both styles and its entrance sounds whole. With
`--quiet`, a wrong argument, another app's package and a damaged one are refused in
words. The setup finds the installed 0.1.0, and the offer to remove it was seen with
a stand-in for the uninstaller: working, failing and done. `bun test`
passes (206, with a longer time limit), as do `core:check`, `installer:check`,
`build`, `format:check` and `cargo fmt`. `cargo test`: audio 141, midi 30, curado 145. What still fails there is what [curado on Windows](WINDOWS.md) already listed:
clippy, with 22 items used only on macOS, and one test with macOS paths. Two
`notify` tests, which measure time, failed once while the audio tests ran beside
them and passed in every run alone. The agent compiles with this pin.

**Not verified.** The setup removing an earlier installation by itself, updating, cancelling, uninstalling and the rest of
the list in [The installers](INSTALLER.md#what-is-verified).

**Next.** The maintainer goes on with the list. When it passes, `src-tauri/windows/` and its scripts go. A public signature is still a release
gate.

## Windows: used on a real PC, and it opens without extra components · 2026-12-24

ADR-059. curado was installed from its own installer on a second PC (Windows 11
Pro 21H2, AMD FX-6100, 8 GB), opened, played and reinstalled over itself. That
use found two things, both fixed: `curado.exe` needed `MSVCP140.dll`, which
Windows does not include, and the installer cut two labels and the descenders of
its titles. [Setup on Windows](WINDOWS.md) is corrected with what that PC needed.

**Verified there.** The first install and the reinstall asked for no
administrator, and the library kept the same tracks and settings. With curado
open, the installer says so and the music goes on. A rekordbox USB opened with
its playlists and two of its tracks played. `windows:release` builds
`curado_0.2.0_x64-setup.exe` (4.70 MiB, unsigned), whose app imports neither
`MSVCP140.dll` nor `VCRUNTIME140.dll`; that installer has not been run. `bun test`
(200), `installer:check` and `core:check` pass.

**Not verified.** Uninstalling, a PC without Microsoft's C++ redistributable, an
update from an older version, the installer in Spanish on screen, other scales,
high contrast and Narrator.

**Next.** Uninstall it keeping the library, then try 0.2.0 on a PC without the
redistributable.

## 0.2.0 published for the Mac, with its own disk image; core `95af576` · 2026-12-24

ADR-058. `bun run desktop:release` leaves a disk image whose window is the
turntable of the Windows setup, drawn by `scripts/dmg-art.ts`. The bundle now
carries the notices of everything it links (`licenses/THIRD-PARTY.txt`), both
of curado's licenses and the commit it was built from. The pin brings the disk
image window and the release tool; nothing of the app's own code changed.

**Verified.** `bun run check` (200), `core:check`, `format:check`, clippy with
warnings denied and `cargo test --workspace` (339). `desktop:release` ran from
`8d1d5e2`: Apple accepted the app and the image, both are stapled, and
Gatekeeper accepts a copy marked as downloaded. `curado-0.2.0.dmg` weighs
12.0 MiB, for Apple Silicon, and is in this Mac's `releases/`. Its window was
opened in Finder in dark mode: the picture, both icons and their names are in
place, and Finder's tab and status bars hide only the bottom of the record.

**Published** on 2026-12-24, after the maintainer tried it, as
[v0.2.0](https://github.com/nu9ve/curado/releases/tag/v0.2.0), tagged at
`8d1d5e2`. Downloaded again without an account: the SHA-256 matches and
Gatekeeper accepts it.

**Not verified.** The disk image window in light mode, and a Mac with an older
system. curado in `~/Applications` on the build Mac was not updated.

**Next.** Windows still needs the notices in its installer and a public
signature before its file can join a release.

## A native Windows Setup as a demonstration; core `6bd9516` · 2026-12-23

The pin moved from `74d2f59` to `6bd9516`: `nu9ve-json` reads and writes decimals
as Python does, and the agent in the macOS bundle goes from 0.15.1 to 0.18.0.
[`installer/windows`](../installer/windows/README.md) has a WinUI window shaped
like a turntable, with music and two styles, on the core's `Nu9ve.Stage`. It
installs nothing: the NSIS installer is still curado's.

**Verified on Windows.** `bun test` (194, with a longer time limit for the
theme matrix), `core:check`, and `cargo test` per package (audio 141, midi 30,
curado 145). As before this pin, one test and clippy fail there
([curado on Windows](WINDOWS.md)). The window opens in both styles, runs its
demonstration to the end and cancels.

**Not verified.** The macOS bundle has not been built with this pin, nor its
agent run. The Setup's music has not been listened to, and other scales, high
contrast and Narrator were not tried.

**Next.** On a Mac, `bun run desktop:build` and open it. For Windows, decide
whether the new window should run the NSIS installer.

## The suite's agent, offered once; core `74d2f59` · 2026-12-22

ADR-057. The pin moved from `3f04861` to `74d2f59` in its own commit. The macOS
bundle now carries the suite's agent (`nu9ve` 0.15.1, built from `agent/` with
the core's compiler) in `Contents/Helpers/nu9ve`. At start curado runs
`agent install --by curado --auto` in the background; when the agent answers
`ask_install`, a sheet offers it once, while no deck is playing. «Ahora no» is
kept under `agent-offer`, and Settings → MIDI offers activating, updating or
starting it. The core's sheet is SwiftUI for macOS 15 and curado is a WebView
from macOS 12, so the logic is in `src-tauri/src/agent.rs` and the view in
React, with the core's words compared with the pinned Swift file by a test.
`Nu9veBuildDate` is stamped, and `bun run desktop:release` prepares a release.
The other pieces waiting for curado (`Nu9veSoundUI`, `SuiteAccountStore`, the
new `Nu9vePeriod` parts) do not apply: they are SwiftUI, and curado has neither
interface sounds nor an account page. No local copy was replaced by them.

**Verified.** `bun run check` (194), `core:check`, `format:check`,
`installer:check` (the art; the rest needs Windows), `cargo fmt`, clippy with
warnings denied and `cargo test` per package (audio 141, midi 30, curado 168,
12 of them new). `cargo check --locked` of the pin commit alone. `bun run
desktop:build`: the bundle passes `codesign --verify --deep --strict`, the agent
is `xyz.nu9ve.agent` with the app's team and the requirement by team, and targets
macOS 12 (not run there). The ignored test `bundled_agent_installs_into_temporary_folders`
offers and installs the bundle's real agent in four temporary folders, then
removes them. Installed with `bun run desktop:install --no-build`, not opened.

**Not verified.** The sheet and the settings rows were never seen: focus and
Tab, Return, Escape, VoiceOver, themes. Neither was `--auto` against the real
agent of this Mac, nor macOS's login item notice. `desktop:release` was not run:
it uploads the bundle to Apple.

**Next.** On a Mac or a user without the agent, open curado, see the sheet and
press «Activar». Before a public release, add the agent's third-party notices to
the bundle, with curado's own.

## Tracking tests no longer leave helpers running · 2026-12-15

The maintainer found `curado-again-*` and `curado-stop-*` processes left in the
temporary folder since 2026-12-07. The tracking lifecycle tests started a
`while true` script and stopped it only at their end; a failed assertion (the
timing failures under load noted on 2026-12-07) skipped that, and the worker
thread holds its own `Arc<Tracking>`, so `Drop` never killed it either. Now a
`Cleanup` guard stops the helper and removes the test's files when it drops,
panics included, and the waiting helpers loop only while `kill -0 $PPID`
holds, so even an aborted run leaves nothing within a second. Checked: the
tracking tests pass, nothing named `curado-*` is left after the run, and the
waiting script ends by itself once its parent exits.

## Three sessions integrated: ADR-054, 055 and 056 together · 2026-12-15

Classes (ADR-054) were applied on top of saved bindings in ids (ADR-055) and
suite page actions (ADR-056). Resolved together: class bindings carry
`unavailable: None` and go through the same filter as stored ones; the
agent's catalog lists the class layers, then the grid's actions, then the
suite page's two; the map carries the class layers only when curado is linked
for its grid, while a link only for the suite page still writes its map off
(`enabled: false`). Full gate green on the combined tree; installed once.

**Not verified.** The hidden start and the window on Ready/Reopen with the
app running; the migration of the real library's bindings on first start
(backup in `midi-before-commands`); classes with real devices and the agent.

## Saved and learned MIDI bindings in command ids · 2026-12-15

The migration ADR-046 left pending (ADR-055). The `midi` setting now stores
each binding as a command id with its argument, like the DDJ-SB preset; an old
`{slot, kind, value}` is converted as it is read, after the setting as it was
is copied to `midi-before-commands`. A binding no command fits is kept as
unavailable with its reason and old action, shown in settings, never sent.
Learning sends `{action, argument}` to `midi_learn`.

**Verified.** New Rust tests (`preset`: every kind × slot × value round trip
and every reason; `midi`: the fixture mapping by mapping, the copy before the
rewrite, an unreadable entry leaving the setting alone, learning by command)
and TypeScript tests (`midi-bindings.test.ts`, the same fixture, every learn
target). The fixture's 95 DDJ-SB bindings are this machine's library as it was
stored: all convert. The full gate (see the commit) and `bun run
desktop:install` (not opened).

**Not verified.** The migration on the real library at start (the app was not
opened); MIDI on the DDJ-SB after it.

**Next.** Open curado once, check `midi-before-commands` exists and that the
DDJ-SB still plays, loads and mixes; then the classes and `generic` work.

## The suite page plays playlists · 2026-12-15

Surface §12.3 adopted (ADR-056). The nu9ve agent's suite page can send
curado `playlist.play` or `playlist.shuffle` with a playlist's name: curado
starts the player queue (repeat all) without a dialog. curado connects to the
agent for that even with its grid off, writing its map off, when
`controllers/suite.json` has a `suite.app.action` for it; it reads the file
again when it changes (2 s scan). Opened hidden by the agent (`open -g -j`), it
keeps its window closed and says `"hidden": true` in its `hello`; the main
window now opens on `Ready`, and the Dock or `open -a` reopens it.

**Verified.** Rust tests in `suite.rs` (link decision, `suite.json`, routing by
`via`, catalog, name lookup, order and shuffle), `grid.rs` (map off and catalog
while linked only for the suite) and `library.rs` (playlist queries). The full
gate and `bun run desktop:install` (not opened).

**Not verified.** Anything with the app running: the hidden start through
`NSApp.isHidden`, the window opening on `Ready` and on reopen, the agent
delivering a suite action, and the queue playing. In Mix mode the action is
refused (queue error) by design.

**Next.** Add a mapping such as
`{"control":"pad-8-8","action":"suite.app.action","argument":{"app":"curado","action":"playlist.shuffle","argument":"<playlist>"}}`
to `suitePage` in `suite.json`, quit curado and press it: curado should start
hidden and play. Then check that a normal start still shows the window.

## Controllers by class (map §7) · 2026-12-15

ADR-054. The maintainer chose the agent on macOS with curado's own MIDI as the
fallback. `crates/midi/classes.json` holds curado's entries for `dj` (off),
`mixer`, `keys`, `grid` and `generic` and the catalog the default logic walks;
`curado_midi::class` reads them, turns a text or object argument into an
engine action and resolves the chosen port in direct mode. `curado.json` now
carries `classes`; the Launchpad's free controls and the controls the person
bound on the chosen port are `surface.none` there. The agent catalog puts the
class catalog first. `grid.rs` hands actions from other devices to `midi.rs`,
which reads values, steps and presses with its own paths. Without the agent,
`midi.rs` keeps class bindings (never saved) under the person's, with
`Discovery` for an unnamed port. Settings → MIDI names the class. The core's
`class-vectors-v1.json` and `controller-map-example-v1.json` were added to the
pin at the same commit (`3f04861`).

**Verified.** Unit tests in `crates/midi` (`class.rs`, 8; `tests/class_vectors.rs`,
2: the core's vectors and every class profile against curado's classes;
`grid.rs`: the Launchpad's page alone through `resolve`) and `src-tauri`
(direct mode with a learned control winning, discovery, saved keys with an
LSB, the agent catalog, the grid's device id). Full gate below.

**Not verified.** No nanoKONTROL2, APC mini or MPK mini was connected; the
three profiles are from manuals (`verified: false`). The agent routing class
actions to curado (needs agent 0.7.1+) and the Launchpad's pads with
continuous ids read as taps were not tried on the device. Not built or run on
Windows.

**Next.** Plug any of the three devices with the agent running and check the
mixer, pads and faders; then without the agent. For the core: §7.4 should
expand a continuous action's `arguments` like a trigger's, so a fader can get
a deck's volume by default.

## Orange, left-1 of the suite page; core `3f04861` · 2026-12-14

The suite gave each app its color and place (inner-core, «La página de la
suite con las nueve apps»): curado is `orange` on `left-1`. `COLOR` moves from
`red` (now Stalker's) to `orange`. Core re-pinned at `3f04861`: serde
`=1.0.230` (1.0.229 was yanked; `cargo update -p serde`), surface §12.2
`order` in the apps fill (agent 0.10.1), `nu9ve_sign.py release`.

## installed/curado.json with its color · 2026-12-14

First of the three pieces left by the new core pin (ADR-053). At each start
from `/Applications` or `~/Applications` (or one folder below), curado writes
`installed/curado.json` (registry §10) with `color: "red"`, its team read from
the bundle's signature and `Contents/MacOS/curado` as its engine. That engine
is `curado serve`, checked before Tauri: NDJSON lines, `engine_info` only,
`unknown_method` for the rest, no window. Pinned `nu9ve-engine` and the engine
and registry contracts.

**Verified.** The full gate (`bun run check`, `core:check`, `build`, fmt,
clippy, `cargo test --workspace`, `sync-core.sh --check --strict`); new unit
tests for the engine's replies, the bundle and installed location, and the
record with its color. Built and installed with `bun run desktop:install`
(not opened). On the installed binary: `curado serve` answers `engine_info`
and `unknown_method`, exits 0 at EOF and 2 with extra arguments; the ignored
test `installed_copy_passes_the_clients_checks` passes `installed::find`
(signature, team `CL6T53DD56`, engine inside the bundle) and launches it.

**Not verified.** That the app writes the record on its own start (it was not
opened) and that the agent's suite page opens curado and paints it red.

**Next.** Open curado once and check
`~/Library/Application Support/nu9ve/installed/curado.json`; then serve
`via: "suite"` actions and connect without a map when `suitePage` names
curado (surface §12.3); then device classes and `generic` (map §7).

## nu9ve/core at `dd35815` · 2026-12-14

The core restarted its history (`dd35815`, one commit; the old one lives in
`nu9ve/core-history`). Re-pinned from `da1c0f5`: `nu9ve-midi` 0.3.1 (device
classes, roles, `Discovery`, three new embedded profiles, added to the path
list because `nu9ve-midi` compiles them in), `nu9ve-surface` (`hidden`,
`suite_link`), `nu9ve-ipc` (`color` in `installed/<app>.json`), surface §7.1,
§8 and §12 (suite page), controller-map §7, theme and action updates. The
DDJ-SB and Launchpad profiles only gained `class` and `role` fields.

**Verified.** `sync-core.sh --check --strict`, `bun run check`,
`bun run core:check`, `bun run build`, `cargo fmt --all -- --check`,
`cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`
(all green); the changed core crates' own tests (`nu9ve-midi`,
`nu9ve-surface`, `nu9ve-ipc`) in the core checkout at `dd35815`. No app
rebuild: no curado code changed.

**Not adopted, in order.** (1) Publish `installed/curado.json` with its own
`color` (registry §10) so the suite page can open curado. (2) Serve
`via: "suite"` actions and connect without a grid map when `suitePage` names
curado (surface §12.3). (3) Device classes and `generic` (controller-map §7)
for controllers without a preset. `hidden` (§7.1) does not apply: curado keeps
playing from the tray, so its actions still serve without a window and it
keeps its page. `cloud_v1`/`Nu9veAccount` is Swift-only.

## Touch voices, Click's Trigger FX view on the RX3, Shift rolls, the view kept · 2026-12-08

Touch units are now voices (ADR-052 amended): four per channel, two on the
master, so several Trigger FX, grid touches or XY touches play together and
each release ends only its kind (`fxTouchEnd` kind + 1, 0 all). Snapshot
`touchKinds` (bit per kind) lights the grid, the Trigger FX pads and the
waveform chips. While the grid's Click is held the RX3 pads show Trigger FX,
then return to the chosen mode. Shift layers on the 16 roll pads roll a
quarter (min 1/16). The last view and list are saved (`curado.view.v1`); a
device view reopens once that device appears. Shift Up/Down and the
Biblioteca page use the list shown, a device's playlists and tracks included
(`parseKeyName` reads its keys).

**Verified.** `cargo test --workspace` (new: two touch kinds at once, ending
one, four voices full, 0 ends all, argument limits; grid release values),
clippy, fmt, `bun run check` (new: two held Trigger FX, XY ending its own
kind, saved view parsing, device playlists in steps and map), `bun run build`,
`bun run core:check`.

**Not verified.** How stacked touches sound, the RX3 switch with a real Click,
reopening a device view with the device plugged in late.

**Next.** Try two touches and Click on the Launchpad; if 120 MB of effect
lines matters, give touch voices shorter lines.

## The Launchpad's library page and Shift on Up/Down for playlists · 2026-12-08

A seventh page, **Biblioteca** (cyan, shown alone and with a mixer): rows 1–2
pick among the first 16 playlists (Shift: the next 16), rows 3–6 are a map of
32 tracks of the list colored by how each fits the master deck (green key and
tempo, yellow one, red neither, white not analysed; `src/lib/grid-library.ts`),
row 7 moves, goes to the top, keeps only fitting tracks and sorts by BPM or
key, row 8 loads, loads with sync and cues each deck and steps the playlist.
On every page, Shift on Up/Down steps the playlist and Click on them moves ten.
New catalog commands `library.playlist_move`, `library.playlist`,
`library.pick`, `library.top`, `library.compatible`, `library.sort`,
`library.load_sync`, carried out by the interface (`LIBRARY_KINDS`); new
command `midi_grid_library` (ACL-listed) gives the grid what to light. The
MIDI tab names a playlist pad's playlist and a map pad's track.

**Verified.** `cargo test --workspace` (new: the page's actions and Shift on
Up/Down, its lights from a library view), clippy, fmt, `bun run check` (new:
fit, map paging and filter, playlist marks and steps), `bun run build`,
`bun run core:check`.

**Not verified.** The page on the device and the map's colors against real
analyses; load with sync sends sync after the load ends, untested in the app.
Through the nu9ve agent, the page's lights follow its plain map, which carries
no per-pad colors from the list.

**Next.** Try it on the Launchpad; device (USB) lists have no map yet.

## Effects you can see, touch that ends with Click, the guide following the device · 2026-12-08

From the maintainer's first try: the touch effects started from the Launchpad
showed nowhere, an unsteady Click left one sounding, the four Click touches
(DELAY, ECHO, PING PONG, SPIRAL) were all echoes with tails, and Stutter and
Recycler sounded like Trans.

- **Seen.** The detailed waveform of each deck (every layout's zoom view,
  RX3 included) carries chips for what sounds on its channel besides the
  track: TOUCH (filled), FX1–FX3 and BEAT, whichever control started them.
  Trigger FX pads light from the engine's touch unit, so a press from MIDI
  lights them too.
- **Hold with the modifier.** A grid layer may say `"hold": "both"`: what it
  starts ends when either its modifier or the pad is let go. The bundled
  touch pads use it. `GridStatus` gains `shiftHeld`, `deleteHeld`,
  `clickHeld` and `heldPads`.
- **The guide follows the device.** The MIDI tab shows a layer while its
  modifier is held on the device, while the pointer rests on its key in the
  map, or pinned by clicking that key; held pads show bright.
- **Different effects.** Click touches are now ECHO, TRANS, STUTTER and
  RECYCLER. Stutter strikes four hits per division and takes a new slice each
  division (it struck once per division before, a gate in practice);
  Recycler cuts slices of half the division, about three in eight backward
  and one in four at half speed (one in four backward, whole divisions,
  before). Invariant 6: no new buffers or allocation, the same seams; the
  allocation audit runs every kind.

**Verified.** `cargo test --workspace` (291; the stutter and recycler tests
rewritten for the new hits and slices, one asserting half-speed slices; the
grid file's `hold`), clippy, fmt, `bun run check` (180; what sounds on a
channel), `bun run build`, `bun run core:check`.

**Not verified.** The sound of the new Stutter and Recycler, the chips and
the guide in the app, and Click on the device: no app or device test here.

**Next.** Listen to the four touches; if Click still drops while held, check
the Launchpad's Click note in the probe.

## Roll with or without slip, the split waveform, the grid's touch on the touch unit · 2026-12-08

**Roll slip.** A deck setting, `rollSlip` (command `deck.roll_slip`, a toggle
for keys and MIDI; **ROLL ▸ / ROLL ↺** beside SLIP and REV on each deck): on,
the default, a roll's release returns to where the track would have been, as
before; off, the release carries on from inside the rolled section. With SLIP
on, a roll always returns. It is engine state like slip: it is not stored and
starts on at every launch.

**Split waveform.** The snapshot's `real` is where the track really is while a
slip loop, a slip reverse or scratch, or a returning roll plays something else
(seconds; `null` otherwise, and `null` for a roll without slip, which has
nothing to return to). While it is set, the detailed waveform draws what plays
in its top half (ROLL or LOOP) and the track's own time in its bottom half
(PISTA/TRACK), each with its beats, loop, cues and playhead. `real` comes with
the full state, not the faster position feed, so the bottom half moves at the
state's pace.

**Grid touch.** The Launchpad's Click layer on the first row of cues now uses
the catalog's `fx.touch` (released with `fx.touch_end`), so it plays on the
channel's touch unit and leaves its Beat FX alone; it lights while that kind
plays there. `fx.beat_touch` in an older grid file does the same.

**Verified.** `cargo test --workspace` (291 passed; new: a roll shows the real
position, a roll without slip carries on inside the rolled section and shows
none, slip still returns), clippy, fmt, `bun run check` (179; a press flips
roll slip), `bun run build`, `bun run core:check`.

**Not verified.** How the split waveform looks and reads while playing, the
roll toggle in the app, and the touch pads on the Launchpad: no app or
device test in this session.

**Next.** Slot pads on the grid (FX 1–3 per channel); remember roll slip
across launches if the maintainer wants it as a preference.

## Effects and the agent grid together on main · 2026-12-08

The effect slots and touch units (ADR-052) and the Launchpad through the
nu9ve agent (ADR-051) are merged on `main`; the effects decision was renumbered
from 051 to 052. **Verified after the merge:** `cargo test --workspace` (290
passed), clippy, `cargo fmt --all -- --check`, `bun run check` (179),
`bun run format:check`, `bun run build`, `bun run core:check` (`da1c0f5`,
current). **Not verified:** sound, the DDJ-SB FX buttons and the Launchpad
through the agent on the devices. **Next:** see the entry above.

## Three effect slots per channel and a touch unit apart · 2026-12-08

Each music channel has, after its Beat FX unit, **three effect slots** that
can be on together, with one shared depth and division (ADR-052), and then a
**touch unit**; the master has a touch unit after its own. Trigger FX pads,
the XY STUTTER/RECYCLE/GATE/PITCH surfaces and Release FX Echo Out play on the
touch unit and never change the channel's Beat FX, so the two-second and
six-second restores are gone. New commands: `fx.slot1_on`–`fx.slot3_on`,
`fx.slot1_kind`–`fx.slot3_kind`, `fx.slots_depth`, `fx.slots_division`,
`fx.touch`, `fx.touch_end`, `fx.touch_depth`, `fx.touch_division`; snapshot
`fxSlots` and `touchFx`. The DDJ-SB's three FX buttons per side toggle slots
1–3 and its FX knob is their depth (slip and reverse leave the hardware). The
**curado** layout's herramientas shows FX 1 · 2 · 3; the DDJ-SB console on
screen shows the three buttons by effect name.

Memory: Recycler now records into the roll line, so a unit holds two 8 s lines
(about 6.3 MB at 48 kHz); twelve units are some 75 MB against 28 MB for three.
CPU: a unit that is off and silent for a whole echo line sleeps.
`fx_budget` (release, off a real-time thread, 256 frames, 11 s warm-up, run
back to back against `HEAD`): two decks with no effects 6.7 % median against
6.9 %; all reverbs, EQ and filters 14.1 % against 14.0 %; with three slots per
channel and every touch also on, 15.7 %. p99 and worst cases on this machine
vary from run to run by several times and say little.

**Verified.** `cargo test --workspace` (287 passed; new: three slots at once in
order under one depth, slots off pass audio exactly, a touch leaves the unit
and slots alone, the master's touch, Echo Out on the touch unit, Player mode
switches them off, argument checks, a unit sleeps only after its tail and
wakes to play, kinds sharing the roll line; the allocation audit runs every
kind on three slots and every touch, and a sleep and wake),
`cargo clippy --workspace --all-targets -- -D warnings`, `bun run check`
(179; Trigger FX and XY on the touch unit, toggles, the id shape), `bun run
build`, Prettier. `cargo fmt -- --check` passes on the three workspace
packages; `cargo fmt --all` cannot run in this worktree, which sits inside the
main checkout, so cargo takes the outer workspace for `vendor/`.
`bun run core:check` passes in the main checkout; here it misses two
`nu9ve-stems` fixture logs that the root `.gitignore` (`*.log`) keeps out of
git, and this change touches nothing in `vendor/`.

**Not verified.** How any of it sounds; the DDJ-SB buttons on the device; the
new panel and console seen in the app. The `.app` was not built or installed.

**Next.** The grid's `fx.beat_touch` still borrows the channel's Beat FX: move
it to `fx.touch`/`fx.touch_end` and add slot pads (note left for the grid
session). Listen to three slots and a touch together, and check the DDJ-SB
buttons and knob on the device.

## The Launchpad through the nu9ve agent, the person's grid, EQ low to high · 2026-12-08

curado is a client of `nu9ve-surface/1` (core crate `nu9ve-surface`, ADR-051).
With the nu9ve agent running (nüün, Stalker), curado no longer draws on the
Launchpad: it closes its ports inside the client's notice, writes the flat
map of the page shown to `controllers/_/curado.json`, declares its catalog
(every pad's action, `grid.shift|click|delete`, `surface.page.<id>`, all
momentary) and sends the engine's lights as states. Presses come back with
their control; curado reads the layer in its own grid file. Without the
agent, direct mode as before; after the agent leaves, 2 s and `forget`. The
window's focus sends `focus`. The person's grid is
`controllers/<profile>/curado.grid.json` (folder `_` until curado adopts
nu9ve-profile), read in both modes every 2 s; Settings → MIDI → Grid → Make
my own grid writes curado's there. `GridStatus` gains `owner`, `agent`,
`source`, `mapFolder`. The EQ on the Deck and EQ pages now runs LOW, MID, HI
from left to right (the maintainer's report). Core re-pinned at `da1c0f5` as
its own change (surface, ipc, the surface, controller-map and profile
contracts).

**What the suite's map cannot say yet** (asks for the core, MIDI.md): pages
carried by the agent, modifier layers, a light per control, position pads,
`idle` colors, `init` and capabilities, MCP tools to edit an app's map per
profile.

**Verified.** `cargo test --workspace` (283 passed; new: the plain map of
each page reads back as a §3 map, the catalog has pages and modifiers and no
layer, the person's copy reads and an unknown profile is refused, every
routed control has a light and becomes its action's state, the EQ order),
clippy, fmt, `bun run check` (178; the new `midi_grid_copy` is ACL-listed),
`bun run format:check`, `bun run build`, `bun run core:check` (pinned at
`da1c0f5`, current). Installed with `bun run desktop:install` (signed and
verified, not launched; binary SHA-256 `76f21f67100a2007…`).

**Not verified.** No live agent and no device: the hand-over between modes,
the map the agent reads, the lights through it and the momentary modifiers
are only covered by unit tests here and by the core's client tests. The agent
installed is 0.6.0: it does not route object arguments, so curado's pads stay
dark through it until 0.6.1 is installed (the grid settings say so).

**Next.** Install the agent 0.6.1 (nüün/Stalker ship it) and try the grid
with nüün open: page via Session, Shift/Click/Delete, a roll released, quit.
Take the core asks to the core session. A separate proposed session adds
independent effects per channel (the DDJ-SB's three FX buttons).

## Click as a second Shift, loop cues, FX touch, and the blackout that waits · 2026-12-08

The Launchpad lit with curado's own page after quitting: the blackout was
sent, but the ports closed at once and CoreMIDI sends after the call returns.
Now the grid goes dark on `RunEvent::ExitRequested`, waits 80 ms and then
closes (`nu9ve-surface-v1` §7.1, core `da1c0f5`).

The grid has a third layer, Click (Left 2), and `Mods` replaces the two flags.
On the Deck page an empty hot cue saves on its press; Shift on a cue saves the
playing loop as that cue; Click holds a beat FX on row 1 (touch) and plays
samples on row 2 (1–4 on A, 5–8 on B). Shift also moves the loop by its length
(IN/OUT), exits or re-enters it (½, ×2), jumps 16 (±4), resets the tempo
(SYNC), syncs the key (KEY), stutters from cue 1 (PLAY), puts the master in
the headphones (PFL), moves ten tracks (Up/Down) and fine-tunes columns of
pads toward the pressed pad (Mezcla, EQ). New grid actions: `loop.move`,
`deck.tempo_reset`, `fx.beat_touch`. Under a modifier a pad lights for what it
would do (a sample's state, the beat FX on). The MIDI guide previews Click.

**Verified.** `cargo test --workspace` (280 passed; updated: layers, the
engine form of every grid action, lights under Shift and Click), clippy, fmt,
`bun run check` (178), `bun run format:check`, `bun run build`,
`bun run core:check` (it notes the core moved past the pin: `nu9ve-stems` and
now `nu9ve-surface`).

Installed (signed, not launched; binary SHA-256 `b38977d0d3861ed7…`).

**Not verified.** On the device: the blackout on quit, the new layers, the
beat FX touch timing.

**Next.** Move curado to core's Rust `nu9ve-surface/1` client and the suite's
maps per profile, so colors and actions are configurable through the agent
(and its MCP) instead of a bundled file: re-pin the core first, as its own
change.

## Kills and the filter pad toggle with the centre, Shift steps · 2026-12-08

The cyan filter pad on the Deck page did nothing from the centre (it only set
the centre). Now a kill or the filter pad goes to its position from the centre
(band at 0, filter swept down to 20 %) and back to the centre from anywhere
else; Shift raises and Delete lowers them 1/16 of the travel per press. The
file format gained a `step` on Shift and Delete layers; the MIDI guide shows
it. The Launchpad lit after quitting curado was the nu9ve agent, running with
nüün and Stalker, drawing its own page: curado was no longer running.

**Verified.** `cargo test --workspace` (280 passed; new: the toggle with the
centre, the steps and their limits), clippy, fmt, `bun run check` (178),
`bun run format:check`, `bun run build`, `bun run core:check`. Installed
(signed, not launched; binary SHA-256 `b1811efb48e87984…`).

**Not verified.** On the device.

## Launchpad colors under Shift, rolls on the Deck, the MIDI guide · 2026-12-08

The Deck page's row 6 is jump −4, roll ½, roll 1, jump +4 (the 1-beat jumps
gave way to rolls), and SYNC, MASTER, KEY, SLIP are blue, cyan, green and
white. A Shift or Delete layer can carry its own color: under Shift the loop
pads turn yellow (roll) and the cues white (save); under Delete the cues turn
red. The side panel has a **midi** tab: the shown page drawn as the device
draws it, the pages and the current one in their colors, each pad named on
pointing, the Shift and Delete layers previewed and a legend of what each
color means. Console knobs, faders and keys driven by the current page carry
a dot in the pad's color. `GridStatus` now carries the page's pads, refreshed
at 25 Hz instead of every MIDI tick. MIDI.md, Grid controllers.

**Verified.** `cargo test --workspace` (279 passed; new: layer colors, the
pads on a 10 × 10 frame), `cargo clippy --workspace --all-targets -- -D
warnings`, `cargo fmt --all -- --check`, `bun run check` (178; new: labels,
layer colors, the legend, the pads behind a screen control), `bun run
format:check`, `bun run build`, `bun run core:check`. Installed with `bun run
desktop:install` (signed and verified, not launched; binary SHA-256
`69e89dcc60dbe65c…`).

**Not verified.** Neither the device nor the app was opened: the MIDI tab and
the dots have not been seen, and the colors are not checked on the pads.

**Next.** Look at the MIDI tab and the dots, and play the Deck page with Shift.
Dots for the DDJ-SB's mappings (they have no color yet), and choosing a page
from the MIDI tab.

## Launchpad: Mezcla, EQ, FX and Sampler pages, mode and page buttons · 2026-12-08

The grid now has every page the maintainer asked for (ADR-050,
[Grid controllers](MIDI.md#grid-controllers)). Alone: **Deck**, **Mezcla**
(VOL, FILTRO, TRIM, ECHO as columns of pads per deck), **EQ** (HI/MID/LOW
columns, kills, master and phones levels, auto gain), **FX** (color FX, beat FX
kind, division, depth, on, release FX; Shift aims at the master unit) and
**Sampler** (samples 1–8, bank, level, transpose). With a mixer: Pads, FX,
Sampler. The right column picks the page; Top 5–6 switch Player/Mix through
the interface, Top 7–8 step pages. Columns light as a bar (or a point) from
the engine's value, and the lit pad of a centred control returns it to the
centre. `init` sets each deck's color FX to FILTER when the Launchpad is alone.
Colors now mean the same on every page (MIDI.md, Lights): empty hot cues dim
white, IN green, OUT red, ½/×2 yellow, jumps of 4 purple; alone, the Deck
page's row 5 kills HI/MID/LOW and sets the filter back to the centre, and
roll moves to Shift on the loop pads. The format gained `idle` (dim color) and
`"show": "away"`. On quit (Quit, tray, SIGTERM/SIGINT through a flag the MIDI
thread turns into the normal exit; `libc` 0.2, already in the lock), curado
turns the pads off and closes the device.

The "dead" top-right and Scene buttons reported by the maintainer come from
the nu9ve agent: while `nu9ve agent serve` runs (with nüün and Stalker) it owns
the Launchpad, draws the front app's page and routes presses there, so both
programs draw and presses reach both. curado is not a `nu9ve-surface/1`
client yet.

**Verified.** `cargo test --workspace` (278 passed; new: kills and filter reset on the Deck page, mix column as a bar,
sample pads by state, centred return for EQ and gain, internal actions skipped
by the engine check, nine page buttons), `cargo clippy --workspace
--all-targets -- -D warnings`, `cargo fmt --all -- --check`, `bun run check`
(174), `bun run build`, `bun run core:check` (passes, same `nu9ve-stems` note). Installed with `bun run desktop:install` (signed and verified, not launched;
binary SHA-256 `70073875545e330f…`).

**Not verified.** No device test by the agent: the pages and the off-on-quit
on the real Launchpad, and Player/Mix from Top 5–6.

**Next.** Try every page on the Launchpad with the nu9ve agent stopped. In
the core: a Rust `nu9ve-surface/1` client with object arguments and pages
inside an app, and the documented device lifecycle (open, take over, give
back, quit, crash) for apps that drive a device directly.

## The Launchpad Pro as a grid with pages by set-up · 2026-12-08

curado drives a Launchpad Pro by itself next to the chosen MIDI input
(ADR-050, [Grid controllers](MIDI.md#grid-controllers)). Alone it carries the
mix on the **Deck** page: per half (A left, B right) hot cues 1–8, loops,
IN/OUT/½/×2, roll, beat jump, SYNC/MASTER/KEY/SLIP and PLAY/CUE/PFL/REV, with
the bottom row as an 8-place crossfader. With the DDJ-SB connected (its preset
now says `"provides": ["mixer"]`) the **Pads** page replaces it: transport and
crossfader go back to the mixer, and the grid gives release FX, tone steps,
key sync, quantize, beat FX units, PFL and sample banks. Shift saves a hot cue
and Delete removes it; the top row moves and loads the list. Lights come from
the engine's snapshot through `nu9ve-midi`'s `LightBoard`: color is the
section, brightness the state. Settings → MIDI → Grid shows it and turns it
off (`midi-grid`). The Launchpad can no longer be chosen as the input, and an
older choice of it is forgotten. `bankMove` from MIDI now reaches the
interface.

**Verified.** `cargo test --workspace` (274 passed, 9 new: the grid file and
its refusals, pages by set-up, mirrored halves, Shift and Delete, every
action and release valid for the engine, lights from engine state and held
pads, the crossfader's centre, the DDJ-SB's capability, the forgotten grid
choice), `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt
--all -- --check`, `bun run check` (174), `bun run format:check`, `bun run
build`, `bun run core:check` (passes; it notes that the core changed
`nu9ve-stems` after `9ea23bd`, a re-pin for its own change). Installed with `bun run desktop:install` (signed and verified, not launched; binary SHA-256 `0e9745940c9efbf2…`).

**Not verified.** Nothing was played on the device and the app was not
opened (no visual app test without a new instruction): Programmer mode on
connect, the colors on real pads, pad response, unplugging and plugging back,
and both curado and the nu9ve agent drawing on it at once.

**Next.** Play the Deck page on the Launchpad. Then the Mixer (columns of
pads as faders), EQ, FX and Sampler pages, and the screen's pad mode
following the grid's page. For the core: a Rust client of `nu9ve-surface/1`
with object arguments, and pages inside an app with capability conditions.

## Stems with the core's worker, `nu9ve-stems` · 2026-12-08

The pin stays at `9ea23bd` and adds `rust/nu9ve-stems`,
`python/nu9ve-stems-worker`, its contract and its examples. `native/separate.py`
is gone: curado embeds the core's worker, and `nu9ve-stems` probes it, runs it
(under `nu9ve-jobs` on macOS and Linux), reads its events and checks its
`result.json` (ADR-049). The worker writes into `<job>/stems`. Failures show
curado's phrase by the worker's `code`. `Cargo.lock` gains only the path crate.

**Verified.** `bun run core:check` (current), `cargo test --workspace` (265
passed: 15 stems tests adapted, 1 new for the engine choice), `cargo clippy
--workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`,
`bun run build`. Installed with `bun run desktop:install` (signed and verified,
not launched; binary SHA-256 `6724e0213244c545…`, carrying the core's worker).
**Real, on this Mac:** with SoundShop's environment
(demucs-mlx 1.6.1, its models beside it), `real_stems` turned an 8 s
synthetic signal into four stems of 8.00 s in 14.4 s, and `real_cancel`
cancelled while separating ended 131 ms later with an empty store and no
worker left (`pgrep`). The worker's Python tests in the core: 36 passed, 1
skipped.

**Limits.** `bun run check`: `theme contract` timed out (6.9–9.5 s against
5 s) with a load average of about 52 from other sessions; alone with
`--timeout 30000` it passes 8 of 8, and `src/` did not change. Windows: not
compiled or run; the run there is curado's own around the crate's pieces.
Not seen in the app (no visual app test without a new instruction): Settings
→ Stems finding the environment, and a separation from the library.

**Next.** On Windows: build, `real_stems` and `real_cancel` with a CPU
Demucs, and the NSIS kit with `NU_` → `NU9VE_`. For the core: a probe that
opens no console window on Windows.

## System notifications from `nu9ve-notify`, core at `9ea23bd` · 2026-12-08

The pin moves to `9ea23bd` (after `d137ff2` only Swift changed) and adds
`rust/nu9ve-notify` and `data/notify-vectors-v1.json`. `notify.rs` keeps the
catalog, Settings → Avisos, `plan_for`, the identifier rule and the
`Notifier`; the queue, plan, cleaning, adapters and `send_next` come from the
crate, and `notify_macos.rs` is gone (ADR-048). `Cargo.lock` gains only the
path crate: the four objc2 crates move from curado to it at the same versions.

**Verified.** `bun run core:check` (current), `cargo test --workspace` (264
passed: curado's 12 notification tests, 1 new for a foreign identifier, 3
dropped that tested the queue itself), `cargo clippy --workspace
--all-targets -- -D warnings`, `cargo fmt --all -- --check`, `bun run check`
(174), `bun run build`, `bun run format:check`. The crate's own tests and the
shared vectors in the core checkout at `9ea23bd` with `--features macos` (14
passed), including that the adapter stays `Unavailable` outside a bundle. Installed with
`bun run desktop:install` (signed and verified, not launched; binary SHA-256
`9a7c25dc676df2ab…`); the binary links `UserNotifications.framework` and
carries the `Nu9veNotificationDelegate` class.

**Not verified by hand** (no visual app test without a new instruction): the
same checklist as on 2026-12-04, now with the crate's delegate: the
permission dialog, a real notification with curado in the background, and the
click with the window open and closed.

**Next in the alignment with the core.** The core's stems worker with
`separate_worker` in place of `separate.py` (needs a real separation); the
NSIS kit with `NU_` → `NU9VE_`, on the Windows PC.

## nu9ve/core at `d137ff2`, tempo pickup from `nu9ve-midi` · 2026-12-08

The pin moves from `0ef9e1f` to `d137ff2`; the paths are the same. Within
them: `Pickup`/`Pickups` in `nu9ve-midi`, `argument` as text or object in its
map reader (curado reads its preset itself, so nothing changes), `slug` in
`nu9ve-fs`, jiu's icons in `brand/` and documentation in the contracts.
`crates/midi/src/pickup.rs` is gone; `tempo_fader` uses `Pickups` and
`default_tolerance` (ADR-047). `Cargo.lock` gains only `unicode-normalization`
0.1.26, through `nu9ve-fs`.

**Verified.** `bun run core:check` (current), `cargo test --workspace` (266
passed, 3 new in `crates/midi/tests/pickup.rs`; 263 before the change, also
green right after the re-pin), `cargo clippy --workspace --all-targets -- -D
warnings`, `cargo fmt --all -- --check`, `bun run build`, `bun run
format:check`. Installed with `bun run desktop:install` (17.06 MiB, signed
and verified, not launched; binary SHA-256 `192411c4afca58df…`).
`bun run check`: one test failed once right after the Rust
suite ran, unnamed in that output, and 174 of 174 passed in the two runs
after; most likely the known timing-sensitive `theme contract`.

**Not verified on the device.** Tempo pickup on the DDJ-SB (still part of its
hardware checklist).

**Next in the alignment with the core.** `nu9ve-notify` (feature `macos`) in
place of the generic part of `notify.rs` and all of `notify_macos.rs`; the
core's stems worker with `separate_worker` in place of `separate.py` (needs a
real separation); the NSIS kit with `NU_` → `NU9VE_`, on the Windows PC.

## nu9ve/core re-pinned at `0ef9e1f` · 2026-12-07

Three core commits after `a1453d6` touch curado's paths: `nu9ve-progress`
counts a measure without a total against the record's own (curado's encargo),
the `nu9ve-music` README no longer claims nobody uses it (the other encargo),
and the core's crates pin `serde_json` 1.0.157, which `Cargo.lock` follows
(1.0.154 → 1.0.157, nothing else). `action.rs` drops the workaround that passed
the record's total back into every measure (ADR-044).

**Verified.** `bun run core:check` (current), `cargo test --workspace`
(including the record test that fails against the previous crate),
`cargo clippy … -D warnings`, `cargo fmt --check`, `bun run check` (174),
`bun run build`. Installed with `bun run desktop:install` (17.06 MiB, not
launched; binary SHA-256 `d6f20c6a4beee52a…`).

## The DDJ-SB preset in command ids · 2026-12-07

`crates/midi/presets/pioneer-ddj-sb.json` names its actions as
`nu9ve-controller-map-v1` §3 does: `{control, action: "deck.play_pause",
argument: {deck: "a"}}` (ADR-046). The kind → id table moved to
`crates/midi/commands.json`, which both the catalog (`commands.ts`) and the
Rust preset reader use. A continuous command leaves its value to the control,
and the tempo `range` is `[0.9, 1.1]`. Saved and learned bindings are unchanged.

**Verified.** Before replacing the file, every one of the 95 mappings and both
`init` actions were resolved and compared with the old file: identical except
the two tempo faders' unread placeholder value (1 → 0). `cargo test
--workspace` (5 new in `curado-midi`), `cargo clippy … -D warnings`,
`cargo fmt --check`, `bun run check` (174 tests, 3 new), `bun run build`,
`bun run format:check`. Installed with `bun run desktop:install` (17.06 MiB,
not launched; binary SHA-256 `d568bdee532c26b4…`). Not on the device: nothing a controller does should
change, and that is what the comparison checked.

**Limits.** Two pre-existing timing-sensitive tests failed under load and
passed alone: `theme contract` (about 4–4.5 s against a 5 s timeout) and
`tracking::tests` (helper processes).

**Next.** Saved bindings in command ids (a migration of stored settings); the
DDJ-SB lights as `onOff` once seen on the device; the keyboard panel reading
the catalog.

## Command ids, the deck as an argument · 2026-12-07

`src/lib/commands.ts` (ADR-045): curado's 73 action kinds as a
`nu9ve-commands/1` catalog, one stable id each (`deck.play_pause`,
`mixer.crossfader`, `fx.beat_on`…) with the deck, sample or beat FX unit as an
argument, as the maintainer chose. `toCommand` and `toAction` convert. The
commands contract, its examples and `scripts/commands-examples.py` join the
pinned paths (same core `a1453d6`). Nothing imports it in the app yet, so the
bundle is unchanged and was not rebuilt.

**Verified.** `bun run check` (171 tests, 10 new: the contract's 29 examples,
the catalog valid in Spanish and English, the reference `--validate` through
the pinned script, every engine kind covered, and every action from keys,
MIDI learning, mixer keys and the DDJ-SB preset going to a command and back),
`bun run core:check`, `bun run build`, `bun run format:check`. No Rust changed.

**Next.** The DDJ-SB preset in command ids (`nu9ve-controller-map-v1`); the
keyboard panel reading titles and groups from the catalog; `run` and `mcp`
when curado has an engine method to serve.

## The action record's rules from `nu9ve-progress` · 2026-12-07

`action.rs` drops its own copy of the `nu9ve-action-v1` rules and uses the
pinned `nu9ve-progress` crate (ADR-044): open, measure, close, `may_start`,
`expired`, ids and instants. The store, heartbeat, keep time, cancellation and
the `Meter` API stay curado's, so `lib.rs` and the frontend do not change.
`rust/nu9ve-progress` joins `vendor/nu9ve-core.paths` (same core `a1453d6`);
`Cargo.lock` gains only that path crate.

**Verified.** `bun run check` (161 tests), `bun run core:check`, `bun run
build`, `cargo fmt --all -- --check`, `cargo test --workspace` (262 passed,
1 new: every read of a whole action passes the crate's `problem` and
`step_problem`; one old test of curado's own instant formatter left with it)
and `cargo clippy --workspace --all-targets -- -D warnings`.
`bun run desktop:install` built and signed the 17.02 MiB bundle (signature
verified) and installed it (binary SHA-256 prefix `8d4bce640acc4bc2`); the
app was not opened.

**Intermittent, not from this change.** Three `tracking::tests` lifecycle
tests (a shell-script helper must say `running` within 3 s) failed twice
right after a rebuild and then passed 8 times in a row; without this change
they passed 4 of 4. They look load-sensitive. Not fixed here.

**Not verified by hand:** an import, a re-analysis and a separation in the
app with the new record (no visual app test without a new instruction).

## Core `a1453d6`, the core speaks only of itself · 2026-12-07

The pin moves from `5297277` to `a1453d6`. Paths unchanged. Within curado's
paths: the contracts lose their «Adopción» sections and their links to the
private coordination (who adopts what now lives only there); `make-icons.py`
checks for Pillow and fontTools and exits with a clear message instead of a
trace; `sync-core.sh` gains `--link-suite`. No rule changed for curado, no Rust
code changed and `Cargo.lock` is untouched.

**Verified.** `sync-core.sh --check` at `a1453d6`, `bun run check` (161
tests), `bun run core:check`. The app did not change, so it was not rebuilt or
reinstalled.

## System notifications on macOS · 2026-12-04

`nu9ve-notifications-v1` for long actions (ADR-043): `notify.rs` (catalog,
settings, plan, queue with limits and a sending thread with a deadline) and
`notify_macos.rs` (`UNUserNotificationCenter`, a click delegate, only inside an
`.app`). `Actions::on_closed` hands each ended record to it. Settings has a new
**Avisos** tab. The contract is now pinned
(`contracts/nu9ve-notifications-v1.md`, same core `5297277`).

**Verified.** `bun run check` (161 tests, 4 new), `bun run core:check`, `bun run
build`, `cargo fmt --all -- --check`, `cargo test --workspace --locked` (262
passed, 14 new, 11 ignored) and `cargo clippy --workspace --all-targets
--locked -- -D warnings`. The Rust tests drive the queue and the notifier with
a fake adapter: only what nobody watches is sent, a source turned off queues
nothing, a refused permission withholds with its reason, a stalled adapter
times out without blocking, retries replace and the limit withholds.
`bun run desktop:build` signed the 16.97 MiB bundle by team (hardened
runtime, `codesign --verify --deep --strict` passed); the binary links
`UserNotifications.framework`. Installed with `bun run desktop:install
--no-build` (binary SHA-256 prefix `1216576f6d9ef97d`); the app was not
opened.

**Not verified by hand** (no visual app test without a new instruction): the
permission dialog when turning the channel on, a real notification after an
import or separation with curado in the background, the click with the window
open and closed, «No molestar», the lock screen with and without «ocultar el
detalle», and System Settings with notifications blocked for curado.

**Next.** That checklist on the Mac. Windows and Linux adapters; the theme
sound when the suite's sound pack exists.

## Licensed MIT OR Apache-2.0, ready-to-open pass · 2026-12-04

The maintainer confirmed the suite's license for curado (ADR-042):
`LICENSE-MIT` and `LICENSE-APACHE` (holder «The nu9ve authors», as in
nu9ve/core), `license = "MIT OR Apache-2.0"` in the three Rust packages and
`package.json`, and a trademark note in both READMEs. Licensing, Quality,
Roadmap and AGENTS no longer say the license is pending.

A pass over the tracked files for what a public repository must not carry:
one absolute path with the user's home in an old entry became
`~/Applications/curado.app`. Paid apps (SoundShop/SoundBender, nove) appear by
name only, without links, as the suite's rule asks. Links to nu9ve/inner-core
and nu9ve/core-history stay: they are private, as in the core.

**Verified.** `bun run check` (157 tests), `bun run core:check`, `bun run
build`, `cargo fmt --all -- --check`, `cargo test --workspace --locked` (248
passed, 11 ignored) and `cargo clippy --workspace --all-targets --locked -- -D
warnings`; `Cargo.lock` unchanged. Only package metadata changed in the app,
so it was not rebuilt or reinstalled.

**Still open before opening.** Contribution terms (DCO or not), third-party
notices and source instructions in the bundle, and the maintainer making the
repository public with a new single-commit history.

## Core `5297277`, the core's new history · 2026-12-04

On 2026-12-04 nu9ve/core restarted as a single public commit; the old history
(with the previous pin `bc11c89`) lives in the private nu9ve/core-history.
The pin moves to `5297277`, the new `main`. Every path in
`vendor/nu9ve-core.paths` still exists, so the list is unchanged.

- **What changed within curado's paths:** the six vendored crates now declare
  `license = "MIT OR Apache-2.0"` (was `UNLICENSED`), which an open curado
  needs; `make-icons.py` writes `mark.pdf` without a mask (curado does not use
  the mark yet); the theme, icon, action and macOS contracts are now
  **in force** («vigente»), and their links point to nu9ve/inner-core, where
  the suite's coordination moved. No rule changed for curado, no Rust code
  changed and `Cargo.lock` is untouched.
- **Already done, the suite's row was stale:** the shared theme roles have
  had their CSS tokens since ADR-039 (`SUITE_ROLE_TOKENS`).

**Verified.** `sync-core.sh --strict` at `5297277`, `bun run check` (157
tests), `bun run core:check`, `bun run build`, `cargo fmt --all -- --check`,
`cargo test --workspace` (248 passed, 11 ignored, as before the pin) and
`cargo clippy --workspace --all-targets -- -D warnings`. The app did not
change (curado bundles no `mark.pdf`), so it was not rebuilt or reinstalled.

**Next.** Open curado once to accept the camera and check the next build does
not ask again; the DDJ-SB checklist and auto gain listening (hardware); system
notifications at the end of a long action (needs the notification plugin, a
new dependency); preparing the repository to open (license files, public
links, no machine names); Appearance → Icon.

## Signed by team, no more permission prompts per build · 2026-11-30

`scripts/sign-local.ts` now signs with the pinned `nu9ve_sign.py` (ADR-041):
Apple Development, hardened runtime, the camera entitlement and a designated
requirement by team. The pin adds `scripts/nu9ve_sign.py` (same core
`bc11c89`).

**Verified.** `bun run desktop:build` signed the 16.75 MiB bundle with the
keychain's Apple Development identity: `TeamIdentifier=CL6T53DD56`, `flags`
`runtime`, entitlement `com.apple.security.device.camera`, `designated =>
identifier "studio.curado.player" and anchor apple generic and certificate
leaf[subject.OU] = CL6T53DD56`, and `codesign --verify --deep --strict`
passed. `spctl` rejects it, as expected without Developer ID and
notarization. Installed with `bun run desktop:install --no-build` (binary
SHA-256 prefix `87bd9afcc7f410c7`); the app was not opened.

**Next.** Open curado, turn tracking on and accept the camera once; after the
next build it should not ask again. Watch for anything hardened runtime
blocks (tracking, Metal visuals, stems, MIDI, audio output).

## Core `bc11c89` and the suite's Bender icon · 2026-11-30

- **Pin** moved from `bb3a16e` to `bc11c89` (79 commits). Within the paths
  curado uses, only `nu9ve-midi` (0.1.0 → 0.2.1: CoreMIDI port, lights,
  effects, SysEx reader; it now embeds the Launchpad Pro profile, so
  `data/midi/novation-launchpad-pro-v2.json` joins the path list), the
  interaction contract (§1: controller actions come from the same catalog and
  never open a modal) and the theme contract (`icon` field, Stalker's identity)
  changed. curado still uses only the reader, detection and the DDJ-SB
  profile; its own CoreMIDI adapter is unchanged.
- **`nu9ve-icon-v1`.** The pin adds the contract, `brand/scripts`,
  `brand/sources` and `brand/fonts.json`. `bun run desktop:build` now runs
  `bun run brand:icons` (`scripts/brand-icons.ts`), which generates the
  BeatBender (pink `#FF6F9A`) and the original (1-bit sonidero) into
  `target/brand-icons`, outside git, and bundles the Bender through a Tauri
  config overlay (ADR-040). `src-tauri/icons` stay as the fallback for dev,
  tests and Windows. Generating from the pinned copy leaves
  `sync-core.sh --check` green.
- **Not adopted yet:** Appearance → Icon with the `icon` preference, the
  original in the Dock while running, the menu-bar template (S8), the
  title-bar mark and a generated `.ico` on Windows.
- **Interaction §1, new rule not met:** a controller action must not open a
  modal dialog. Not audited in curado's MIDI actions.

**Verified.** `bun run core:check` and `--strict` at `bc11c89`, `bun run
build`, `cargo fmt --all -- --check`, `cargo test --workspace` (248 passed, 11
ignored, as before the pin) and `cargo clippy --workspace --all-targets -- -D
warnings`. `bun run check` (157 tests) passes with `bun test --timeout
60000`; with the default 5 s the theme contract test timed out under a load
average of 44 from other builds, with and without these changes.
The signed 16.75 MiB bundle built with `bun run desktop:build` (was 15.73:
the Bender `.icns` is 1.2 MB) carries `AppIcon.icns` byte-identical to the
generated Bender (SHA-256 prefix `0886f80c6fa98883`). A first build used the
1024 px PNG as the window and tray icon and grew the binary by 4 MiB, because
`tauri-build` embeds it as raw RGBA, so the script now passes a 512 px copy.
Installed with `bun run desktop:install --no-build` (binary SHA-256 prefix
`f04eca7927b9204a`); the app was not opened.

**Next.** Look at the Dock icon after the next install (with authorization),
then the Appearance → Icon preference and the menu-bar template (S8). The
DDJ-SB checklist, auto gain listening, a background Demucs run and system
notifications (`nu9ve-notifications-v1`, approved by the maintainer on
2026-11-28) remain from earlier entries.

## Long actions outside the panel and a Demucs fraction · 2026-11-27

- **Title-bar indicator.** `ActionChip` in the header shows the percentage of
  what runs, or `…` without a measure, and how many actions run. A click opens
  the newest one in the large view.
- **Dock and taskbar.** `action-system.ts` mirrors the runs with
  `setProgressBar`: the least advanced measured action leads, the bar is
  indeterminate while nothing has a measure, it turns to the error state while
  an action has no heartbeat, and it clears when everything has ended. The ACL
  gains `core:window:allow-set-progress-bar` and
  `core:window:allow-request-user-attention` for `main` only.
- **Notice on finishing.** When an action ends with the window in the
  background, the Dock bounces once (`requestUserAttention`, informational).
  A system notification is **not** sent: `nu9ve-notifications-v1` asks for a
  notification channel with its own permission, Settings → Notices, sound and
  limits, which needs the notification plugin (a new dependency) and a
  decision.
- **Demucs fraction.** `separate.py` wraps `tqdm`'s `update` and `close`, which
  both engines use for their chunks, and sends `separating` events with
  `fraction` at most every 0.25 s. A bag of models (`htdemucs_ft`) counts one
  bar per model. Rust passes the fraction into a weighted measure (preparing
  4 %, loading 6 %, separating 80 %, writing 5 %, storing 5 %), so separation
  now has a percentage and an ETA. Checked with simulated bars (one and four,
  by iteration and by `update`): the fraction always rises and ends at 1. Not
  run with a real Demucs.

**Verified.** `bun run check` (157 tests), `bun run core:check`, `bun run
build`, `prettier --check`, `cargo fmt --all -- --check`, `cargo clippy
--workspace --all-targets -- -D warnings` and `cargo test --workspace` (248
passed, 11 ignored; one new worker-fraction test). The signed 15.73 MiB bundle
was built and installed (binary SHA-256 prefix `f3b24d8c0333d969`, strict
signature check passed); the app was not opened.

**Next.** In the app, separate a track with the window in the background and
watch the Dock and the chip. Then decide on system notifications.

## Long actions, shared state colors and core `bb3a16e` · 2026-11-27

- **`nu9ve-action-v1`.** Import, re-analysis and stem separation write
  `nu9ve-action/1` records in memory (`action.rs`), read with the
  `action_progress` command. Both new commands are ACL-listed for `main` only.
  - Import reports `listing`, then `analyzing` file by file, with the file in
    hand and a log line for each. It can be cancelled between files, and what
    was imported stays.
  - Separation shows five phases with an indeterminate bar, because Demucs
    gives no fraction yet.
  - A compact panel shows one row per action; a row opens the large view with
    the log. Success leaves after 6 s, while failures and warnings stay. The
    spinner remains only for the moments before the first record.
  - Records from Rust (running, complete with a warning, failed, cancelled and
    unknown) passed the core's reference check (`record_problem` in
    `scripts/action-examples.py`) in a one-off test run that was not kept.
    `action.ts` passes all 7 request, 11 valid, 20 invalid and 6 sequence
    examples.
  - Missing at the time: the title-bar indicator, Dock progress, the completion
    notice and sound, and the per-skin animation (see the entry above).
- **Theme roles to CSS tokens.** `SUITE_ROLE_TOKENS` maps all 15 shared roles
  and `secondary` to curado's tokens. A test checks that every style generates
  them. `--warning`, `--info` and `--warning-soft` are new. `--danger` and
  `--success` now derive from the suite's semantic colors. The default dark
  danger is `#ed7b74` (was `#f0af9d`) and success `#53ae74` (was `#a9caa0`),
  and the Windows installer palette was regenerated. Contrast tests cover the
  new states on every ground, in every style, mode and variant. Not seen in the
  app.
- **Prettier** passes on `src`, `scripts`, `docs`, both READMEs and `AGENTS.md`.
  The three earlier findings were table alignment and the order of `QUALITY.md`'s
  numbered list (now 13–19 in sequence).
- **Pin** `bb3a16e` adds the action contract and its examples. The local core
  checkout has an unpushed commit (`4a632cc`, Stalker rows in the theme
  contract), so `--strict` reports that one difference.

**Verified.** `bun run check` (153 tests), `bun run core:check`, `bun run
build`, `prettier --check`, `cargo fmt --all -- --check`, `cargo clippy
--workspace --all-targets -- -D warnings` and `cargo test --workspace` (247
passed, 11 ignored; 8 new action tests). `bun run installer:check` ran its art
check; the rest needs Windows. The signed 15.73 MiB bundle built with `bun
run desktop:build` and was installed with `bun run desktop:install --no-build`
(binary SHA-256 prefix `7840ffe532bb7a62`, strict signature check passed). The
app was not opened.

**Next.** Import a folder, cancel one, re-analyze a track and separate one in
the app, and look at the panel and the new state colors in each style. Then
come the title-bar indicator and Dock progress, and a Demucs fraction from
`separate.py`.

## Suite catch-up: core `6d1d85a`, loudness, analysis, stems, theme roles, Option fine · 2026-11-27

The pin moved from `1114e02` to `6d1d85a` (66 commits). Within the paths
curado already used, only `macos-app-v1` (a link), `nu9ve-interaction-v1`
(long actions in three sizes, read from `nu9ve-action-v1`), `nu9ve-theme-v1`
(era option for Macintosh and Windows 9x, `tinted` by default) and
`sync-core.sh` (`--repo inner-core`) changed. The era rule does not apply,
because curado offers neither skin. The long-action rule is a **Debe** curado
does not meet yet for import, analysis and stems.

- **`nu9ve-loudness`** replaces the offline meter. Own comparison on synthetic
  noise, kick and bass and a 1 kHz tone at 44.1 and 48 kHz: the shared meter
  reads 0.07–0.26 LU higher. The old one read low, and a 1 kHz tone at −6 dBFS
  per channel now gives −6.01 LUFS. Auto gain keeps −14 LUFS and may turn a track
  down by up to about 0.3 dB more. Not listened to.
- **`nu9ve-music`** replaces `beat.rs` and `music.rs`, which the crate holds
  unchanged. `ANALYSIS_VERSION` stays 3, so no stored analysis is redone. Its 13
  tests pass in the pinned crate (`cargo test --lib` on the copy).
- **`nu9ve-jobs`** supervises the stems worker on macOS and Linux: a process
  group, a watchdog (`curado --curado-job-watchdog`, routed before Tauri), and
  SIGTERM then SIGKILL on cancel. The stems tests pass with it, including
  cancellation, and no `sleep` child survived. A real Demucs separation and
  its cancel (`real_stems` and `real_cancel`, ignored without a Python
  environment) were not run. Windows keeps its own runner and was not
  compiled here.
- **Theme roles in TypeScript.** `src/lib/suite-theme.ts` gives all 15 roles
  exactly in the 110 shared vectors and the 44 tinted era vectors (2,473 checks).
  No style uses it yet.
- **Option fine-tunes, Shift takes large steps**, as the suite decided on
  2026-11-22. This applies to knob and slider drags, their arrows (a tenth of a
  step and four steps) and the waveform arrows (0.5 s, 5 s and 20 s). Force Touch
  pressure multiplies with Option as it did with Shift. With a pointer down,
  Option no longer opens the mixer's Option keys. Hints and Controls say so. The
  change is not tried by hand.

**Verified.** `bun run check` (145 tests), `bun run core:check` and `--strict`
at `6d1d85a`, `bun run build`, `cargo fmt --all -- --check`, `cargo test
--workspace` (239 passed, 11 ignored; 13 tests moved to `nu9ve-music`, one
added) and `cargo clippy --workspace --all-targets -- -D warnings`.
The signed 15.64 MiB ARM64 bundle built with `bun run desktop:build`, and its
executable answered `--curado-job-watchdog` without starting Tauri. It was
installed and registered with `bun run desktop:install --no-build`, passed
strict signature verification and matches the build (SHA-256 prefix
`1e955df04bcbb4a7`). The app was left closed.

**Next.** Listen to auto gain on known tracks. Run `real_cancel` with the stems
Python (`CURADO_TEST_PYTHON`). Try Option and Shift on knobs, faders and
waveform. The DDJ-SB physical checklist is still open, as is mapping the shared
roles to CSS tokens and adopting `nu9ve-action-v1` for long actions.

## CI by hand only · 2026-11-27

`.github/workflows/check.yml` now triggers only on `workflow_dispatch`, as the
nu9ve suite requires. It was previously untracked and set to run on every push
and pull request on macOS, Windows and Ubuntu. Local gates are unchanged and
run before each commit. The workflow has never run on GitHub. Its
`prettier --check` step covers `docs`, and the known Prettier findings in
`CONTROLS.md`, `QUALITY.md` and `STATUS.md` would fail that step until they
are fixed. The core pin (`1114e02`) is 66 commits behind `nu9ve/core`
`6d1d85a`. Only `macos-app-v1`, `nu9ve-interaction-v1`, `nu9ve-theme-v1` and
`sync-core.sh` changed within the pinned paths. The repin is the next change.

## DDJ-SB view in Mix · 2026-11-22

Mix adds a DDJ-SB view with two jogs and their elapsed time, BPM and key,
four pads per deck, deck FX, tempo and range, Browse/LOAD and a two-channel
mixer. A recognized controller suggests the view. RX3 remains the default
and the chosen view is stored separately from MIDI. Layout selection updates
presentation only. The DDJ-SB view uses the current native session, including
the decks, loops, sync, effects, samples and device-library load path. The
existing 95 preset bindings and shared 125-entry physical profile are intact.

**Automated.** `bun run check` passed (141 tests), including layout defaults,
storage, suggestion and stock loop-pad parity. `bun run build`,
`cargo fmt --all -- --check`, `cargo test --workspace` (251 passed, 11 ignored)
and `cargo clippy --workspace --all-targets -- -D warnings` passed.
`bun run core:check` passed. Strict freshness still reports the upstream
theme contract and sync-script changes from the prior session. Repository-wide
Prettier still reports the existing findings in `CONTROLS.md`, `QUALITY.md`
and `STATUS.md`. Vite warns about the main chunk exceeding 500 kB.

**macOS bundle.** The signed 15.51 MiB ARM64 bundle built with
`bun run desktop:build` and was installed and registered under
`~/Applications/curado.app` with `bun run desktop:install --no-build`.
Its installed signature passed strict verification and its executable
matches the build (SHA-256 prefix `99febc9d56ee45c5`). The app was left
closed.

**Hardware and visual follow-up.** Use the [DDJ-SB playback checklist](MIDI.md#ddj-sb-layout-and-playback-check)
with both decks sounding and again with a different controller. Listen to the
master and headphone cue, confirm the jog calibration and check clock/BPM/key
legibility in a small window. The [coverage inventory](MIDI.md#ddj-sb-v1-coverage)
distinguishes available actions, missing mappings and new features such as
temporary cue preview and native VINYL mode. Windows and Linux remain untested
for this view.

## Retro deck display and Camelot notation · 2026-11-22

The RX3 platter uses bundled Jersey 15 for the elapsed clock, BPM and
Camelot glyphs. Layered shadows give the text a deck-colored halo, and a
glass highlight sits over the cover. The conventional key name keeps the
monospace stack for sharps and flats. The readouts in every Mix view default
to Camelot (for example `1A`) in the primary position and show the note below.
The toolbar swaps them and stores the choice in the existing workspace.

Frontend checks (140 tests), build, Rust formatting, workspace tests (251
passed, 11 ignored), and Clippy passed. Core integrity passed and strict
freshness still flags the upstream theme contract and sync script. The signed
15.51 MiB Mac bundle was installed and verified (`99918c05472c18a0`). The app
was left closed. Check legibility at small console zoom, with light and dark
covers, and verify the notation choice after switching layouts and reopening.

## RX3 platter balance · 2026-11-22

The elapsed clock is 24 px and BPM and key are 21 px at the console's
unscaled size. Cover art fills the inner display, with a translucent backing
behind the text for contrast. A visual check with light and dark covers and
small console sizes remains pending.

Frontend checks (139 tests), build, `cargo fmt`, workspace tests (251 passed,
11 ignored), and Clippy passed. The core integrity check passed. Its strict
freshness check reported upstream theme-contract and sync-script changes
since `1114e0244f49`. This CSS adjustment uses the existing pin.

The signed macOS bundle (15.51 MiB) was installed and verified at
`~/Applications/curado.app` (executable SHA-256 `b05e49d7f341050d`). The app
was left closed.

## Switchable mix views and larger platter display · 2026-11-22

The maintainer's screenshot showed the prior installed platter readout.
Its executable matched the previous install (`79a55cad361da2e1`), while
the earlier readout build had been blocked by the running app.

Mix now offers RX3 (the default), curado, Compact and Monitor. Compact lays
out the curado decks and mixer in less space. When a recognized DDJ-SB is
connected, its button suggests Compact and the selected view stays in place.
Monitor shows larger waveforms and deck readouts, channel and master levels,
loop/sync/cue state, play/pause and crossfader. All views use the same session,
bindings and engine. Only the presentation preference changes on selection.
Leaving a view while dragging its on-screen jog releases that gesture.

On RX3, the jog display is larger. A mask keeps the artwork visible toward
the edge and the center dark under the larger elapsed time, BPM and key.
This build also includes the prior waveform default and tempo pickup work.

**Verified.** `bun run check` passed (139 tests), along with `bun run
core:check`, the strict core pin check (`1114e0244f49`), `bun run build`,
`cargo fmt --all -- --check`, workspace tests (251 passed, 11 ignored), and
workspace Clippy with warnings denied. The 15.62 MiB ARM64 bundle built and
was installed at `~/Applications/curado.app` with the app closed. The installed
code signature passed strict verification and its executable matched the
built bundle (`feae888a88c3b193`). The existing `rust-objcopy` missing-library
warning did not prevent bundling or signing.

**Manual follow-up.** Check the platter with light and dark covers and switch
through all views with both decks playing and the DDJ-SB connected. Confirm
that audio and MIDI stay active and the layout suggestion leaves the current
view in place. Monitor currently lives inside Mix.

## Tempo-scaled waveform, platter readouts and fader pickup · 2026-11-22

New or missing waveform scale settings follow playback tempo. An explicitly
saved original-time setting stays available. The console jog and classic
platter center show a larger elapsed track time with current BPM and key
below it. The clock is driven by the live position stream. BPM comes from
the local beat grid at the deck's tuning rate, and key follows transposition
and key lock. Decks with no track or missing analysis use a dash for values
they cannot show. Remaining time is still available in the deck displays.

Absolute MIDI tempo faders now wait for the physical position to cross the
current tempo after connecting, changing range, loading, changing output or
receiving an external tempo or sync action. The capture event preserves the
current value and subsequent movement takes control. A tempo outside the
current range stays in place until the range or tempo changes. The on-screen
fader stays at the rail edge and starts a drag from the current value, so
dragging it back into range is gradual. Native revisions reject any fader
command queued against an earlier tempo target.

The normalized pickup rule is a reusable Rust module in `curado-midi`.
See [Suite](SUITE.md#absolute-control-pickup) for the extraction boundary.

**Verified.** Frontend checks passed 138 tests and the locked Rust workspace
passed 251 with 11 ignored. Coverage includes the new default and explicitly
saved waveform scale, BPM telemetry for a variable beat grid at a changed
rate, pickup crossing and out-of-range behavior, and rejection of stale MIDI
commands after a manual tempo change or a load. Formatting, Clippy and both
core checks passed at `1114e0244f49`. The platter layout and pickup on the
physical DDJ-SB still need a manual pass.

**macOS bundle.** The 15.62 MiB ARM64 build passed deep strict signature
verification. Its executable SHA-256 starts with `796094adc0f23a8c`.
`bun run desktop:install --no-build` reported that the installed curado was
still running and left it in place. The build reported the existing debug-strip
toolchain warning.

**Next.** Set a deck to +12% at ±16%, switch to ±10%, and verify the tempo
holds and the cap stays at the top. Restore ±16%, cross +12% on the hardware
and verify capture without a step. Compare the new platter readouts with the
deck display during a track with a known key.

## DDJ-SB tempo and loop pads, waveform views · 2026-11-22

The maintainer confirmed the adopted DDJ-SB build worked overall and reported
that the fader stayed at ±10%, SHIFT + KEY LOCK did not cycle the range, and
pressing the same auto-loop pad again did not leave the loop.

**Controller.** The console and default DDJ-SB tempo faders share a native
per-deck session range (6%, 10%, 16%, 50%, initially 10%). Changes take effect
on the next fader move. The manufacturer's DDJ-SB MIDI table documents SHIFT +
KEY LOCK as note `0x60` on each deck channel. The adapter handles it when the
factory Key Lock mapping is active and no binding owns the shifted note. The
existing profile pin and saved mappings need no reset. Stock auto-loop pads
toggle in engine command order. Repeating the same pad exits and a different
pad resizes. Duplicate Note On messages before release count once.

**Waveform and preview.** Appearance offers the deck-colored energy map
(high/mid/low) and original-time or tempo-scaled detail. The latter holds
eight seconds of output time in view and uses the same coordinates for the
waveform, beat grid, loop marks and seek. Overview remains a whole-track
navigator. Active loops have visible boundary marks, and Touch Preview can
show stored loops before loading the selected track.

**Loading.** Detailed waveforms render visible tiles on demand with four
cached tiles per deck. Stale loads do not announce success, and Touch Preview
drops late seeks and starts after release or selection changes. A renderer
regression compared the playing deck's samples and position with and without
loading the paused deck and got identical output.

**Verification and install.** `bun run check` passed 138 tests. Locked
workspace tests passed 247 with 11 ignored, including native range cycling,
stock MIDI dispatch behavior, queued loop toggles and the playing-deck
comparison. Rust formatting, Clippy, frontend build and both core checks
passed at `1114e0244f49`. Global formatting still reports the three existing
Markdown files. The ARM64 bundle built and was installed at
`~/Applications/curado.app` with deep strict signature verification. The
built and installed executable hashes match (`79a55cad361da2e1` prefix).
The build reported the existing toolchain debug-strip warning. The app was
left closed.

**Hardware limits.** CoreMIDI connected to the DDJ-SB during a 90-second
capture and received no gestures. The latest SHIFT, fader, loop pads and
loading changes need a physical pass, including a listen while loading the
other deck. Check short loops and both waveform scales against the same
recorded cue points when visually testing is authorised.

## Shared MIDI adoption · 2026-11-22

Pinned `1114e0244f496bb62367e3097935061776e69c97` from the local nu9ve/core
checkout. curado uses `nu9ve-midi` v0.1.0 as a path dependency and joins its
DDJ-SB v1 profile with 95 local action mappings by stable ID. Compared all 125
addresses, modes, LSBs and verification flags with the pre-adoption preset.
The 95 actions retain their order, targets, values and transforms, including
both LOAD slots, jog encodings and scale, and the tempo range and deadband.
The shared profile labels CH 7 note 0x65 as unidentified. Both Browse press and
note 0x65 still have no default action.

**Verified on macOS.** The capture hash matches the baseline. The probe replay
produces identical output for all 1,165 messages and 18 gestures. CoreMIDI
listed the DDJ-SB with its preset, and a two-second live probe with logging
opened it and completed with no incoming messages. Native tests cover both
LOAD bindings and their deck slots, jog note releases and encoder steps, and
filter initialization on both decks across simulated output generations.
Deck B waits for Mix. SQLite tests read a remembered port, a legacy row and
a custom binding and exercise default selection for existing and new ports.

**Gates.** `bun run check` (137 tests), `bun run core:check`, strict pin
verification, `bun run build`, Rust formatting, locked workspace tests
(243 passed, 11 ignored), and workspace Clippy passed. The isolated vendored
crate passed all 19 tests. The repository-wide `bun run format:check` still
reports the same pre-existing Prettier findings in `CONTROLS.md`,
`QUALITY.md` and `STATUS.md`.

**Bundle.** `bun run desktop:build` produced a 15.49 MiB macOS app that
passed ad hoc signature verification. `bun run desktop:install --no-build`
installed and registered `~/Applications/curado.app` without launching it.
Installed executable SHA-256:
`e8df0f2ad5283fd61de9c787d377debe076ee108075b0a9de43b59a06884d82b`.

**Next.** Follow the [DDJ-SB hardware checklist](MIDI.md#macos-hardware-check):
listen on master and cue, try Browse and both LOAD buttons, compare scratch
and bend and measure a full jog turn, check Filter after changing outputs and
entering Mix, then unplug/replug and relaunch to check restoration of the
remembered port and bindings. Identify the physical gesture for CH 7 note
0x65 in WinMM. Windows and Linux were outside this adoption's verification.

## Shared MIDI handoff prepared · 2026-11-22

The [handoff](SUITE.md#shared-midi-handoff) identifies the exact source
working tree, the fixture, what moves to core and what curado must preserve
when adopting it. The source MIDI baseline passed 17 crate tests, seven
Tauri adapter tests and four frontend tests. The pin and strict check pass
at `2d45333`. The frontend gate (137 tests), build, Rust formatting, workspace
tests (254 passed, 11 ignored) and Clippy also passed. This baseline preceded the shared crate and its pin.

## macOS hardware baseline and suite review · 2026-11-22

**Suite.** Updated the core checkout and pinned its latest fetched commit
`2d453339c711`. The declared paths have the same content as the old pin
`9cd8a82`. `bun run core:check` and `sync-core.sh --strict` pass. The
[suite review](SUITE.md) records what curado already uses and how to bring
the shared roles and skins to TypeScript while preserving the native window.
English is partial. The core adoption records track the same gaps.

**Pioneer DDJ-SB on Apple Silicon, macOS 26.5 (25F71).** CoreMIDI listed the
Pioneer with its preset and the Komplete Audio 6 MK2. A 180 s live capture
received 10,219 MIDI messages with 10 s of initial silence. The capture
includes the right PLAY/PAUSE, both jogs, 14-bit faders and EQ, pads and
Browse. Corrected replay matched 33 of 34 detected controls. Pressing Browse
sent CH 7 note 0x41. The preset now records it and
keeps 0x65 from Windows as an unassigned center control pending confirmation.
CH 2 note 0x47 was seen without an identified gesture. The left PLAY/PAUSE
and right LOAD were not observed. A silent probe using curado's CPAL output
opened the Pioneer in CoreAudio with four channels at 44.1 kHz and received
callback acknowledgement for channel CUE.

**Setup fixes.** Audio settings now show the active device and channel count
and explain the master and cue output pairs in Spanish and English. A MIDI
preset's initial actions reach a replacement audio engine. Deck B defaults
wait for Mix mode, so selecting the Pioneer output or opening the app in
Player mode no longer loses the DDJ-SB's Filter selection.

**MIDI regression.** The Windows session's integration test referenced an
ignored fixture absent from Git, so the initial workspace test could not
compile from this checkout. A timestamped subset of the Mac capture is now
included. Replay begins the quiet baseline at connection time, so initial
silence does not cause real gestures to be treated as noise. The fixture
checks 14-bit pairing, FX mirrors, jog and browse encodings, and button notes.
The unit test for the tempo noise gate still passes. A controlled longer
idle test is needed to compare the Windows fader drift with this session.

**LPLBZ (USB FAT32).** `real_device`, `real_import`, `real_artwork` and
`real_xml` ran against the mounted drive. The parser found 2,800 tracks with
audio and analysis files, 51 playlists, one playlist folder and no dangling
playlist entries. In-memory registration imported 2,780 grids, 2,771 keys
and 157 hot cues. The artwork test found 1,120 JPEG covers. The export wrote
200 test track edits to a temporary XML outside the USB, and `xmllint --noout`
accepted it. All edits stayed in the test database and temporary XML.
Two MP3s from the drive also decoded into paused decks with the DDJ-SB
stream active. The native callback acknowledged both loads and channel CUE.
Importing the XML in rekordbox remains open.

**Automated checks.** `bun run check` (137), `bun run core:check`, the
strict core check, `bun run build`, `cargo fmt --all -- --check`,
`cargo test --workspace --locked` (254 passed, 11 ignored) and
`cargo clippy --workspace --all-targets --locked -- -D warnings` passed.
In core, the sync script tests and the device, volume and data example
validators passed. `bun run format:check` still reports the same existing
three Markdown files: CONTROLS, QUALITY and STATUS.

**Installed.** `bun run desktop:build` produced the 15.52 MiB ARM64 bundle.
`bun run desktop:install --no-build` installed and registered it in
`~/Applications/curado.app`. The installed and built executables match
(SHA-256 starts with `93ae99685b722b54`), and the installed bundle passed
deep, strict signature verification. The release build warned that local
`rust-objcopy` could not load `libLLVM.dylib` to strip debug information.
The app was left closed. Playback and visual inspection remain open.

**Next.** Follow the [DDJ-SB and LPLBZ hardware checklist](MIDI.md#macos-hardware-check)
in the installed app. Verify left PLAY/PAUSE, both LOAD buttons, separate
master and headphone audio, jog calibration and tempo direction, then controller
reconnect and audio recovery. Repeat the physical checklist on Windows. Suite
priority after that is `nu9ve-loudness` for offline metering, followed by
shared theme roles and the bilingual UI/native boundary.

## MIDI controllers explored, detected and preset · 2026-11-17

The maintainer asked to try a DJ controller on Windows, control the mixer from it, learn ranges and buttons on any controller (including keyboards), and keep known controllers easy to set up. The unit at hand is a Pioneer DDJ-SB. See [MIDI](MIDI.md) and [ADR-037](DECISIONS.md).

**Found on the real unit (Windows 11, WinMM):** a 10-minute capture (27 419 messages, every control moved once) shows 14-bit faders, knobs and EQs (CC _n_ with _n_ + 0x20), relative jogs (`offset64`) and browse (`twosComplement`), buttons as Note On 0x7F then 0x00, SHIFT handled in hardware (+0x08 on pads), an FX knob repeated on three CCs and **both tempo faders moving by themselves** (deck 2 untouched: 152 messages in 160 s, wandering 8192–9024 of 16383). The previous code would have read every 14-bit control as two 7-bit ones, could not read jogs or browse, and would have changed tempo all the time. A published third-party map was wrong on the browse press (0x65 here, not 0x41).

**Built:**

- `crates/midi` (`curado-midi`): message parsing (notes, CCs, pitch bend), gesture detection with a noise baseline, 14-bit pairing, mirrors and encoder encodings, a noise gate, the preset format and the DDJ-SB preset (124 controls, 95 mapped). `bun run midi:probe` lists ports, explores one live with an optional log, or replays a log.
- `midi.rs`: learning binds a gesture with its detected kind; 14-bit, relative and pitch bend reading; jog scratch or bend by touch; toggles for sync, key lock, headphone cue and others; held release for roll, release FX and jog touch; preset applied on first connect with its `init` (the FILTER knob selects the Filter color FX); the remembered port reconnects; browse and LOAD reach the list through `midi:local`. Old bindings still read.
- **Settings → MIDI** (`MidiSettings.tsx`): recognised preset and restore, noise measurement, last control and the list of controls seen, learn by action, guided setup for DJ controllers and for keyboards or pads, mappings per device. Bindings are read on request instead of in the 20 Hz snapshot.

**Automatically tested on Windows 11 Pro 26200:**

- Replaying the DDJ-SB fixture (3 291 messages from the capture) finds faders as 14-bit with their LSB, jogs and browse with their encodings, buttons and pads one gesture each, the FX knob with its two mirrors, and never the noisy fader; every gesture in it is in the preset with the same kind, and verified. The gate passes under a fifth of the fixture's tempo noise.
- Every preset action validates in the engine or is MIDI's own; continuous values rest on their detents; every toggle has both states; bindings saved before this read as before. In TypeScript: labels, the learnable list, the guided lists, and a contract that every learnable kind exists in the engine or in `validate_target`.
- `bun run check` (137 tests), `bun run core:check`, `bun run build`, `cargo fmt --all -- --check`, `cargo test --workspace --locked` (77 + 142 + 15 + 3 passed, 7 ignored) and `cargo clippy --workspace --all-targets --locked -- -D warnings` passed. `bun run format:check` fails only on `docs/CONTROLS.md`, `docs/QUALITY.md` and this file, as before.

**Not tried:** nothing has been played from the controller. Not seen on screen, by preference: the new Settings → MIDI. Untested on hardware: jog feel and its scale (720 steps a turn is assumed), tempo direction (may need `invert`), the gate while mixing, reconnecting after unplugging, and macOS or Linux. Deck 1 play, vinyl and key lock, SHIFT with the jog and some pads were not in the capture; their numbers come from the other deck (`"verified": false`).

**Packaging:** `bun run windows:release` built `target\release\bundle\nsis\curado_0.1.0_x64-setup.exe` (4.20 MiB, SHA-256 `43210ff8…fac62`, not signed). Not installed: this session runs inside an agent app that redirects an installer's writes; run it from Explorer.

**Next:** the maintainer opens the new build with the DDJ-SB plugged in and plays: faders, EQ, filter, tempo direction, jogs touched and not, pads in each mode, browse and LOAD, then unplugs and plugs it back. Then: record one full jog turn with the probe to set its scale; LED feedback (S7); soft takeover.

## Durable XML export and contrast on raised surfaces · 2026-11-16

The two suite steps for curado in the adoption plan: `nu9ve-fs` in the export, and the contrast gaps found on raised and selected surfaces and in state colors.

**Built:**

- `vendor/nu9ve-core.paths` adds `rust/nu9ve-json` and `rust/nu9ve-fs`, pinned at the same `c5be0f7`. `src-tauri` depends on `nu9ve-fs` by path; `vendor` is excluded from the Cargo workspace so fmt and clippy never touch the copy. `Cargo.lock` only gains the two crates: every dependency they pin was already there ([ADR-035](DECISIONS.md)).
- `rekordbox_xml.rs` writes the XML with `nu9ve_fs::atomic_write` (full sync, `F_FULLFSYNC` on macOS). A failure before the rename says the previous XML is unchanged; a failed folder sync after it says the new file is in place but not confirmed.
- `palette()` checks muted, secondary, accent, danger and success text against the sheet, chrome, raised, hover and input surfaces. Danger and success are derived from their old hues; raised, hover and both selection tints get fainter only when text would drop under 7:1; deck B moves toward the text polarity only under 3:1 ([ADR-036](DECISIONS.md)). The Windows installer art and `palette.nsh` were regenerated.

**Automatically tested on macOS:**

- Before the change, over 5 styles × 2 modes × 3 contrasts × 11 vector bases: muted text on hover failed 110/330 (worst 3.25:1), accent text on raised 101/330 (3.68:1), muted on raised 84/330 (3.76:1), success 38/660 (3.46:1), danger 23/660 (3.61:1), text on accent-soft 10/330 (6.35:1), deck B on the sheet 5/330 (2.46:1), text on deck-b-soft 2/330 (6.81:1). After it, none fail.
- `theme.test.ts` now asserts those pairs over the full matrix (presets, vector bases, extremes, three modes, both OS appearances). The contract test in `devices.test.ts` requires the export's only write to be `nu9ve_fs::atomic_write` on the dialog's destination.
- `bun run check` (133 tests), `bun run core:check`, `bun run build`, `bun run installer:art --check`, `cargo fmt --all -- --check`, `cargo test --workspace` (231 passed, 11 ignored) and `cargo clippy --workspace --all-targets --locked -- -D warnings` passed. `bun run desktop:install` built the 15.14 MiB bundle, verified its ad hoc signature and installed it at `~/Applications/curado.app` (executable SHA-256 starts with `dc3f644d0856`); the app was closed and was not opened. The first `bun run check` of the session reported a second failure that did not come back in eight later runs; it was not identified.

**Limits:** with the default color, 70 of 1 290 tokens change; in dark curado, muted, secondary and accent text are lighter. Nobody looked at the result, by preference. The export was not tried against a real drive after the change, and the folder-sync failure path has no test that forces it. The stems manifest and job files still write directly (`stems.rs`).

**Next:** a visual pass of the new colors when the maintainer allows it; the core session records curado as the third `nu9ve-fs` user in `docs/adoption.md`; durable writes for stems arrive with `nu9ve-jobs`.

## Suite vectors and audio inventory · 2026-11-16

curado pins the suite theme, keyboard and interaction, macOS and Windows contracts and the theme vectors. The [Windows suite notes](SUITE-WINDOWS.md) link to the pinned copies. The TypeScript tests compare `accent` and `onAccent` for all 110 vectors in each of the five local styles and use all 11 vector bases in the existing contrast matrix. The previous white text on `#2f78d6` had 4.39:1 contrast. Pure black gives 4.78:1. The palette now chooses the better of pure black and white for both deck accents.

The audio modules, synthetic music probe, stems runner and overlapping utilities are inventoried with source paths and sizes. [Suite adoption plan](https://github.com/nu9ve/core-history/blob/29daad8/docs/suite-adoption.md#5-curado-audio-workers-y-otras-coincidencias)

- On macOS, `bun run check` passed 133 tests, including `bun test src/lib/theme.test.ts` (7). `bun run core:check`, `bash vendor/nu9ve-core/scripts/sync-core.sh --strict`, `bun run build`, `bun run installer:art --check`, `cargo fmt --all -- --check`, `cargo test --workspace` (231 passed, 11 ignored) and `cargo clippy --workspace --all-targets -- -D warnings` passed.
- `bun run desktop:build` produced the 15.14 MiB macOS bundle and verified its ad hoc signature. `bun run desktop:install --no-build` installed and registered it at `~/Applications/curado.app`. The executable SHA-256 starts with `b484648417ea`. The app was left closed.
- `bun run format:check` still flags `docs/CONTROLS.md`, `docs/QUALITY.md` and this file. A broader palette audit found existing contrast gaps on raised and selected surfaces and in the secondary, danger and success colors. Comparing the other role colors depends on adopting the common palettes.
- Use the inventory to define shared audio fixtures and the process boundary before extracting engine or worker code. Hardware and visual checks remain pending.

## A Windows installer with curado's identity · 2026-11-11

The maintainer asked to review how curado installs on Windows and for an installer with its own look and voice, in the fewest steps, that could be the example for the other nu9ve apps. See [The Windows installer](INSTALLER.md) and [ADR-034](DECISIONS.md).

**Found while reviewing:**

- **Tauri's default installer force-closes a running app.** Its check calls Restart Manager's `RmShutdown` with `RmForceShutdown`, after one prompt with a window and with none in silent mode. The silent install of 2026-11-06 would have ended a playing curado. The installer now only waits for the user, and a silent run stops with exit code 2.
- **"Uninstall" on the same version installed the app again** in the default flow. It now removes it and ends.
- The default installer was five pages in formal Spanish or English, with no word on where the library lives or that music is not touched, and published by "curado".
- **Stale claims in the docs:** [Setup](SETUP.md) said Windows and Linux had "CI configuration" (there is no workflow), and both READMEs called `desktop:install` "the installer" although it is macOS only.

**Built:**

- `src-tauri/windows/installer.nsi`: Tauri's NSIS template (tauri-cli 2.12.4) with curado's pages. Welcome, progress and finish: two clicks to install or update. The welcome page states what, where, your music and permissions; the folder can change there. Spanish, or English on an English system.
- `src-tauri/windows/installer-kit.nsh`: the theme and three behaviours as app-agnostic macros (system colors in high contrast, never ending a running app, `/DEMO`).
- `scripts/installer-art.ts`: sidebar and header bitmaps, `palette.nsh` and Jersey 15 as TrueType, all from `palette(DEFAULT_THEME)`, `dither.ts`, `LOGO_CELLS` and Fontsource. The nu9ve signature is the one image not generated.
- `scripts/installer-check.ts` (compiles the template in seconds), `scripts/windows-release.ts` (`bun run windows:release`) and `scripts/installer.test.ts`.
- Publisher `nu9ve` and homepage; Windows bundles NSIS only; the five font families' OFL texts in `licenses/fonts`.

**Automatically tested on Windows 11 Pro 26200:**

- `bun run check` passed (132 tests, 12 new for the installer), `bun run build`, and `bun run installer:check`: makensis 3.13 compiles the rendered template with no warning beyond one the upstream template already has.
- `bun run windows:release` built `curado_0.1.0_x64-setup.exe`: 4.11 MiB, SHA-256 `8dad2397…f035ee`, **not signed**.
- That installer run as `/S /DEMO` exited 0 and left the uninstall entry, the install folder and the shortcuts as they were. curado was not running.
- `cargo fmt --all -- --check`, `cargo test --workspace --locked` (72 and 142, 7 ignored) and `cargo clippy --workspace --all-targets --locked -- -D warnings` passed; no Rust changed. `bun run format:check` still fails only on `docs/CONTROLS.md`, `docs/QUALITY.md` and this file, as before this session.

**Not tried:**

- **Any page on screen.** Layout, Jersey 15, the dark buttons, the block progress bar and the art beside the text have not been seen; the bitmaps were only checked as images. Visual checks wait for the maintainer's word.
- A real install, an update over the installed 0.1.0, the same-version page, the folder picker, uninstalling with and without the library, and the prompt with curado open with its exit code 2.
- High contrast, 125 % to 200 % scaling, Narrator, Windows 10 and signing.
- The migration of the remembered install folder from `HKCU\Software\curado` to `HKCU\Software\nu9ve`, which the installed 0.1.0 on this machine will exercise.

**Installation not done:** the installer was built, not run to install, because this session runs inside an agent app that redirects an installer's writes. `target\release\bundle\msi` still holds the MSI of 2026-11-06; Windows no longer builds one.

**Next:** the maintainer runs `target\release\bundle\nsis\curado_0.1.0_x64-setup.exe /DEMO` and looks at the pages; then a real update over 0.1.0 from Explorer, with curado open once to see it wait.

## Stems on Windows with Demucs on PyTorch · 2026-11-06

The maintainer asked for stems on Windows. See [curado on Windows](WINDOWS.md#stems-on-windows) and [ADR-033](DECISIONS.md).

**Found by running the real path, in order:**

- **The worker hung before loading the model**, only when started by curado. `py-spy dump` showed the main thread inside numpy's extension import. The thread that watches for curado to quit was blocked reading standard input, a synchronous pipe, and a DLL's C runtime asking Windows about that same handle waited behind it. On Windows the worker now waits on curado's process handle (`--parent`), which also covers a venv's launcher `python.exe`.
- **`torchaudio.load` needs torchcodec** since torchaudio 2.9. The input is always curado's own float WAV, so the worker reads it with numpy.
- **The model went to `~\.cache\torch`.** `TORCH_HOME` now points at curado's cache.
- **Python would open a console window** from the GUI app; it starts with `CREATE_NO_WINDOW`.
- Added `scripts/setup-separation.ps1` and `scripts/requirements-separation-windows.txt`, and the stems settings name the script for the platform.

**Real engine on Windows 11, CPU, through `separate` (`CURADO_TEST_PYTHON=… cargo test -p curado --lib real_stems real_cancel -- --ignored`):** an 8 s signal into four 8 s stems of 2.8 MB WAV in 49 s and 59 s, each including the 80 MB model download into a fresh cache; only the source's folder left. **New `real_cancel`:** a 60 s signal cancelled 2 s into separating ended in 14 ms, with no worker process left and the job folder gone, so ending the venv launcher ends the interpreter too. The setup script, run into a test folder, installed the pinned versions and curado's probe found Demucs 4.0.1.

**Not tried:** a real track, its time and memory on this CPU, a separation started from the app's interface, the setup script into the real `%APPDATA%`, and CUDA. Stems stay WAV on Windows.

**Verification:** `bun run check` passed (120 tests), `bun run build`, `cargo fmt --all -- --check`, `cargo test --workspace --locked` (72 and 142, 7 ignored that need real data or an engine) and `cargo clippy --workspace --all-targets --locked -- -D warnings`.

**Installation blocked:** curado was open, so the new installer (`bun tauri build`, NSIS SHA-256 `a2fe68b9…`) was built and not run. Close curado, run `target\release\bundle\nsis\curado_0.1.0_x64-setup.exe` from Explorer, then `scripts\setup-separation.ps1` from your own terminal.

## No output at launch, and Alt on Windows · 2026-11-06

The maintainer opened the installed app on Windows, ran **sesión de prueba**, and nothing loaded onto the decks. See [ADR-033](DECISIONS.md).

- **Cause:** this machine had no audio output. `Get-PnpDevice -Class AudioEndpoint` listed only Headphones (Senary Audio) as `Unknown`, nothing in the jack, and no speakers; `IMMDeviceEnumerator::GetDefaultAudioEndpoint` returned `E_NOTFOUND`. curado started without an engine, by design, but said only "Motor de audio no disponible", decoded a whole track before refusing it, and needed **Configuración → Audio** after plugging something in.
- **Fixed:** with no engine at all, `curado-output-watch` tries the default output every 2 s and starts the engine when one appears. It never replaces a running engine, and checks that under the decode gate, so a device lost during a set stays a manual recovery. Loading refuses before decoding. Every "no engine" error now says what to do, and the footer says **sin salida de audio**.
- **Alt on Windows and Linux:** badges, the keyboard map and its guide say `Alt` and `Ctrl` where macOS says `⌥`, `⌃` and Option. Found on the way: the footer hints passed `bindingLabel` straight to `map`, which would have handed it the index as its new second argument; TypeScript caught it.
- **The first installation was virtualized.** The process ran from `%LOCALAPPDATA%\Packages\Claude_pzs8sxrjxfjjc\LocalCache\Local\curado`: the Claude desktop app is an MSIX package, and Windows redirected the silent installer's writes into it. [curado on Windows](WINDOWS.md) now says to install by hand.

**Automatically tested on Windows:** `bun run check` passed (120 tests, one new for Windows labels), `bun run build`, `cargo fmt --all -- --check`, `cargo test --workspace --locked` (72 and 142, 6 ignored) and `cargo clippy --workspace --all-targets --locked -- -D warnings`. The output watch has no automated test: it needs a system with no output and then one.

**Not tried:** the engine starting once headphones are plugged in, any sound on this machine, and the new labels on screen.

**Installation blocked:** curado was open (process 11464), so the new installer (`bun tauri build`, NSIS SHA-256 `a7b089fa…`) was built and not run. Close curado and run `target\release\bundle\nsis\curado_0.1.0_x64-setup.exe` from Explorer.

## First Windows build · 2026-11-06

The maintainer asked to install curado on Windows and find what was missing. See [curado on Windows](WINDOWS.md) and [ADR-033](DECISIONS.md).

**Machine:** Windows 11 Pro 26200, x64; Rust 1.99.1 `x86_64-pc-windows-msvc`, Visual Studio Build Tools 2022 17.14 with Windows SDK 10.0.26100, WebView2 156. Installed for this through winget: Bun 1.4.4 and LLVM 23.1.5. The Build Tools' own LLVM folder had no `libclang.dll`.

**What was missing:**

- **Checkout:** Git for Windows' `core.autocrlf=true` gave CRLF files and Prettier failed on all of them. `.gitattributes` now pins LF. The repository had no Prettier config, and the code follows single quotes and width 100, so `.prettierrc.json` records that.
- **Tests:** four `stems` and `tracking` tests would not compile, driving `#!/bin/sh` stand-ins through `PermissionsExt`; they are Unix only now. A rekordbox location test used a Unix path that Windows correctly reads as drive `a:`; it checks `C:/` syntax on Windows instead.
- **Native adapters that returned nothing:** free space (`/bin/df`) and a drive's id (`diskutil`, `/Volumes` only). On Windows the room check for stems always passed and a drive under a new letter could not heal by id. Both now go through kernel32 with `windows-sys` 0.61.2, already in the lockfile. Stems also find a venv's `Scripts\python.exe`.

**Automatically tested on Windows:** `bun run check` passed (119 tests), `bun run build`, `cargo fmt --all -- --check`, `cargo test --workspace --locked` (72 in `curado`, 142 in `curado-audio`, 6 ignored that need real data) and `cargo clippy --workspace --all-targets --locked -- -D warnings`. New Windows tests: drive roots from letters, keeping the letter's spelling, refusing `C:`, UNC and relative paths; the system drive's serial; free space in the temp folder. Signalsmith's C++ and bindgen build with MSVC and LLVM 23.

**`bun run format:check`:** passes on every file except `docs/CONTROLS.md`, `docs/QUALITY.md` and this file, which had drifted before this session (table alignment, list numbers). They were left as they were.

**Packaging:** `bun tauri build` produced `curado_0.1.0_x64-setup.exe` (NSIS, 4.08 MiB, SHA-256 `a566fd50…`) and `curado_0.1.0_x64_en-US.msi` (5.64 MiB). The NSIS template installs per user to `%LOCALAPPDATA%\curado` and runs the app only from its finish page, which silent mode skips.

**Installation:** curado was not running, so the NSIS installer ran with `/S`, installed `%LOCALAPPDATA%\curado\curado.exe` (SHA-256 `8cb166e0…`; it differs from `target\release\curado.exe` in 3 bytes, the bundle type Tauri writes into each package), registered curado 0.1.0 under the user's uninstall key and added a Start menu shortcut. It was not launched.

**Not tried on Windows:** launching, any sound, WASAPI devices, MIDI, Alt combinations in WebView2, a rekordbox USB, the web explorer, display scaling and stems with PyTorch Demucs. The callback allocation audit passes here for Rust allocations; its hook for C++ allocations (Signalsmith) is macOS only. Keyboard labels still show `⌥` and "Option" where Windows says Alt. The list is in [curado on Windows](WINDOWS.md#what-is-still-unverified).

**Next:** the maintainer opens the installed app and runs **sesión de prueba**; then the Windows list above, starting with WASAPI devices and Alt combinations.

## A library of pieces, relink and stems · 2026-10-31

See [ADR-032](DECISIONS.md) and [Controls](CONTROLS.md). Done: phases 1 to 3 of the plan the maintainer agreed to. Later by design: nüün and stems live on a deck.

**Automatically tested:** migration keeping rows, playlists, cues and id sequence, and refusing a newer library; no repeated files, loops or stems; loops of loops; tags in one spelling; collections and banks; moved files coming back with their loops; same-named other content refused; two copies and no fingerprint left for choosing; a drive under another mount healing; offline told from lost; duplicates listed; bad, short, misnamed and NaN results leaving nothing behind; a failure halfway rolled back; loud sets turned down together; cancel, crash and dead-process cleanup; making room only among unmarked stems; only listed files removable; recovery after a crash.

**On a copy of the real library:** migration of 303 tracks and 2 playlists in 34 ms with counts and relations intact, listed in 4 ms.

**Real engine, Demucs MLX 1.6.1:** an 8 s synthetic signal through the whole path in 3.4 s, 4 FLACs of 0.8 to 1.1 MB, and only the source's folder left. This caught the worker aborting at exit, a daemon read of its input holding a lock, which is fixed.

**Through the real interface with a stand-in engine (`check:input`):** filters, tagging, marking, saved searches, asking for stems, lost files, quick select, chosen pad, banks, their keys, saving loops and panel fit.

**Not tried:** a separation of a real full track and its memory and time, stems played in the app, a real moved folder or drive in the app, and the first model download. `scripts/setup-separation.sh` has not been run. The maintainer's library migrates on the next launch; it runs in one transaction, and was tested on a copy.

Verification: `bun run check` passed (119 tests), `bun run build`, `cargo fmt --all -- --check`, `cargo test --workspace` (231 tests, 10 more ignored that need real data), `cargo clippy --workspace --all-targets -- -D warnings` and `bun run check:input` passed. Pictures remade with `bun run docs:pictures`.

**Installation:** curado was closed, so `bun run desktop:install` built, verified, installed and registered the app without launching it, SHA-256 `7b23abb4…`.

**Disk:** this Mac's startup disk had about 1 GB free during this work, which matters here: the room check refuses a separation there, as it should, so the stems folder has to be on a disk with space. A job needs about 1.7 GB free for five minutes of audio, of which about 250 MB stays.

**Not production ready:** see the release gates in [Quality](QUALITY.md). Signing, three-OS CI, a two-hour stress test and hardware validation remain.

## Stutter, Recycler and three-way camera control · 2026-10-31

See [ADR-031](DECISIONS.md) and [Controls](CONTROLS.md).

**Automatically tested:** Stutter repeats a slice with silence between hits and takes a new one on time; Recycler plays only past audio from recent history, out of order and sometimes backward, with no jump at slice changes; both pass the input when off and stay inside the allocation audit. Surface moves, nearness from the pinch's start, a face's target and depth, separate sources, and points placed in the picture.

**With invented camera frames through the real interface (`check:input`):** `TODO` asking the helper for both; each hand on its channel; a far face idle; nearer and farther moving the filter; the face following the active side and moving to the master; three at once; a hand on Stutter keeping its unit; the face's chosen effect; everything released on losing sight; new buttons fitting.

**Measured:** `fx_budget`, off a real-time thread, 256 frames: Stutter on three units 5.6 % median, 8.2 % p99; Recycler 5.6 % and 6.7 %; two decks without effects 5.5 %. One run of all reverbs read a 141 % worst block while the machine was busy, against 36 % for a heavier setup in the same run, so that reading says more about scheduling, but it should be repeated on a quiet machine.

**Not tried:** a real camera with `TODO`, Swift's two requests running together beyond compiling, how either effect sounds, and CPU use. Denon's Recycler was not found described, so this one may differ from it.

Verification: `bun run check` passed (114 tests), `bun run build`, `cargo fmt --all -- --check`, `cargo test --workspace` (199 tests, 8 more ignored that need real data), `cargo clippy --workspace --all-targets -- -D warnings` and `bun run check:input` passed. Pictures remade with `bun run docs:pictures`.

**Installation:** curado was closed, so `bun run desktop:install` built, verified, installed and registered the app without launching it, SHA-256 `96e2e9be…`.

**Next:** [small open items](ROADMAP.md) and the hardware list in [Quality](QUALITY.md).

## Loop cues, Trigger FX, mixer keys and keys in color · 2026-10-31

See [ADR-030](DECISIONS.md) and [Controls](CONTROLS.md).

- **Third row of pad modes:** **LOOP CUE** and **TRIGGER FX**, taking space from the pads' height. PAD FX, which was hidden behind a second press of RELEASE FX, is gone.
- **Mixer under Option,** with badges while it is held and a list in the keyboard tab.
- **Key chips in color** with the difference to the other deck, ready to press.
- **Found on the way:** a pad could lose its pointer capture during a drag in the check, so held effects, rolls and Release FX now hear the release on the window.

**Automatically tested:** loop cues saved with and without a loop, not entering it, calling it, plain saves over it, decks only; trigger borrow, give-back and latch; every Option target unique and accepted by the engine, and arrow meanings; on all 576 key pairs, both differences landing on the same wheel number; output key with tempo; color contrast with dark text.

**With real input events in headless Chrome (`check:input`):** Option showing and hiding badges, chords on both decks, arrows returning to the list, **LOOP CUE** on empty and saved pads, a Trigger FX held, dragged up and released without any other action, pads fitting their deck, the key chips and the difference button. Stand-in engine, so no audio.

**Not tried:** the installed app, pressure on a trackpad, how a track sounds when transposed five to seven semitones, and loop cues in rekordbox itself.

Verification: `bun run check` passed (107 tests), `bun run build`, `cargo fmt --all -- --check`, `cargo test --workspace` (196 tests, 8 more ignored that need real data), `cargo clippy --workspace --all-targets -- -D warnings` and `bun run check:input` passed. Pictures remade with `bun run docs:pictures`.

**Installation:** curado was closed, so `bun run desktop:install` built, verified, installed and registered the app without launching it, SHA-256 `bac8d433…`.

## List keys fixed and sorting by column · 2026-10-31

The maintainer reported that the arrows only scrolled the list and tracks could not be loaded from the keyboard, and asked to sort by column. See [ADR-029](DECISIONS.md).

- **The bug came from the previous session's keyboard change.** Browsers turn on `:focus-visible` for whatever has focus at the first key pressed. A clicked row then counted as a control reached with the keyboard, so it kept the arrows, which only scrolled natively. Reproduced in headless Chrome before the fix: selection stayed put and nothing loaded. The same flaw would have given arrows to a clicked knob in the real app, which the earlier check missed because Chrome left no focus on it.
- **Sorting:** every column in the library and drive tables, shared and kept between launches.
- **Also fixed:** the arrows walked tracks hidden by a search.

**Automatically tested:** sort directions, returning, unknown values last, natural order of keys, stored values checked, and key ownership.

**With real input events in headless Chrome (`check:input`):** arrows and Shift + arrows after clicking a row, a knob holding focus taking no arrows, sorting up, down and back, **#** in the player, arrows and loading following the sorted order, and headers keeping their look by computed style.

**Not tried:** the installed app, its WebKit, a real USB table in this order, and how the headers look in each style. Sorting on a 2,800-track USB is not measured.

Verification: `bun run check` passed (92 tests), `bun run build`, `cargo fmt --all -- --check`, `cargo test --workspace` (195 tests, 8 more ignored that need real data), `cargo clippy --workspace --all-targets -- -D warnings` and `bun run check:input` passed.

**Installation:** curado was closed, so `bun run desktop:install` built, verified, installed and registered the app without launching it, SHA-256 `18671534…`.

## Keyboard during drags, auto loop and a new README · 2026-10-31

The maintainer reported that keys stopped responding during a drag or while something was selected, and asked for auto loops and better documentation. See [ADR-029](DECISIONS.md).

- **Keyboard:** pressing a knob or slider left it holding focus, and the key handler ignored everything then. Now only a text field keeps every key, and a control reached with Tab keeps Space, Enter and arrows.
- **Auto loop:** a native `autoLoop` action, `B` and `N`, a strip above each deck and lengths from 1/4 to 32. A new length on a playing loop keeps its start, including from the beat loop pads.
- **Layout:** the load section hid deck 2's IN and half of OUT, in the build the maintainer had been using. It now ends above that row, and the brand and USB slots moved to make room for the strip.
- **Documentation:** both READMEs rewritten, stale statements removed such as the old key table, "no headphone cue", 20 Hz playheads and unmeasured key. New pictures replace the old mix and settings ones, and `docs/assets/mixer.png` and `docs/curado-mix.png` remain, unreferenced.

**Automatically tested:** auto loop start, exit and new start, resizing from the same start with the read head staying inside, choosing a length before a loop, decks only, key ownership, modifiers during a drag, and old layouts gaining the keys where free.

**With real input events in headless Chrome, against the real interface and a stand-in engine (`check:input`):** `F` while turning a knob, Shift + `J` during a drag, Shift + 1 still saving, three keys during a crossfade, keys and Space after letting go, arrows not moving the knob just touched, typing staying in a field and a press giving the keyboard back, arrows on a knob reached with focus-visible, `B`, `N` and length buttons, the strips overlapping nothing, and every console control on top at its center.

**Not tried:** the app's own WebKit, whose `:focus-visible` could differ from Chrome's on a clicked menu; the installed app; audio during a resize, which only has automated checks; and how many keys a real keyboard takes at once. Pictures show invented tracks and a stand-in engine, and the Metal one is still the older scene.

Verification: `bun run check` passed (87 tests), `bun run build`, `cargo fmt --all -- --check`, `cargo test --workspace` (195 tests, 8 more ignored that need real data), `cargo clippy --workspace --all-targets -- -D warnings` and `bun run check:input` passed.

**Installation:** curado was closed this time, so `bun run desktop:install` built, verified, installed and registered the app without launching it, SHA-256 `d6968084…`. This includes the covers, haptics and overlay whose installation was blocked earlier.

**Next:** try these in the app's WebKit, then the hardware list in [Quality](QUALITY.md).

## Covers, haptics and camera over the XY · 2026-10-31

The maintainer asked for covers in the track lists, haptics by kind of control with finer movement under pressure, and a third camera state inside the XY surfaces. See [ADR-028](DECISIONS.md) and [Controls](CONTROLS.md).

- **Covers:** lists, device tables, the player and the jog display show the track's cover, or a dithered pattern from its id. A rekordbox picture comes first, then one embedded in the file.
- **Haptics:** knobs, sliders, dials, Beat FX steps, the XY grid and platters tap by the kind of passage, with a **toques** switch.
- **Pressure:** a harder press moves knobs and sliders up to 4× more finely, and multiplies with Shift.
- **Camera:** **XY** shows each side of the picture faintly inside its surface, and each hand now owns its half of the view.
- **A test flaw fixed:** two decode tests shared one temporary file and could fail each other. It predates this work and showed up as a flaky run.

**Automatically tested:** the artwork table and id lookup, choosing the larger picture, a path outside the drive or not an image being refused, the path kept and forgotten across imports, an embedded picture read from a tagged MP3, damaged and coverless files, cover cache order, what each passage feels like, the pressure factor, each hand's half, and the overlay's placement against the point it drives.

**Real USB, read only:** of 2,800 exported tracks, 1,131 name a picture, 1,120 of those files exist, and all 1,120 are JPEG. Reading them took under 6 seconds in all.

**Not tried:** taps and pressure on a Force Touch trackpad, including whether WKWebView delivers `webkitForce`; the overlay with a real camera, where its stretched picture may or may not feel natural; and how any of this looks. By the standing preference no visual review was done, so the jog display's cover, the new **toques** button and the art in device rows are checked in code only.

Verification: `bun run check` passed (84 tests), `bun run build`, `cargo fmt --all -- --check`, `cargo test --workspace` (192 tests, 8 more ignored that need real data) and `cargo clippy --workspace --all-targets -- -D warnings` passed. The macOS `.app` built, links AppKit and passed ad hoc signature verification.

**Installation blocked:** curado was open, so the installed copy was left alone and its audio untouched. It is still the previous build (`ec455cd…`). To update once it is closed, run `bun run desktop:install --no-build`.

**Next:** feel the taps and decide their strength and density, try pressure and the overlay on real hardware, then the earlier hardware list in [Quality](QUALITY.md).

## Press fix, layout review and camera tracking · 2026-10-30

The maintainer reported controls jumping when pressed, needing a second click. Positions used `transform`, which the press style and key feedback replace. They now use `translate`; with a press applied to each of the 167 console buttons in a preview, none moved. Dial names no longer collide, labels stay in capitals under the gothic style, and SYNC and MASTER no longer touch.

Added optional hand and face tracking for the XY surfaces, in a helper process. See [ADR-027](DECISIONS.md) and [Controls](CONTROLS.md).

**Automatically tested:** with a stand-in process, a stop ends it at once, a dead one restarts, a denied one does not, a new start replaces the old, preview requests arrive. Gesture thresholds, mirroring, smoothing and release. **In a preview with simulated frames:** no action without a pinch, moves while pinching, neutral after losing sight, stop on blur, start on focus, stop on off, and the preview image goes when paused.

**Not tried:** a real camera, permission prompt, Vision's accuracy or CPU cost, and whether pinch and leaning in feel usable. Swift only compiled.

Verification: `bun run check` passed (77 tests), `bun run build`, `cargo fmt --all -- --check`, `cargo test --workspace` (187 tests, 7 more ignored that need real data) and `cargo clippy --workspace --all-targets -- -D warnings` passed. The macOS `.app` built with the camera usage statement in its `Info.plist`, passed ad hoc signature verification and was installed and registered without launching; executable SHA-256 `ec455cd71fb7ea456cc6e0bf4d71b68e01599b00b4cacf3fc5121e04bf817d19`. Next: the maintainer should turn on MANOS and say whether it responds and how the camera light behaves when switching apps.

## Keyboard scheme, Release FX, X-Pad, Touch Preview and panels · 2026-10-30

Every **cabina** control with a key shows it on a badge, and the keyboard was redone by hand and modifier. The rest of the console gained Release FX, X-Pad with an FX bank, Touch Preview on a new cue bus, sections on the overview, and panels above it: samples, two XY surfaces and connections. See [ADR-026](DECISIONS.md) and [Controls](CONTROLS.md).

**Checked in a browser preview with a simulated engine:** layout, badges, and each key sends the right action, including list movement, loading and toggles.

**Automatically tested, not listened to:** every Release FX, the cue bus on 4 channels with the fader closed, preview routing on 2 and 4 channels, the global toggle, the allocator audit over all of it.

**Not tried:** a real 4-channel interface, audio of any Release FX, touch on a real screen. Phrases are unvalidated: the USB has no rekordbox phrases in 400 files checked. Keys do not follow the pad mode. Face and hand tracking do not exist.

Verification: `bun run check` passed (70 tests), `bun run build`, `cargo fmt --all -- --check`, `cargo test --workspace` (181 tests, 7 more ignored that need real data) and `cargo clippy --workspace --all-targets -- -D warnings` passed. The macOS `.app` built, passed ad hoc signature verification and was installed and registered without launching; executable SHA-256 `06ff23a3cde558a4361dc408df978296e3db6697814bb1bbe75251a8f8aed21b`. Next: the maintainer should learn the keyboard in real use and say what feels wrong, then try Release FX by ear.

## Console as an RX3, measured key, tempo maps and damaged files · 2026-10-30

The maintainer authorized reviewing the screen, and rejected the console as not resembling the real RX3. **cabina** was rebuilt from the official hardware diagram, with control positions measured from it and platters always present. See [ADR-024, ADR-025](DECISIONS.md) and [Controls](CONTROLS.md).

**Checked in a browser preview with a simulated engine and data, at 1000×700 to 1906×1075:** the console fits with no page scroll, no clipped controls; dragging the platter's top sends scratch actions, its edge and a scroll gesture send bends. That proves layout and messages. It is not the real app, real audio or a real jog feel.

**New and automatically tested, not listened to:** Slip Roll, Pitch, Spiral, Helix and Vinyl Brake, for the hardware's 14 Beat FX; delete cue, crossfader curve, KEY SHIFT, KEYBOARD and PAD FX pads; cues at 0:00; slip, reverse, Beat FX on/off and roll on MIDI, not tried on a controller; the new controls in the classic view; a 60 Hz position stream, IPC cost not measured; beat maps from rekordbox and on request, which sync follows within 15 ms in a synthetic test.

**Measured on the maintainer's USB, read only, 986 tracks against rekordbox:**

| Measure                               | Before | After |
| ------------------------------------- | ------ | ----- |
| Tracks given a key                    | 25 %   | 100 % |
| Key exact, tracks not used for tuning | 31 %   | 41 %  |
| Key a fifth away                      | 26 %   | 15 %  |
| Exact at confidence ≥ 0.3             |        | 54 %  |
| Same tempo as rekordbox               | 58 %   | 58 %  |
| Phase within 50 ms, same tempo        | 67 %   | 67 %  |
| Half a beat off, same tempo           | 11 %   | 11 %  |

Key and phase are agreement, not truth, and this USB's keys may come from other tools. **Tempo and phase did not improve:** five alternatives were tried and none held up on tracks not used for tuning, so nothing changed there except a **½ beat** button. Of the rest, about 28 % of tempos are off by a small ratio, mostly at low confidence. rekordbox has no variable grid on any of 989 tracks here, so its import path has only synthetic tests. curado's own detector fired on 27 % even when tightened, so it runs only on request and its accuracy is unknown.

**Damaged files:** 1,500 mutations each of real WAV, FLAC and MP3, 60 of whole M4A files, 300 of `export.pdb` and 20,000 of analysis files: no crash, and the slowest decode took under a second. AIFF was not really exercised, since cut copies do not open and its files were too large to mutate whole; other formats and longer runs remain. Time limit, panic containment and skipping damaged frames are in.

Limits: no listening, real jog or hardware test. Release FX, X-Pad, Touch Preview, phrase display, memory cues in the transport, mic, AUX, booth and headphones do not exist, and their controls are dimmed. The console fits by scaling, so its text is small on small windows. Sync on a moving tempo has only synthetic evidence.

Verification: `bun run check` passed (57 tests), `bun run build`, `cargo fmt --all -- --check`, `cargo test --workspace` (174 tests, 7 more ignored that need real data) and `cargo clippy --workspace --all-targets -- -D warnings` passed, including the allocator audit over every effect. The macOS `.app` built (14 MiB), passed ad hoc signature verification and was installed and registered without launching; executable SHA-256 `09373d8e5cfe04c633b38329e262e74230027834e08df03a9ebe732d7b4c4b9a`. `export.pdb` on the USB kept its date. Next: the maintainer should try **cabina** with real tracks: the platter above all, then each effect by ear. The rest is in [Roadmap](ROADMAP.md).

## Fixed mixing screen, channel effects and cleaner audio · 2026-10-30

The maintainer confirmed by ear that USB tracks play and control well, then asked for a better mixing layout and the RX3's missing functions, and approved the audio quality list. See [ADR-022, ADR-023](DECISIONS.md) and [Controls](CONTROLS.md).

**Layout (implemented, never seen on screen).** Mix is one fixed screen: console left, with a draggable divider and a collapsible side panel holding library, tools and keyboard; track information with tempo and key against the master; a source selector; a compact sidebar rail, on by default in Mix. Lists scroll inside themselves. No visual test was run, so proportions, overlaps, the rail near the window controls and small knobs may need adjusting.

**Functions (automatically tested, not listened to).** Six Sound Color FX per channel and nine Beat FX on independent CH 1, CH 2 and master units; trim; beat loop, beat jump and roll pad modes; loop 1/2X and 2X; slip; reverse; platter scratch and tempo bend; vinyl brake; tempo range; eight samples with a shared level; TAP; TAG TRACK; auto gain. These effects were not compared with an RX3, and their names describe intent rather than equivalence.

**Audio quality (measured, not listened to).**

| Measurement                                                 | Result                                       |
| ----------------------------------------------------------- | -------------------------------------------- |
| EQ, band killed, tone inside that band                      | under −35 dB, was shallow one-pole           |
| EQ flat through the crossovers                              | within ±0.1 dB, 30 Hz to 15 kHz              |
| EQ centered                                                 | sample-exact, attacks included               |
| LP/HP two octaves past cutoff                               | −42 to −54 dB, a 24 dB/octave slope          |
| Sinc at 0.97× on a 15 kHz tone                              | within ±0.2 dB, everything else under −70 dB |
| 20 kHz tone at 1.5× (it would fold to 18 kHz)               | under −60 dB                                 |
| Loudness of a full-scale 997 Hz tone at 44.1, 48 and 96 kHz | within 0.3 LU of the standard                |

**Callback cost on this Mac** (`fx_budget`, normal-priority thread at 48 kHz, 44.1 kHz files, ten voices sounding, three runs and repeats):

| Case                                   | Median | p99     |
| -------------------------------------- | ------ | ------- |
| No effects, 256 frames                 | 5.4 %  | 6.7 %   |
| Tempo moved (sinc), 256 frames         | 10 %   | 12 %    |
| Three reverbs, EQ, filters, 256 frames | 11 %   | 13–27 % |
| The same, 64 frames                    | 6.5 %  | 28–39 % |
| The same with key lock, 256 frames     | 11 %   | 13–25 % |

Single blocks reached 30–45 ms in some runs, in every case including no effects, at different moments, and not in other runs of the same case. That points to the OS preempting a normal-priority thread rather than to this work, but it was not proven on the real-time audio thread, so the maintainer should watch for dropouts.

Limits: the classic layout has no new controls; use **cabina**. MIDI Learn gained continuous controls only, so slip, reverse and Beat FX on/off have no MIDI toggle. Headphone cue, SOURCE, booth, Slip Roll, Pitch, Spiral and Helix do not exist. Effects keep no state between launches, except auto gain. A cue edited here keeps a cached color until its track loads again. Scratching responds to 60 Hz pointer events, with no hardware jog tried. Reverse has not been tried on real music.

Verification: `bun run check` passed (52 tests), `bun run build`, `cargo fmt --all -- --check`, `cargo test --workspace` (156 tests, 4 more ignored that need a real USB; `real_import` passes on this one) and `cargo clippy --workspace --all-targets -- -D warnings` passed, including the allocator audit, which now covers every effect and the new transport modes. The macOS `.app` built, passed ad hoc signature verification and was installed and registered without launching; executable SHA-256 `515e0503f7d72e67a4778b9d7313c3cda88d552ec748b92e9b60b2e33d57dc23`. `export.pdb` on the USB kept its date. Next: the maintainer should try the screen and rail, then listen to each effect, EQ kills, roll, slip, scratch and brake on real tracks, including with key lock. The rest of the priorities remain in [Roadmap](ROADMAP.md).

## Export to rekordbox.xml · 2026-10-30

**To rekordbox** in the library saves a `rekordbox.xml` with cues and loops set here, and grids and keys corrected by hand, plus curado's playlists, in a file the user chooses. See [ADR-021](DECISIONS.md) and [Controls](CONTROLS.md). **It has not been imported into rekordbox:** only the maintainer can confirm that it imports, matches tracks and does not disturb the rest.

Measured on the maintainer's USB, in an in-memory library with one cue added to 200 tracks and only reads on the drive: a valid file for `xmllint`, with counts, ids, playlist references, sizes and loop ends checked by a script against the disk, and every location resolving to an existing file, in 1.4 s. `export.pdb` kept its date.

**Finding originals is the main limit.** Of 2,802 USB tracks, searching `~/Music` and the other drive (144,018 entries, 4.9 s) found 77 with one file of the same name and size, 27 with several copies, 229 with the same name and another size, and 2,469 with no match. Most of this USB's originals are not on those two locations, so most edited USB tracks would keep their USB path, and rekordbox would see them as other tracks. Tracks edited from the local library do not have this problem.

Limits: behavior on import comes from third-party documentation. Percent-encoding of locations, classic key names (this USB's are Camelot and Open Key) and accented paths are unverified with rekordbox. A hot cue exactly at 0:00 cannot be exported, because zero still means unset. Comments, memory cues edited here and active loops do not exist or are not sent. Windows paths are written but unverified. No visual test: the button has not been seen on screen. Cached cue colors in the interface may stay until the track is loaded again.

Verification: `bun run check` passed (44 tests), `bun run build`, `cargo fmt --all -- --check`, `cargo test --workspace` (117 tests, 4 more ignored that need a real USB) and `cargo clippy --workspace --all-targets -- -D warnings` passed. The macOS `.app` built (14.04 MiB), passed ad hoc signature verification and was installed and registered without launching; executable SHA-256 `ab5a9a74947c21e174c1f098c68c12cf0641b71ead4c675f46cc6f28727649b3`. Next: the maintainer should back up rekordbox's library, export, and import one or two tracks with known cues into rekordbox; what happens there decides whether location encoding or field choices need changing.

## Connected drives and rekordbox USB · 2026-10-30

Connected drives now appear in the sidebar. A rekordbox USB lists its playlists, tracks load with rekordbox's grid, key and hot cues, and any drive can be browsed for audio. See [ADR-020](DECISIONS.md) and [Architecture](ARCHITECTURE.md). **Read only:** nothing is written to a device, and cues set here stay in curado.

Tested against the maintainer's real USB, a FAT32 stick also holding PDFs, games and an Engine DJ library:

| Measured on the real USB              | Result                                                 |
| ------------------------------------- | ------------------------------------------------------ |
| Library read                          | 2,800 tracks, 51 playlists, 3,782 entries in 14–17 ms  |
| Broken references                     | 0 playlist entries, 0 audio files, 0 analysis files    |
| Imported into a test database         | 2,780 grids, 2,771 keys, 157 hot cues, 7 of them loops |
| Key notations understood              | All, including Open Key (`8d`, `10m`)                  |
| Top-level folders shown when browsing | 4 with audio; PDFs, games and `PIONEER` hidden         |
| Imported tracks per load              | About 13 ms each from this USB, plus the decode        |

**Corrections to the previous sessions.** rekordbox's bar numbers are reliable: 120 of 135 of the maintainer's hot cues on its grid fall on its beat 1, or 89 %. Calling that numbering a weak reference was wrong. curado's bars also do better than the 58.5 % agreement figure suggested: 87 of 102 cues on our grid fall on our beat 1, or 85 %. On the 99 tracks with hot cues our tempo was within ±0.1 BPM on 88 %, against 69.5 % overall, and our grid was a median 3.7 ms from rekordbox's. These are 99 tracks the maintainer prepared, so they may be easier than the rest. Local analysis files do hold no cues, as stated: a bug in that earlier check was found and rechecked over 6,000 files.

Also new: eight hot cues in the engine, which can be loops, with older saved cues preserved; colors, comments and memory-cue marks from rekordbox; a scan of drives every 2 s on its own worker; a load to a slot replacing any older one.

Limits: no visual, listening or hardware test; the sidebar, browser and pad colors have not been seen on screen, and the 8-pad layout in the classic deck may need adjusting. Memory cues are only marks. Variable-tempo grids keep one tempo. Playlists cannot be queued or used for sample pads yet. A USB with only OneLibrary shows as plain files. The USB files were only read: `export.pdb` kept its modification date through all of this. Mount detection on Windows and Linux is written but unverified. rekordbox has not been shown a USB touched by curado, because curado does not write to one.

Verification: `bun run check` passed (42 tests), `bun run build`, `cargo fmt --all -- --check`, `cargo test --workspace` (104 tests, 3 more ignored that need a real USB and pass on this one) and `cargo clippy --workspace --all-targets -- -D warnings` passed. The macOS `.app` built (13.90 MiB), passed ad hoc signature verification and was installed and registered without launching; executable SHA-256 `741cae941dc7ae4a8d4657ec7c45d1b083fd4e86f785de2e6eacdc8367031619`. Next: the maintainer should open the USB in curado, load tracks from a playlist, check cues against rekordbox and try unplugging during playback. Then decide between `rekordbox.xml` export, which is what lets cues set here reach rekordbox, and DSP quality.

## Long tracks and real-time key lock · 2026-10-30

Long tracks now load and key lock works in real time; see [ADR-019](DECISIONS.md) and [Architecture](ARCHITECTURE.md).

**Long tracks, in RAM rather than streaming.** The 96 MiB per-track cap became 2 GiB, about 90 minutes at 48 kHz, under a 3 GiB limit shared by all live clips. Streaming was planned, but measurements did not justify it: 0.15 % of the maintainer's 31,477 tracks exceed an hour, and a real 60-minute MP3 decoded and analyzed in 5.1 s. Allocation failures are now errors instead of aborts. A newer load for a slot cancels the older one within a packet (0.1 ms in the probe), and imports release the decode gate per file.

A 60-minute MP3 at 44.1 kHz, 192 kbps, end to end in a release build: 1,211 MiB of PCM, peak process memory 1,495 MiB, 200 seeks across the track on both decks, a loop near the end and key lock on A, with no clipping and a slowest callback of 1,441 µs against 5,333 µs. The probe is not a real audio thread or a listening test.

**Key lock, in the callback rather than prepared.** Tempo and key now apply in the block they arrive, so sync no longer waits about 3 s or keeps the old rate meanwhile, and a moving tempo fader is followed. Up to 384 MiB of source and prepared clips and the `curado-tuning` worker are gone.

| Measured on tones and synthetic kicks                     | Result                                              |
| --------------------------------------------------------- | --------------------------------------------------- |
| Key lock at 0.8–1.25× on 440 Hz; a 44.1 kHz file at 1.06× | Within 0.5 Hz, applied in the same block            |
| Key lock at +6 % from 55 Hz to 3.5 kHz                    | 0 cents                                             |
| Transposing, 440 Hz and up                                | Sharp by 5 cents or less                            |
| Transposing, 110–220 Hz                                   | Sharp by up to 15–20 cents                          |
| Transposing, pure 55 Hz tone                              | Sharp by up to 41 cents, 73 at −12 semitones        |
| Kick energy, first 5 ms, under key lock at ±6 %           | −0.14 to −0.42 dB                                   |
| Hot cue onto a kick with key lock, first 5 ms             | Within 1.5 dB                                       |
| Attack timing against position                            | −0.5 ms at 0.94×, −0.9 ms at 1.06×, −2.5 ms at 1.2× |
| Sample steps entering, leaving, looping and pausing       | Within 3× a 55 Hz tone's own slope                  |

Callback cost, offline, 256 frames at 48 kHz, 60 s: six sources with FX and no key lock measured P50 44 µs, P99 58–105 µs, max 135–254 µs, the same as before. With both decks key-locked and looping every second, six interleaved runs measured P50 177 µs and P99 750 µs. Five peaked at about 1.5 ms; one reached 5,465 µs, over the budget, and did not recur. The probe is not a real-time thread, but that outlier is unexplained. Peaks come from starting a voice, about 1 ms each. On this Mac two simultaneous starts fit buffers of about 128 frames or more; 64 frames could overrun. Not a hardware measurement.

**A crash found and fixed.** The echo could compute a read position equal to the buffer length from `f32` rounding, panicking inside the callback. The new key-lock tests hit it at 0.8×; it predates this work and could have closed the app during a set.

Limits: no listening test of key lock, which is the main unknown, and transposition of bass notes may be audible. Files over about 90 minutes are refused with an explanation, and 7 tracks in this library exceed that. Loading a very long track takes seconds, with only the existing loading state to show for it. Hour-long waveforms in the UI have not been seen, and their tiles take about 70 MiB per deck by calculation. Import has no progress or cancel yet. Corrupt-file and decode time limits remain pending. Linux and Windows behavior of the C++ allocation audit, which uses a macOS hook, is unverified. x86 denormals inside Signalsmith are unreviewed; Apple Silicon has no such penalty.

Verification: `bun run check` passed (36 tests), `bun run build`, `cargo fmt --all -- --check`, `cargo test --workspace` (86 tests) and `cargo clippy --workspace --all-targets -- -D warnings` passed, including the allocator audit, which now covers C++ with key lock, transposition, loops, cues, pause and a load over pitched audio, and proves its hook fires. The macOS `.app` built (13.55 MiB), passed ad hoc signature verification and was installed and registered without launching; executable SHA-256 `1d7044df9fbe421d306c0963ecee1e482db6d032ffbebdff5f82bb2ea0d31094`. **No listening, visual, playback-device or hardware test was performed.** Next: the maintainer should try a long track, move the tempo with key lock on, sync two decks and transpose bass-heavy music; then decide between DSP quality and rekordbox import.

## Whole-track beat analysis · 2026-10-30

A new analysis in `beat.rs` replaces the 90-second estimate; see [Architecture](ARCHITECTURE.md) and [ADR-018](DECISIONS.md). It measures onsets in three bands, finds tempo over the whole track by epoch folding, places the grid 1 ms before the real attack, and adds bars and first-sound detection. Waveforms show bars, the grid editor has **compás aquí**, and an unsaved cue now starts at the first sound. Estimates from the old analysis update when a track loads; manual corrections stay.

`bun run music:eval` is a new benchmark against the grids rekordbox stored locally. Thresholds were tuned on one hash-split set of 740 tracks; these results come from the other 731, run once at the end ([results](grid-benchmark-2026-10-30.json)):

| Agreement with rekordbox                 | Before       | After          |
| ---------------------------------------- | ------------ | -------------- |
| BPM within ±0.02                         | 14.1 %       | 61.0 %         |
| BPM within ±0.1                          | 24.9 %       | 69.5 %         |
| BPM within ±0.5                          | 44.0 %       | 76.7 %         |
| Half or double tempo                     | 6.8 %        | 6.1 %          |
| Other ratio (3:2, 4:3)                   | 10.1 %       | 2.3 %          |
| Other wrong tempo                        | 35.2 %       | 10.7 %         |
| No BPM                                   | 3.8 %        | 4.1 %          |
| Phase within 5 ms, tempo within ±0.1     | 4.4 %        | 40.4 %         |
| Phase within 20 ms, tempo within ±0.1    | 30.8 %       | 63.6 %         |
| Phase within 50 ms, tempo within ±0.1    | 66.5 %       | 77.2 %         |
| Median phase difference                  | +19.6 ms     | −1.8 ms        |
| Grid drift over a track, 90th percentile | 179.6 ms     | 32.2 ms        |
| Same bar start                           | 57.3 %       | 58.5 %         |
| Analysis time, median / maximum          | 112 / 261 ms | 261 / 3,439 ms |

Phase rows compare different populations (182 and 508 tracks), because far more tracks now have the right tempo. Confidence is now useful: tracks under 10 % had the right tempo 41 % of the time, and 87–95 % from 35 % up.

Limits, as measured:

- **Phase:** about 23 % of right-tempo tracks still differ from rekordbox by over 50 ms, many by a half or quarter beat, even at high confidence (80 % within 50 ms from 35 % up). Nothing here shows which grid is right. Measuring bass rise cannot settle it, because this method picks the strongest rise by design.
- **Bars:** agreement barely changed, and raising the weight of backbeat energy lowered it. Bars are display-only and sync still works per beat. A later check against real hot cues found them better than this figure suggests; see the section above.
- **Half and double:** still 6.1 %. Rules follow this library's rekordbox convention, so drum and bass can read at half tempo. ×2 fixes it.
- **Scope:** one constant grid per track. Most tracks in the benchmark are MP3; WAV and FLAC samples are small and no M4A or AIFF track was compared. Key now uses the whole track, but its accuracy remains unmeasured on real music.

**Correction to the earlier audit:** it treated the 25 ms of MP3 encoder delay as an error to trim. Measured against stored grids, trimming moves ours about 25 ms away from rekordbox's, whose lines sit at the attack on the untrimmed timeline, so decoding keeps it. That also avoided migrating saved cues, and rekordbox positions should import without a time shift. That conclusion rests on MP3; other formats need checking when import is built.

Verification: `bun run check` passed (36 tests), `bun run build`, `cargo fmt --all -- --check`, `cargo test --workspace` (77 tests) and `cargo clippy --workspace --all-targets -- -D warnings` passed. The macOS `.app` built (13.57 MiB), passed ad hoc signature verification and was installed and registered without launching; executable SHA-256 `f97e7b549104b44f0812b343d84b0197b2cf124d37a1576b7e5fd946984a6998`. **No listening, visual or hardware test was performed**; the bar lines and editor have not been seen on screen. Next: the maintainer should load tracks and check that grids land on kicks, especially where confidence is high; a rekordbox XML export would give real cues to test bars and import against.

## Clean transport and limiter · 2026-10-30

An audit requested by the maintainer measured the engine with synthetic audio of known timing and with 200 tracks of their local library against the beat grids rekordbox had stored, read-only and without opening `master.db`. This session fixes what it found in transport and output; analysis and DSP findings remain open below. See [ADR-017](DECISIONS.md) and [Architecture](ARCHITECTURE.md).

Implemented: a second read voice crossfades loop boundaries, jumps, pause and PCM swaps; cues and play pre-roll 3 ms so their target sounds at exact unity gain; SET CUE, IN, OUT and beat loops use the nearest beat; quantize never moves a saved cue on recall; sync takes the short way to the master's beat; nudge works on a synced deck; a paused follower keeps its position; a synced Q cue lands on the master beat including its pre-roll. A stereo-linked 1.5 ms look-ahead limiter with 4× true-peak detection replaces the ±0.98 clamp at a −1 dBTP ceiling. A **LIM** lamp in both mix layouts shows the reduction, with limited frames and hard clipping in Settings. Master and crossfader smoothing now derive from the sample rate.

| Measurement                                     | Before                | After                       |
| ----------------------------------------------- | --------------------- | --------------------------- |
| Largest sample step, looping sustained 55 Hz    | 0.589                 | 0.007 (ordinary fade slope) |
| Hot cue from pause on a kick, first 2 / 2–5 ms  | −17.7 / −5.3 dB       | −0.0 / −0.0 dB              |
| Hot cue while playing on a kick, first 2 ms     | −6.8 dB               | −0.0 dB                     |
| Two 0 dBFS decks, LOW +6 dB on both             | 4.4 % samples clipped | 0 clipped, peak 0.891       |
| Worst spur, 55 Hz sine ×3 over / 220 Hz ×3 over | −11.1 / −10.5 dBc     | −29.1 / −60.1 dBc           |
| Sync with the follower 50 ms from aligned       | moved −450 ms         | moved +50 ms                |
| +20 ms nudge on a synced follower               | no effect             | +20 ms                      |
| SET CUE pressed 5 ms before the beat at 10 s    | stored 9.5 s          | stored 10 s                 |
| Off-grid cue at 10.3 s recalled with Q on       | jumped to 10 s        | plays 10.3 s                |

The first two rows use perfect grids. Periodic synthetic loops hide the click even without a fade, so the loop result needs real material. Costs: 3 ms between a cue or play command and its target, plus a constant 1.6 ms of limiter latency at 48 kHz. Interleaved runs of `render_probe` on the same host, 8 each: previous engine P50 ≈37.7 µs, P99 54–95 µs, max 144–237 µs; this engine P50 ≈44 µs, P99 61–110 µs, max 109–731 µs, against 5,333 µs. Two earlier runs of this engine, taken right after compiling, showed max 24.9 and 40.2 ms; they did not recur in the 16 interleaved runs, and the cause is unknown like the historical outlier below. Not a hardware measurement.

Open findings from the audit:

- **Analysis and decoding offsets:** resolved or corrected in the section above.
- **Capacity:** the 96 MiB cap rejects 25–32 % of that library.
- **DSP:** a 44.1 kHz file on a 48 kHz output loses 3.4 dB at 15 kHz with an image at −11.6 dBc. LOW kill reaches only −11.7 dB at 60 Hz. LP/HP are 6 dB/octave.
- **Sync:** key lock keeps the follower at its old rate for about 3 s on a four-minute track, and phase has no continuous correction.
- **Cues:** an unsaved cue is still indistinguishable from one saved at 0:00, which needs the cue data model planned with rekordbox import.

Verification: `bun run check` passed (35 tests), `bun run build`, `cargo fmt --all -- --check`, `cargo test --workspace` (66 tests) and `cargo clippy --workspace --all-targets -- -D warnings` passed, including the allocator audit over loop fades, pause fades, PCM replacement and panic. The macOS `.app` built (13.58 MiB), passed ad hoc signature verification and was installed and registered without launching; executable SHA-256 `a26f7675237906a7006fabc759ebc0b1e2c6cff729a9c6256361918ba323ce09`. **No listening, visual, playback-device or hardware test was performed.** Next: the maintainer should listen to loops on real tracks, hot cues, pause and a hot mix for pumping, and check the LIM lamp in both layouts.

## Integrated console controls · 2026-10-29

Maintainer screenshots showed that the separate controls still occupied space below the console even though the deck chassis had room under the pads. Per-deck curado LP/HP/echo, beat division and musical controls now sit inside their respective decks below the pads; linked A/B transport is in deck A and the shared sample bank is in deck B. The console's keyboard map and full mixer are collapsed but remain accessible. Actions, engine and unavailable hardware controls are unchanged. The beatgrid editor and dynamic status messages may increase the console's height; fit and small-window scrolling remain in place.

Verification: `bun run check` passed (30 tests), `bun run build`, `cargo fmt --all -- --check`, `cargo test --workspace` (44 tests) and `cargo clippy --workspace --all-targets -- -D warnings` passed. The macOS `.app` built (13.56 MiB), passed ad hoc signature verification, and was installed and registered without launching; executable SHA-256 `d711da1190293e38c575fc55434ce7888d8797e2e4c270a42fd393e11a18dcbd`. No new visual, pointer, playback or accessibility verification was performed. Next: inspect both decks with loaded tracks, beatgrid editing, samples, themes and small windows with explicit visual-test authorization; effects and hardware functionality remain in [Mixer views](MIXER-VIEWS.md).

## Console side controls · 2026-10-29

The maintainer's screenshot of the fitted console showed unused space on both sides. Wide sheets now place per-deck curado LP/HP/echo and beat division, musical controls, linked A/B transport and the existing sample bank beside the console; narrower sheets reflow these controls below it. The full curado mixer remains expandable and the keyboard map remains below. These controls use the existing native action contract; hardware FX placeholders remain unavailable and no DSP was changed.

Verification: `bun run check` passed (30 tests), `bun run build`, `cargo fmt --all -- --check`, `cargo test --workspace` (44 tests) and `cargo clippy --workspace --all-targets -- -D warnings` passed. The macOS `.app` built (13.56 MiB), passed ad hoc signature verification and was installed and registered without launching; executable SHA-256 `4801371e323da1550c1f10c2e9caf50ca74d3b4f8b698e32fa6bae65b99d0e5c`. No new visual, pointer, playback or accessibility verification was performed. Next: inspect wide and narrow layouts, scaling and live control behavior with explicit visual-test authorization; preserve the separate audio backlog in [Mixer views](MIXER-VIEWS.md).

## Console viewport fitting · 2026-10-29

Maintainer-supplied screenshots showed the console extending beyond the initial viewport and its decks stretching into empty space. The hardware surface now keeps fixed proportions, fits the available sheet width and initial height with resize observation, puts pads directly below the jogs, and corrects the master meter height. The scale is capped at 120% and floored at 65%; smaller available spaces retain scrolling. Existing audio actions and pending controls are unchanged.

Verification: `bun run check` passed (30 tests, including fit and small-window fallback), `bun run build`, `cargo fmt --all -- --check`, `cargo test --workspace` (44 tests) and `cargo clippy --workspace --all-targets -- -D warnings` passed. The macOS `.app` built (13.56 MiB) and its ad hoc signature verified. Installation was blocked because the installed curado was running; it was not interrupted. Close the installed app and run `bun run desktop:install --no-build` while this bundle remains current. The supplied images show the earlier layout; no visual, pointer, playback or accessibility verification of this change was performed. Next: verify fitting and interactive controls in windowed and fullscreen sizes with explicit visual-test authorization, including small windows and accessibility scaling.

## RX3-inspired console refinement · 2026-10-29

The alternate console now has a dedicated dark hardware-like surface with a central waveform display, load buttons, vertical mixer channels, side jogs, transport, eight pads per deck and reference FX/headphone controls. Existing controls dispatch the same native actions; unavailable controls are dimmed and explicitly labelled coming soon, without audio actions. Only three hot cues work on each deck; the jog toggles playback, CUE invokes hot cue 1, and MASTER TEMPO uses curado's key lock. Original curado filters, echo, beat divisions and musical controls remain in an expandable section. The surface is CSS-drawn, not a photograph or exact RX3 replica. See [Mixer views](MIXER-VIEWS.md) for the capabilities and dedicated DSP backlog.

Verification: `bun run check` passed (28 tests, including unavailable control labeling), `bun run build`, `cargo fmt --all -- --check`, `cargo test --workspace` (44 tests) and `cargo clippy --workspace --all-targets -- -D warnings` passed. The macOS `.app` built (13.56 MiB), passed ad hoc signature verification, and was installed and registered without launching; executable SHA-256 `13b26cd94119b055959c8e567a2e2c42618caa9a4f453dbc3aa4b7aae6c28bbc`. No visual, playback, listening or physical hardware comparison was performed. Next: with explicit authorization, inspect layout accuracy, scrolling, readability, keyboard/focus and theme behavior, then iterate; implement effects and monitoring in a separate audio session.

## Reactive Metal scenes · 2026-10-29

The macOS Metal helper now has seven scenes: the earlier terrain, orbit, tunnel and ribbons plus a faceted gateway with particles, circular waveform/spectrum and depth-tested low-poly spectral city. A native panel controls scene, glow, sensitivity, speed and color. H hides/restores the panel and toolbar, F toggles native fullscreen, R resets the camera; dragging the visual moves it with a spring return. Preferences are temporary. Glow affects the screen-shader scenes, not terrain or city.

The audio callback captures at most one requested, preallocated 2,048-sample mono master window; a worker computes a Hann-windowed FFT and smooths 24 logarithmic bins before sending them to the helper. No callback allocation, locking or FFT. Captures stop when the helper closes; minimizing skips drawing but not capture. This is approximate visualization, not a calibrated meter: resolution is 23.4 Hz at 48 kHz and 46.9 Hz at 96 kHz, low bins can overlap, stereo anti-phase can cancel in mono and updates can be slower than 20 Hz. Web audio remains outside the engine.

Verification: 27 TypeScript and 44 Rust tests passed, including synthetic 100 Hz/1 kHz/8 kHz FFT, capture cancellation and callback allocator coverage with capture enabled. `bun run build`, cargo formatting and clippy passed. Swift typechecked; all three Metal pipelines compiled on the local GPU without launching the app. The ARM64 `.app` built (13.54 MiB), passed ad hoc signature verification and was installed and registered without launching; executable SHA-256 `449a67e5e36e804731d96a156259002f0275b3aa0ad83918973bf1d73543403f`. A six-source offline CPU probe at 48 kHz/256 frames with capture requested every 10 blocks measured P50 34.62 µs, P95 36.33 µs, P99 39.00 µs, max 98.92 µs against 5,333 µs; zero clipping. A separate no-capture run measured P99 43.92 µs, max 215.12 µs. Host scheduling and run variation prevent attributing the difference to capture; neither run validates hardware output or GPU performance. Next: with explicit visual-test authorization, inspect all scenes, controls, fullscreen, camera, spectrum response and GPU load on real playback; test accessibility and additional sample rates.

## Alternate console view · 2026-10-29

Mix now has a persisted **curado / cabina** selector. The console arranges the existing two decks around a central waveform screen and mixer, with hardware-inspired jogs, pads and faders; user theme and accent still apply. The same components and native actions handle both layouts, and switching does not change session mode. A narrow viewport scrolls horizontally. This is an initial RX3-inspired surface, not an exact equipment layout; the platter still toggles playback, and FX, headphone routing and jog behavior are unchanged. [Mixer views](MIXER-VIEWS.md) records the dedicated audio and hardware backlog.

Verification: `bun run check` passed (27 tests, including layout storage fallback), `bun run build`, `cargo fmt --all -- --check`, `cargo test --workspace` (42 tests) and `cargo clippy --workspace --all-targets -- -D warnings` passed. The macOS `.app` built (13.51 MiB), its ad hoc signature verified, and `desktop:install --no-build` installed and registered it without launching; executable SHA-256 `c5e03d8538a7c025b38e42b1d43eb5684268985b5217529eac27a11804a8531e`. No visual, listening or hardware review was performed. Next: inspect both layouts, scrolling, themes, accessibility and switching during playback with explicit visual-test authorization; use that feedback to refine proportions and equipment-specific arrangement.

## Mixer console research · 2026-10-29

[Mixer views](MIXER-VIEWS.md) records the current two-deck architecture, a proposed themed 2D console with depth, and gaps relative to the RX3, DJM-750MK2, DJM-A9 and CDJ-3000X. Four sample slots are not four mixer channels; independent headphone cue, continuous jog and full hardware effects remain absent. No layout or DSP was implemented, and no visual, listening or hardware test was performed. Next: choose the first console direction and supported control set, then prototype using existing actions without changing engine ownership; retain streaming and the native position clock as structural priorities.

Verification: `bun run check` passed (26 tests), `bun run build`, `cargo fmt --all -- --check`, `cargo test --workspace` (42 tests), `cargo clippy --workspace --all-targets -- -D warnings` and formatting checks for the edited documents passed. This documentation-only session did not rebuild or install the app.

## Metal visual variations · 2026-10-29

The separate macOS Metal window now offers terrain, orbit, tunnel and ribbons, with a native selector and a glow slider for the three new scenes. The palette follows the user accent. RMS and the 64-sample scope animate the scenes; no FFT or frequency bands were added. Selection and glow reset when the window closes; the integrated canvas is unchanged. The shader uses bounded procedural effects, not a bloom post-process, and retains the separate worker and 30 FPS cap.

Verification: Swift typecheck passed; Metal compiled all shader functions and both render pipelines on the local GPU without opening the app. `bun run check` passed (26 tests), `bun run build`, `cargo fmt --all -- --check`, `cargo test --workspace` (42 tests) and `cargo clippy --workspace --all-targets -- -D warnings` passed. The ARM64 `.app` built (13.51 MiB) and its ad hoc signature verified. Installation was blocked because the installed app was running; it was not stopped or updated. No visual, listening or performance review was performed. Next: close the running app and run `bun run desktop:install --no-build` while this bundle is current; with explicit authorization, inspect all scenes, resizing, accessibility and GPU load with real playback. Consider persistent preferences and true spectral analysis only as separate work.

## Localization in progress · 2026-10-29

The frontend has an explicit Spanish/English selector in Appearance, with Spanish as the fallback and a versioned localStorage preference. The selected language updates document `lang` and the subscribed UI without restarting audio. Main navigation, library, decks, settings, appearance, keyboard labels and action help have initial English translations; the option is explicitly marked in progress. Native errors, menus, visual window title, some dynamic strings and complete coverage/a11y review remain. The audio settings description now reflects sync and beat echo. No new dependency or native permission was added.

Browser preview on macOS: language changed immediately and persisted across reload; empty player and mix in English and the pixel/light appearance were inspected. Native ARM64 `.app` built, ad hoc signature verified and installed in `~/Applications/curado.app`; the installer found no running installed instance. An explicitly authorized native review loaded the local demo and captured mix in gothic (picture since replaced) and the [Metal viewer](assets/visual-metal.jpg), and switched the native settings to English. Settings preview (picture since replaced) is a browser capture. Visual inspection is not a listening test. Native UI automation later timed out while preparing another theme, so a complete cross-view, bilingual and multi-theme visual review remains pending.

Verification: `bun run check` passed (26 tests), `bun run build`, `cargo fmt --all -- --check`, `cargo test --workspace` (42 tests) and `cargo clippy --workspace --all-targets -- -D warnings` passed. Installed executable SHA-256 `7a500b9157e8ff1e71eee1e0626f6db15c15b564572156539c09d210cef1d206`. Next: translate and test native errors, menus and remaining dynamic strings; verify switching in the installed app and complete the screenshot set before removing the in-progress label.

The native review selected English and attempted a theme change before UI automation timed out; the final appearance preference could not be confirmed or restored. The review loaded the demo into the deck slots and did not start playback.

## Interface and localization review · 2026-10-29

The installed native app was opened for an explicitly authorized interface review. The accessibility tree exposed the player, a populated two-deck mix view, musical controls, samples, keyboard map and library; this is an interface inspection, not a listening or hardware test. The active session was left alone. No new README screenshots were captured: the visible library contains the user's tracks, and English localization is not yet implemented. Existing screenshots remain historical.

At this initial review, the UI embedded Spanish strings throughout React components, contextual help, keyboard labels and native errors, with no language preference. A complete English/Spanish implementation must cover dynamic and accessible text, native errors and menus as well as persistence and language switching, then be verified across the views. The outdated audio settings copy was corrected in the subsequent work above; full localization is still pending.

Verification for this documentation-only change: `bun run check` passed (24 tests), `bun run build`, `cargo fmt --all -- --check`, `cargo test --workspace` (42 tests), and `cargo clippy --workspace --all-targets -- -D warnings` passed. No application rebuild or installation was required. Next: implement and test localization before capturing a clean demo session in both languages and replacing the historical README image.

Updated **2026-10-26**, America/Hermosillo. Version **0.1.0**: local testing foundation with estimated BPM/key, editable beatgrid, sync/quantize, worker-prepared transposition and an integrated isolated web browser. The production matrix in QUALITY is incomplete.

## Resume here

1. Read this document, ARCHITECTURE, ROADMAP and [Sessions](SESSIONS.md). Installation starts in [Setup](SETUP.md).
2. **No Computer Use/visual app testing** without explicit authorization. An authorized 2026-10-25 review covered only curado-style web preview at 1100/1440 px, no audio/tracks. Loaded native decks and other styles remain unreviewed.
3. Always lowercase **curado**; exact initial color **#d66154**, style **curado**. Technical docs are English; [README.es.md](../README.es.md) is the Spanish welcome. App UI remains Spanish; maintainer communication stays Spanish.
4. The latest entry at the top of this document says what comes next. S1 (long tracks) is resolved in RAM with a global limit (ADR-019); the open priorities are in [Roadmap](ROADMAP.md) and the suite's row for curado.

## Documentation session · 2026-10-26

English technical docs and AGENTS, friendly English README and reciprocal Spanish README, user-supplied mixer development capture, nu9ve.xyz credit, linked agent-assisted setup/troubleshooting. No new screenshot capture, app launch, visual/audio test or native behavior change. Documentation-only sessions need not rebuild/reinstall an unchanged app; required automated checks still run.

[Licensing](LICENSING.md) recommends MIT for the maintainer's stated maximum freedom/commercial-fork preference and explains free downloads, donations and paid editions. **No project license applied.** Owner/year, explicit choice, contribution/brand/asset rules and full dependency notices/source obligations remain unresolved. Signalsmith MIT notices exist; Symphonia declares MPL-2.0; exact font notices/full locked-tree audit remain release work. No price/payment provider selected.

Verification: `bun run check` **24 TS tests /11,574 assertions**, `cargo test --workspace --locked` **42 Rust tests** (27 engine +15 app), `bun run build`, cargo fmt/clippy with -D warnings and documentation formatting/diff checks passed. A local link/image check passed **73 references across 16 Markdown files**. Format scripts now include README.es.md. No native rebuild/reinstall was needed; the installed binary below remains the latest app build.

## Integrated browser session · 2026-10-26

**radio / web** contains a native child WebView in main, initially fractos, replacing the external-window implementation below. Sidebar/topbar/footer stay local. React reserves bounds with ResizeObserver/resize/scroll. Settings/playlist dialogs hide it temporarily while audio continues. Leaving the view, entering mini, stopping or switching service closes it/stops web playback; returning opens a new session.

Capability uses **webviews: [main]**, not window selection (which would include children). Handler label validation, fixed URLs/exact-host policy, incognito and popup/download blocking remain. Tray/single-instance use Window rather than WebviewWindow, which no longer represents main with children. No generic JS WebView creation permission or local CSP change.

Resolved Tauri 2.12.5 enables `unstable` for `Window::add_child`, with no dependency/lockfile update (ADR-012). Audio stays outside native mixer, no script injection. Code/contracts only; actual layout/focus/cookies/login/playback unverified.

Evidence: `bun run check` **24 TS tests**; `cargo test --workspace --locked` **42 Rust** (27 engine +15 app); clippy -D warnings, formatting/diff checks passed. Frontend and ARM64 `.app` **13.48 MiB**, verified ad hoc signature, not notarized. Installed/registered `~/Applications/curado.app`; executable SHA-256 `6244aa4761012a314267bce70b140fc43bae827a5aeebdecbb8538d14c685182`. Not launched; Spotlight/Raycast launch/indexing unverified.

## Previous web-launcher session · 2026-10-26

Historical implementation, superseded by integrated browser above. Fixed fractos URL `https://www.fractos.app/es/radio`: public HTTP redirects to www/HTTPS and returns 200. Owner confirmed YouTube/SoundCloud iframes, no PCM/native mixing. Separate service windows reused/closed explicitly, preserving local decks/queue; native master/FX/sync/panic affected local audio only.

Fixed URLs/exact HTTPS hosts including widgets, incognito, popup/download blocking; explicit 26-command AppManifest/main-only ACL and handler label guard. CSP/core unchanged. **24 TS /41 Rust** (27 engine +14 app), clippy/format/diff/frontend/native build passed. ARM64 **13.44 MiB**, ad hoc verified. Installed/registered SHA-256 `0996a7b8750239d93a3c1114133c9be6130c0b51ace2f13d09f0d26279a7d178`, not launched.

HTTP 200/policy tests did not validate player/login/cookies on any real WebView. Popups/external auth blocked, session temporary. Next potential integration is iframe transport/volume protocol with fractos; native EQ/BPM/key/sync needs direct authorized sources/streaming.

## Musical session · 2026-10-26

Offline BPM/offset/major-minor key, library/deck letter/Camelot notation, editable BPM/offset/key/reanalysis. New imports analyze ≤90 s; older tracks analyze on load. Versioned per-ID settings preserve manual corrections without schema migration/original music edits.

Default Q; 1/2/4/8/16-beat loops align grid/avoid partial tails; seconds fallback without grid. Native master BPM/phase sync. SYNC+Q follower cues execute per sample at next beat and cancel on panic/linked pause/context changes. ±12-semitone pitch, key lock and one-shot tonic/relative key sync use Signalsmith Stretch 0.1.3 MIT worker-prepared PCM. Previous audio continues until ready, validated ticket/revision batches acknowledge application/rejection. HP and smoothed beat echo with preallocated 8 s delay per slot.

`desktop:install` default build/install to `~/Applications/curado.app`, `--no-build` reuses verified bundle, `--check` validates without installing. Identity/signature/hash, staged replacement/rollback and LaunchServices, without launch/forced quit. Indexing/launcher behavior remains distinct from registration.

### Evidence

- **22 TS tests** including 24 Camelot keys/transposition and installer rollback in a temporary directory.
- **38 Rust tests** (27 engine +11 app): 90/120/124/150 BPM clicks within ±0.1 BPM, offsets ±20 ms; major/minor triads across 12 roots; sync tempo/phase/loop/deferred cue/panic; 220→440 Hz transpose; key lock at 1.25×; stereo/frame count; stale tuning/retry/same-ID reload; HP/beat delay/SQLite/allocator new-command coverage.
- Frontend/ARM64 app/ad hoc signature passed. Wrapper/Stretch/Linear MIT notices bundled. C++/libclang build only; no callback C++/FFT/new permissions/CSP.
- Installed **13.31 MiB** app, executable `c1bd4b0d85e532f13b375f29a32f433c642509473a600bc899490de975f7cd68`, not launched. Superseded by browser build above.
- Offline six-source/FX probe: P50 **36.67 µs**, P95 **39.38 µs**, P99 **51.29 µs**, max **147.25 µs** against 5333.33 µs budget; zero clipping. Does not erase historical outlier or validate physical output.
- Synthetic music probe, 30 s/48 kHz: analysis **22.76 ms**, preparation at 1.25×/+2 semitones **457.12 ms**, estimated **119.943 BPM** for 120, 1,440,000 frames preserved, **23,040,000 PCM bytes** source+result. Not total RSS/DAC latency. See [musical probe](musical-probe-2026-10-26.json), `music:probe`.

Limits: no real-music/controller/listening verification. Heuristics do not detect variable tempo/downbeats/modulations; indicators not calibrated probabilities. No loop crossfade. Full-clip tuning can take seconds and add up to 192 MiB originals +192 MiB results beyond existing clips, without global budget. 96 MiB per-file cap remains. No long-track continuous timestretch/automatic recovery/complete production matrix.

## Implemented

| Area             | Scope                                                                                              |
| ---------------- | -------------------------------------------------------------------------------------------------- |
| Stack            | Bun/React/TS/Vite/Tauri 2; independent Rust engine                                                 |
| Playback         | CPAL/Symphonia, mono/stereo, two decks/four one-shots, seek/EOF                                    |
| Mixer            | Equal-power, master, basic EQ, LP/HP, beat echo, tempo/nudge/IN-OUT loops                          |
| Musical control  | Estimated BPM/key, editable grid, beat loops, native sync, real-time pitch/key lock                |
| Waveforms        | Decode-time offline 3-band 50 bins/s, schema-v3 BLOB/binary IPC, overview/detail 8 s               |
| Cues             | Three per track, shared atomics, SQLite autosave/restore                                           |
| Library          | Referenced files/folders, metadata/search/favorites/playlists; peak-free listings                  |
| Queue            | Rust worker, native advance/repeat off-one-all, 15 s prefetch, repeat-one seek; not gapless        |
| Modes            | Persisted player/mix, shared UI/keyboard/MIDI native policy                                        |
| Input            | Remappable physical keys/animated control-keycap-HUD, clickable keymap, MIDI Learn (EQ unity CC64) |
| UI               | Continuous chrome/elevated sheet, A-mixer-B console, platters/knobs/faders/dB LEDs                 |
| Views            | Full and always-on-top 460×132 mini with size restoration                                          |
| Appearance       | Five styles, light/dark/system, HSV/user accent, variants/type/texture/waveforms                   |
| Brand            | Lowercase name, shared pixel c-ring/axle SVG/UI/geometric icon                                     |
| OS               | Tray/menu, main close-to-hide when tray exists, manual output/buffer recovery                      |
| Data             | SQLite WAL v3, tested migrations v1→v2→v3, stable IDs/originals preserved                          |
| Help             | Fixed hover/focus footer, exact remaps/details/deck transport-routing diagnostics                  |
| Linked transport | One-command A+B play/pause/cue; atomic queue load+play, revisioned bounded prefetch failures       |
| Web              | Isolated internal service browser; independent audio, real player compatibility pending            |
| Setup            | Verified Mac local installer; linked agent/manual instructions; no auto-launch                     |

## Previous footer/A-B transport session

Reported B silence reproduced in code: old cue moved position but did not start a paused/ended slot. Regressions failed before fix. Jump+play now one command per slot without affecting the other. No device-sharing race was established: both decks already sum in renderer with independent positions/playback/gains.

Linked block-boundary actions tested with separate L/R signals at 44.1/48/96 kHz, running samples and 64-command bound. Queue load+play cannot partially accept one of two actions. Prefetch revision rejects old session outcomes; failed prefetch does not retry at 20 Hz (one final advance attempt, reset with new queue).

Footer uses exact actions/current remaps, generic label/title fallback; expansion reserves sheet height, help Escape does not panic, mini unchanged. Markup/code verification only, no visual/listening evidence. Five major deliveries remained open; later musical foundation completes neither streaming/session/recovery nor production gates.

### Evidence · 2026-10-26

- **20 TS tests**, 11,459 assertions: exact action/cue/remaps/diagnostics/mode/accessibility markup.
- **26 Rust tests** (16 engine +10 app): allocator with A/B+sample, linked cues/load+play/EOF/shared PCM/stale-failed prefetch.
- Clippy, format (including cargo fmt), diff passed. Frontend **329.87 KB JS /104.76 KB gzip**, **51.08 KB CSS**. No new dependencies/permissions.
- ARM64 app **13.10 MiB**, ad hoc/signature passed, no launch/notarization.
- Two offline runs in [render-probe-2026-10-26.json](render-probe-2026-10-26.json). After build: P50 **16.75 µs**, P95 **18.21 µs**, P99 **63.37 µs**, max **52,988.25 µs**, zero clipping. **Max exceeds 5333.33 µs callback budget.** Cause unknown, host not isolated, wall-time measurement. Not proof of physical dropouts or continuity. Scheduling/load/physical output measurements remain per QUALITY.

## Automated baseline · 2026-10-25

- **15 TS tests**, 4 files, 11,404 assertions: palette 5 styles ×10 colors ×modes/variants/chrome/sheet; v1→v2 theme, tokens/CSS, exact window permissions, keyboard mode, waveform binary, Bayer/logo.
- **19 Rust tests** (10 engine +9 app): allocator, 60 Hz/9 kHz bands and 50 bins/s at 44.1/48 kHz, v1→v3/backfill, prefetch/repeat-one, theme upgrade.
- Clippy/fmt/Prettier passed; frontend **318 KB JS /101 KB gzip**, **48 KB CSS**, ~120 KB woff2.
- ARM64 `.app` **13.09 MiB**, ad hoc `codesign --verify --deep --strict`; CFBundleName curado, stable identifier.
- Unchanged offline render probe: P50 **16.75 µs**, P95 **17.38 µs**, P99 **18.12 µs**, max **101.46 µs** /5333 µs, zero clipping. [Baseline probe](render-probe.json).

Unverified: alternate four styles/light mode, real waveform readability, mini behavior, 20 Hz WebView console performance, long real-file decode/analysis; three-OS CI configured without verified execution.

## User-visible compatibility notes

- Hot cue/CUE jumps **and plays** from pause/EOF; Shift saves without start, seek retains pause. Out-of-loop jumps disable loop. Default cues show 0:00.
- Existing DB upgrades to v3; old app versions reject newer schema. Make a consistent backup before rollback needs.
- Pre-v3 tracks have flat waveform until first deck load fills it.
- App name is `curado.app`; quit old instance before opening updated one. Old `Curado Visuals.app` helper cache can be removed manually.

## Important limits

- Tracks load fully into RAM: about 90 minutes per track and 3 GiB in total, including prefetch.
- Linear playback interpolation and basic EQ; transposition can sit sharp on very low notes.
- UI position/detail/platters at 20 Hz, 50 ms steps (S2).
- MIDI feedback not mirrored in UI (S7); manual MIDI connect, no Clock/relative encoders/LEDs/physical controller verification.
- One stereo output, no independent headphone cue, ASIO/JACK/native PipeWire.
- Manual device recovery, no media keys/Now Playing/MPRIS/SMTC/video/plugins.
- Remote browser audio outside engine; compatibility/login/layout pending.
- `color-mix()`/container units require Safari 16+ WebKit.

## Implementation lessons

Waveform analysis fits the decode cleaning/copy pass without extra PCM retention, useful for streaming. Peak-free library listings avoid large IPC payloads. Repainting/resizing canvas on every snapshot dominated UI cost; static drawing plus transformed overlays removes that work. Web Animations give per-key feedback without React renders/reflow. These implementation gains do not remove the measured scheduling outlier or missing hardware evidence.
