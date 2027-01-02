# Technical decisions

## ADR-079 · Say when there is a newer version, and nothing else — accepted (2027-01-02)

Adopt [nu9ve-updates-v1](../vendor/nu9ve-core/contracts/nu9ve-updates-v1.md) with the pinned `nu9ve-updates` crate. curado reads the public releases of `nu9ve/curado` at launch and when its window comes back to the front, once a day at most. The request carries no version, account, machine or language. [updates.rs](../src-tauri/src/updates.rs) runs it on its own thread, away from the audio and the interface. A failure is silent unless the person asked. The state is `updates.json` beside the library.

The notice opens the fixed [releases page](https://github.com/nu9ve/curado/releases). It never downloads or installs. Downloading counts as «Después», so a version left uninstalled is mentioned again in three days. A notice that comes by itself waits until no deck plays, because it moves the layout. Once shown it stays. A development run never asks alone.

The installed Windows package has four figures and its manifest is named with them, while the app calls itself by three. Windows compares the version in the package's folder name; without it, curado would announce the version already installed. That path is tested with names, not yet on a PC.

This adds rustls 0.23.46 with `ring` and `rustls-native-certs` 0.8.5, the versions the core pins. They use the system's trust roots. Rejected: fetching from the interface, which would open the CSP, and Tauri's updater, which installs.

## ADR-078 · Set a damaged library aside and restore the last daily copy — accepted (2027-01-02)

Until 0.3.0, a library SQLite could not read returned an error from Tauri's setup and curado ended as a crash on every launch, with nothing on screen. [store.rs](../src-tauri/src/store.rs) now runs `PRAGMA quick_check` before opening. Only what SQLite reports as corrupt or as another kind of file counts as damage. The file and its journal move to `damaged-<time>/`, never deleted, and the newest copy that passes the same check takes their place. Without one, the library starts empty. The window says which of the two happened.

One compact copy per day used goes to `backups/` with `VACUUM INTO`, on a worker, after launch. Three days are kept. An empty library is not copied, so clearing one cannot rotate the good copies out. An older schema is copied once before its migration. Every other failure (a newer schema, permissions, no space) leaves the files alone and shows a native dialog before exiting. SQLite needs room for its journal to open even a current library, so a completely full disk ends in that dialog.

Rejected: salvaging rows from a damaged file, which can bring back wrong references, and a restore command, since the copies are plain SQLite files. The daily copies hold paths and settings, like the library, and stay on the machine.

## ADR-077 · Split key-lock pre-roll across the dry handoff — accepted (2027-01-02)

Keep the window, hop, tuning and simultaneous transport changes of ADR-074. Spread the three initial spectral updates across two 128-frame renders when the outgoing voice already has the requested pitch. Retain the previous dry audio for 128 more frames before fading. Bound the extra displacement to 1 ms. Keep the complete pre-roll on explicit jumps. Reuse the existing voices, stack scratch and worker-primed FFT. No new allocation, lock, thread or driver setting is needed. Limiting, denormal handling and bypass rules stay in place.

A 2,048-frame window with a 456-frame hop passed the isolated key-lock tones. In a mixture of 220 and 330 Hz it lost about 26 dB at one of the original frequencies in a 400 ms projection at ±6%. Applying it to transposition also pushed the 55 Hz error to 194.60 cents. Keep the 4,096-frame window. Check the longer handoff for audible phase cancellation and attacks on real material. The [timing comparison](AUDIO-TIMING.md#key-lock-at-128-frames) measures internal deadlines with offscreen Metal. Hardware acceptance remains open.

## ADR-076 · Bound viewer work during layout changes — accepted (2027-01-01)

Refine ADR-075. Let Metal own intermediate geometry once ready. Keep one drawable size during movement, allow interruptions, and honor system reduced motion. Trade temporary detail for a lower allocation rate. Prefer dropping a visual submission when two are outstanding. Reduce resolution and settled frame rate for short periods or active pitch work. Leave audio quality, device settings and command timing alone.

Distribute the capture stores across rendered samples and keep publication at the end of a complete window. Keep the [visual analyzer](../crates/audio-engine/src/visual.rs) on the consumer side. An occluded renderer cannot keep the worker active indefinitely. The silent [load comparison](AUDIO-TIMING.md#viewer-under-load) covers the DSP path and concurrent offscreen Metal work. Measure the live compositor separately.

## ADR-075 · One viewer in the main window — accepted (2027-01-01)

Supersede the separate window and helper packaging in ADR-006. Link the AppKit and MetalKit adapter into the signed player alongside MediaPlayer. Keep the camera helper independent. A click-through subview follows the content area, header or Mini over the same WKWebView. This keeps input and transport in the shared UI, avoids extracting an executable and reuses the device and pipelines. The cost is sharing the app process with GPU submission and managing occlusion explicitly. Check geometry on real displays and audio deadlines under GPU load before release.

Use existing master telemetry for the portable fallback. The [native surface](ARCHITECTURE.md#integrated-viewer) adds a fixed-size mailbox and a visual onset envelope on the independent worker. The audio callback, tempo estimates and queue semantics stay unchanged. Reserve `Esc` for the existing emergency mute and defer to custom key mappings.

## ADR-074 · Reduce simultaneous key-lock work with a 19 ms hop — accepted (2027-01-01)

Revise the eight-hop setting from ADR-063. Keep the 4,096-frame window at 48 kHz, half-window warm-up, pitch look-ahead, sample clock and crossfades. At 48 kHz use 912 frames between spectral updates instead of 512. Scale with the output rate. Both decks still respond immediately. No worker handoff, rate staggering, buffer override or quality switch based on device settings.

Shorter warm-up weakened synthetic attacks. A 20 ms interval lowered the initial cost but increased measured transposition error at 110 Hz to 22.06 cents. The selected interval measured 21.16 against the original 20.26. At 55 Hz the worst measured transposition improved from 73.41 to 60.53 cents. Keep this tradeoff visible and verify by ear. The larger hop can also change how quickly later adjustments are heard.

For prepared parts on a pitch voice, exploit linearity by summing before resampling. Keep a bounded stack buffer and reuse one kernel at matching rates. The direct playback path, limiter, denormal handling and existing allocation and reclamation rules are unchanged. [Small-buffer evidence](AUDIO-TIMING.md#small-buffer-optimization) includes the remaining 128-frame misses. Revisit the interval after real-device tests or if attacks or sustained material suffer.

## ADR-073 · Identify local Mac candidates separately from downloads — accepted (2027-01-01)

Keep the app version numeric in Bun, Tauri and the Rust package. The MSIX packager adds the Windows revision. On Apple Silicon, stamp a local candidate number in `CuradoCandidate` before signing. Refuse to release a marked bundle. A dirty checkout, including untracked source files, cannot supply a build commit. Record the base revision separately from the optional clean build commit.

The [local disk](INSTALLER.md#local-mac-candidate) has its own SHA-256, lockfile hashes and a manifest after read-only verification. A different signature or rebuild produces a different artifact. Repeat distribution checks against the final hash. Keep publication, Developer ID signing and notarization separate from candidate testing.

## ADR-072 · Import rekordbox XML as metadata for registered tracks — accepted (2027-01-01)

Extend ADR-021 with the reverse path. Use `quick-xml` 0.42.0, already locked via plist, as a direct dependency for bounded streaming parsing of a locally selected UTF-8 document. The native dialog and confirmation own the file choice. Locations are lookup keys only. Unknown paths never become library entries. Match the exact registered path and check sizes when available. Keep device libraries read-only.

Use a single transaction to populate empty cue sets, simple 4/4 grids and new named playlists. A pending edit, live reference, manual or previously imported grid, or a tempo map takes precedence over incoming data for the affected field. Preserve skipped entries and surface counts. Multiple tempo sections and nested playlist folders need a separate design. [Interchange checks](QUALITY.md#stems-and-rekordbox) still require an external rekordbox collection and physical player.

## ADR-071 · Mix prepared parts on the original deck clock — accepted (2027-01-01)

Keep ADR-049 for separation. Loading a verified four-part set explicitly in Mix attaches its stereo buffers to the original clip, within the existing memory limit. The source owns transport, grid, cues and waveform. At full selection use the untouched original. Subsets use the common gain saved by the separation worker. One pitch processor per active voice and the existing outgoing voice support every subset. Use a 10 ms ramp for ordinary playback. During key lock, crossfade to a newly primed sum at exactly the same position to avoid waiting for already processed input. [Measurements](AUDIO-TIMING.md#session-7-prepared-stems) include the first approach and its limitations.

Keep the chosen parts across a recovered output, paused. Reloads, process restarts and switching to Player return to the original. Six-part sets remain individual library pieces. There is no model inference on the audio path.

## ADR-070 · Use the installed Windows package for controller integration — accepted (2027-01-01)

Extend ADR-051, ADR-056 and ADR-057 to the x64 MSIX. The installed package provides the publisher identity, the agent binary and an engine alias under registry §10.6. An unpackaged build cannot publish a sibling executable as trusted. Keep the same controller client, action catalog and fallback on both platforms. A background activation must leave window focus alone, including a second activation. See the [Windows checks](WINDOWS.md#suite-integration).

## ADR-069 · Resolve audio from nüün on demand — accepted (2027-01-01)

Implement the catalog reader deferred in ADR-032. Use the pinned IPC client and the four read methods of `nuun-media/1`. Keep curado useful with no catalog, service or agent. Ask for an explicit choice for each track, recheck its revision and require full SHA-256 evidence before linking. Keep the library ID when recovering the same bytes. Exclude bundles and ambiguous locations. This grants no retention guarantee for a copy in nüün. Reporting dependencies or changing the catalog requires a separate decision.

## ADR-068 · Refine 4/4 estimates in the DJ application — accepted (2027-01-01)

Keep the pinned `nu9ve-music` API and `ANALYSIS_VERSION` 3. Apply curado’s [4/4 interpretation](ARCHITECTURE.md#musical-analysis-and-control) on new estimates and explicit reanalysis. Preserve the library’s current grids on load so a previously prepared set stays stable. Keep the shared key, first sound and pulse confidence. Confidence describes the initial pulse, including when curado chooses another tempo.

The [paired results](QUALITY.md#dj-grid-comparison) show improvements and individual regressions. Another collection with independent annotations is needed before proposing a suite-wide default. No edits to the vendored detector, dependency changes or automatic library migration.

## ADR-067 · End held controls at the input boundary — accepted (2027-01-01)

[Held controls](MIDI.md#held-controls-and-feedback) must end even when the key, pointer, page or MIDI device disappears. Keep each input’s release alongside its press. A disconnect must preserve playback, unrelated latches and the queue. Retry an unsent MIDI end on the same engine only. Keep UI feedback bounded and disposable on telemetry. Existing actions, MIDI profiles, saved mappings and callback budgets remain unchanged. The adapter reports submissions and leaves audible state to the renderer.

## ADR-066 · Native macOS media controls for Player — accepted (2027-01-01)

Follow [macos-app-v1 §8](../vendor/nu9ve-core/contracts/macos-app-v1.md#8-sistema) with an in-process MediaPlayer adapter and Rust transport validation. Use the system command center without keyboard interception. Update [playback state](https://developer.apple.com/documentation/mediaplayer/mpnowplayinginfocenter/playbackstate) on starts and pauses. The renderer supplies all elapsed-time anchors. Leave a paused restore and Mix outside the system session. The UI, tray and agent keep their own existing entry points. No additional dependency, entitlement or shared protocol is needed. See [media transport](ARCHITECTURE.md#mac-media-transport).

## ADR-065 · Save playlist order independently of playback — accepted (2027-01-01)

Use the existing SQLite position column and stable track IDs. Commit a permutation only if the expected sequence still matches. Search and other filters retain the hidden slots. Sorting stays temporary until explicitly saved. A playing queue holds its own copy, so playlist changes cannot invalidate its current transition. See [track order](ARCHITECTURE.md#track-order).

## ADR-064 · Restore acknowledged decks paused and edit the active queue — accepted (2027-01-01)

Persist one bounded [checkpoint](ARCHITECTURE.md#paused-restart) in the existing SQLite settings table. The renderer alone knows whether a load reached the output. Use complete blocks and load tickets to associate an occurrence with the correct source position. Keep the queue order, including duplicates and shuffle results. The restart command is always paused. A suite playlist action remains an explicit request to play.

Keep edits local to the native playback queue. Old revisions cannot remove a different occurrence, reuse a stale decode or start a cancelled transition. The same shuffle implementation serves the suite and the unplayed suffix. Two main-WebView commands expose order and edits without paths, PCM, new dependencies or a shared protocol change. Manual next and previous follow the renderer’s current play state. Gapless scheduling and playlist editing remain independent.

## ADR-063 · Reduce the cost of key-lock starts — accepted (2027-01-01)

Two of three early silent device runs missed a deadline with both decks entering key lock. Keep the same musical timing, 4096-frame window at 48 kHz, eight hops per window, source look-ahead and transport fades from ADR-019. Delaying one deck would change sync and cue timing. The staggered variant belongs only to the probe.

On Apple Silicon macOS, the repository Cargo configuration selects the Accelerate FFT implementation shipped with `signalsmith-stretch` 0.1.3. The audio crate links the system framework on that target. Other targets retain the portable implementation. There is no new crate or lockfile change. Each voice exercises its initial transform with silence before opening the device. Matching-rate input reuses one phase of the existing 24-tap sinc across a span or copies whole frames. The existing scalar calculation handles other sample rates, fractional edges and phase changes.

[Measurements](AUDIO-TIMING.md) support the reduction in repeated-start CPU cost. Cold starts varied. Keep the allocator audit and check the actual binary for vDSP imports when changing the build or compiler flags. Reassess after listening on real hardware and measuring sustained smaller buffers.

## ADR-062 · Recover a failed output into a paused renderer — accepted (2027-01-01)

Opening a driver can fail after the user has prepared a queue. Keep the previous output until the candidate has delivered audio blocks and the control state still matches. A successful change requires an explicit Play. This avoids sending music to a newly selected route without warning. Startup retries apply only when no engine exists. On macOS resolve the default to a specific device at open, decline ambiguous names and silence the first callback after a gap of two seconds or more.

Retain references to PCM already counted by the memory budget and restore only loads identified by a published ticket and ID. This works even if the original drive is absent. The audio callback publishes counters and meters and never waits for a reader. Queue advancement also depends on the ticket. The [handoff](ARCHITECTURE.md#output-recovery) can repeat a short interval of audio on manual resume and drops transient performance state. Disk persistence after quit is separate work.

Use the same `1b9bc8d` core revision for the shared `data/audio` test recordings. Check curado’s integrated LUFS adapter against the 23 reference levels. Keep the real-time limiter local and evaluate it separately. There is no dependency version change.

## ADR-061 · On the Mac, curado installs itself from its disk image — accepted (2026-12-30)

The maintainer decided that every app of the suite opens its installer from the disk with a double click, in Spanish and in English. This replaces the drag-only disk image of ADR-058; its notices and its build stamps stay.

- **The disk holds only the app.** Its picture is still the turntable, with curado on the record's label and «Doble clic para instalar / Double click to install». macOS allows no disk image to open anything without that double click. Dragging is an option inside the installer.
- **Another program of the same bundle.** `Contents/MacOS/curado-installer` is Swift: the core's `Nu9veStage` (window, copy, signature check, music) and the turntable of the Windows setup. curado is Rust and a WebView, so before Tauri starts `src-tauri/src/self_install.rs` looks at whether its volume is read-only and becomes the installer with `exec`. With nothing to install, the installer becomes curado again with `--no-install`. Nothing else to sign apart or to notarize.
- **macOS 12, as curado.** `scripts/build-installer.ts` compiles the pinned sources with `swiftc` for curado's minimum: the Swift package itself asks for macOS 15.
- **It never closes curado,** which may be playing: it waits, as on Windows.
- **The language of the system.** The bundle now declares `es` and `en`. Until the person chooses one in Appearance, curado itself also starts in the system's language, so an installer in English does not open an app in Spanish. Before, it always started in Spanish.
- **Cost.** 7 MiB more in the bundle: two takes of the music and the effects for each style, and both icons.
- **The record can be played, as on Windows.** A touch stops it or starts it, holding it brakes it, and dragging it scratches the music at the speed of the hand, also while installing (`StageRecord`, core `3430d27`). Only the vinyl around the label takes the hand: everything else drags the window. With Reduce Motion it stays still.
- **Reconsider** if the core offers the window without Swift.

## ADR-060 · On Windows, curado is an MSIX inside its own setup — accepted (2026-12-25)

The maintainer liked the shaped setup and asked for each app of the suite to install with its own, in one file. It takes the place of the NSIS installer of ADR-034, whose reason against a shaped window was that it could only run another installer and show no progress. With a package, Windows gives the progress, the undo and the uninstall.

- **The package.** `curado.exe` and its licenses, as an MSIX with the identity curado always had, `studio.curado.player`. Its writes are not virtualized: the library stays in `%APPDATA%\studio.curado.player` and outlives an uninstall. It declares nothing beyond running as a desktop app.
- **The setup.** `CuradoSetup.exe` carries the package and checks it before reading it. The window, the pages and the packaging are the core's (`Nu9ve.Stage`, `package-msix.ps1`); curado has the words, the drawing, the music and what to look for on the PC.
- **Never closes curado,** as before: it waits, and a silent run fails.
- **Only one curado stays.** The setup says first that it replaces the earlier installation and, once the package is installed, runs that version's own uninstaller with `/S`, which cannot reach the check box that deletes the library. If it cannot, the last page says why and has the button. It was only an offer at first, and the first real install left two in Start. Between packages, Windows keeps one by itself.
- **The style is the setup's.** curado's theme is in its database and is the person's; the setup does not write there.
- **The NSIS installer stays in the repository until this one has installed curado for real,** passed its checks and been accepted by the maintainer. `windows:release` no longer builds it; `bun tauri build` still does. Then `src-tauri/windows/` and its scripts go, except what the disk image's art takes from `installer-art.ts`.
- **Notices.** The Windows build now carries `licenses/THIRD-PARTY.txt` and both of curado's licenses, as the Mac's does. What the setup itself carries (.NET, Windows App SDK and Win2D) is in `licenses/THIRD-PARTY-SETUP.txt`, written by the core's `nu9ve_notices.py`.
- **Cost.** 226 MiB instead of 4.7 MiB; pages only in Spanish; no choice of folder and no desktop shortcut; Windows 11 only; and until there is a public signature, trusting a development certificate once, as administrator.
- **Reconsider** if the size or the certificate keeps people from installing it.

## ADR-059 · The Windows build carries its C++ runtime — accepted (2026-12-23)

`curado.exe` imported `MSVCP140.dll`, because Signalsmith Stretch is C++ and Tauri only makes the C runtime static. Windows does not include that file and the installer did not bring it, so on a PC without Microsoft's Visual C++ redistributable curado would not open.

- **Static, for the MSVC target only.** `.cargo/config.toml` sets `target-feature=+crt-static` for `x86_64-pc-windows-msvc`. It applies to `cargo`, `bun tauri build` and `windows:release` alike, adds no file to the installer and leaves its size at 4.68 MiB. macOS and Linux do not change.
- **Not chosen.** Shipping the DLLs beside the app adds three files to keep up to date; running Microsoft's redistributable asks for administrator rights, which the installer promises not to do.
- **Cost.** A security fix in the runtime reaches users with a new curado build, not through Windows.
- **Microsoft's terms go with it** (2026-12-29). The runtime is "Distributable Code" of Visual Studio, allowed inside an app when whoever installs it agrees to terms that protect it. They are the core's `scripts/windows/visual-cpp-notice.txt`: `scripts/notices.ts` puts them in `licenses/THIRD-PARTY.txt`, and the setup's details and the download page say that installing accepts them. No lawyer has reviewed them.
- **Tested.** `dumpbin /dependents` lists neither `MSVCP140.dll` nor `VCRUNTIME140.dll`, the engine and MIDI tests pass with it, and the installed app plays. Not tried on a PC without the redistributable.

## ADR-058 · The disk image opens as the turntable, and a build carries its notices — accepted (2026-12-23)

The maintainer asked for something on the Mac like the shaped setups of Windows, even if only in the window where the app is dragged to its folder.

- **The window.** `release --window` of the core (`nu9ve_dmg.py`) writes it without Finder or permissions. The app waits on its sleeve and Applications is the record's label. macOS allows only a still picture and the icons there: no motion, music or buttons.
- **The picture is generated.** `scripts/dmg-art.ts` redraws `RecordScene.cs` in its «Moderno» colors, which match the icon, on the same grid of dots; `desktop:release` stops if the committed PNG is out of date. Finder writes the names in black or white, so both sit on a flat tone that reads with either.
- **Not an installer app** (replaced by ADR-061). Dragging is what a Mac user expects, leaves nothing running and needs no helper. A `.pkg` or an installer with music was rejected.
- **Notices.** `scripts/notices.ts` gathers the license of every crate in the app and in the agent, and of every interface package, and where to get the source of the MPL-2.0 ones. The build fails if one is missing.
- **The commit.** `Nu9veBuildID` is the commit of a checkout without changes, and a release refuses any other.
- **Reconsider** if the suite wants several looks: a disk image has one window, so it would mean one download per style.

## ADR-057 · curado carries the suite's agent and offers it at first use — accepted (2026-12-22)

The suite decided (nu9ve-agent-v1 §3.2) that any of its apps brings the `nu9ve` agent and offers it once, so a person whose only app is curado still gets the suite page, shared controllers and the MCP.

- **The binary.** `scripts/build-agent.ts` builds `nu9ve` 0.15.1 from the pinned core with the core's compiler and `agent/Cargo.lock`, a workspace of its own, so its dependencies never enter the app or the audio engine. `sign-local.ts` puts it in `Contents/Helpers/nu9ve` and signs it before the app, by the same team.
- **The rules are ported, not linked.** The core's `Nu9veAgentOffer` is SwiftUI for macOS 15; curado is a WebView that supports macOS 12. `src-tauri/src/agent.rs` ports its state machine and `AgentOffer.tsx` draws the sheet in curado's styles. The shared words live in `agent-offer.ts`, and a test compares them with the pinned `AgentOfferText.swift`, so a pin that changes a word fails until it changes here. Only the binary decides whether this copy may install.
- **When.** At launch `--auto` runs on its own thread: it updates an older agent or says whether to offer. The sheet waits while another sheet is open, a deck plays or the mini view is on. «Ahora no» is kept in the `agent-offer` setting. Settings → MIDI keeps offering it, and shows «Arrancar» and «Actualizar» (§5).
- **What stays the same.** Without the agent curado drives its controllers directly. It never runs the agent's `serve`. QA passes the agent's four folders in the environment. Builds without the binary (`tauri dev`, Windows, Linux) offer nothing.
- **Release.** The bundle now carries `Nu9veBuildDate`, and `bun run desktop:release` runs `nu9ve_sign.py release`. The suite's Developer ID certificate and the `nu9ve-notary` profile exist since 2026-12-15, so running it uploads the bundle to Apple for notarization; it publishes nothing. It has not been run for curado.
- **Not adopted.** `Nu9veSoundUI`, `SuiteAccountStore` and the new `Nu9vePeriod` pieces are SwiftUI, and curado has no interface sounds or account page. `nu9ve-volumes`: on Windows it fails for a drive without a volume GUID, where curado reads a serial already saved in libraries, and it does not cover Linux.
- **Reconsider** if the core gets a UI-free version of the offer in Rust, which would replace `agent.rs`.

## ADR-056 · Playlists from the suite page, with curado linked to the agent only for them — accepted (2026-12-15)

The nu9ve agent's suite page (surface §12.3) can send an app actions with `via: "suite"`, opening it hidden (`open -g -j`) when it is closed. curado connected to the agent only for its Launchpad grid and read every action by its control, so a suite action would have pressed whatever curado pad shares the suite page's control id.

- **Two actions, chosen by the maintainer as a proof of concept** (2026-12-15: one or two, a playlist to hear in order and another one shuffled). `playlist.play` and `playlist.shuffle` take the playlist's name as text (`{"app":"curado","action":"playlist.shuffle","argument":"Correr"}` in `suite.json`). The name finds the first playlist by id with exactly that name, else ignoring case. Both start the player queue on deck A with `repeat: "all"`, through the same `AppState::start_queue` as the library's queue button; `shuffle` is a Fisher–Yates order with a fresh seed on each press. They are plain triggers in curado's catalog, after the grid's actions, with free-text arguments.
- **Like the tray, no dialog.** A failure (no such playlist, empty, a file that does not decode, Mix mode) becomes the queue's error, which the interface shows, and a line in the log. curado does not switch to Player mode for it: a mode change touches transport, queue and decks (invariant 6), so in Mix mode the action is refused.
- **Routing.** Every action from the agent is read whatever the grid's state. `suite::route`: `via` other than `suite` goes to the grid as before; `suite` with a known action and a text argument becomes a command; anything else from the suite is dropped, never sent to the grid. Commands run on a thread of their own, off the MIDI thread, since they decode a track.
- **Connection** (surface §8). `suite::link`: for the grid when it is on with a preset; otherwise for the suite page only when `controllers/suite.json` has an enabled `suitePage` with a `suite.app.action` for `curado` (`nu9ve_surface::suite_link`); never without the agent's folder. Linked only for the suite page, curado writes its map with `"enabled": false`, so the agent opens no device for it and gives it no page. `suite.json` is read again when its modification time changes, at the grid's 2 s scan, the same polling as `curado.grid.json` (not file events). Turning the grid off while linked keeps the connection and turns the map off.
- **Hidden start.** The main window is now invisible in `tauri.conf.json` and opens on `RunEvent::Ready`, unless `NSApp.isHidden` was true when launching finished (macos-app-v1 §8, read with `objc2` 0.6.5, already in `Cargo.lock` through Tauri, the pin `nu9ve-notify` uses). Then the `hello` carries `"hidden": true` and curado stays in its tray without a page. The window opens from the tray, a second launch, the Dock or `open -a` (`RunEvent::Reopen` without visible windows, new), or a notification; its focus sends `focus`, which ends `hidden`.
- **Not `hidden` on close.** curado keeps playing with its window closed, the exception surface §7.1 names, so closing the window still does not send `hidden`.
- **Tested.** The link decision and `suite.json` reading, routing by `via`, text-only arguments, the catalog, finding a playlist by name, the order and the shuffle (every track once, varying with the seed), the map off while linked only for the suite, and the two new library queries. Not tested: the hidden start, the agent sending the action, or audio, since the app was not opened.
- **Reconsider when** the maintainer wants more suite actions, a playlist by id rather than by name, or the agent offers file events for `controllers/`.

## ADR-055 · Saved and learned MIDI bindings name command ids — accepted (2026-12-15)

ADR-046 moved the DDJ-SB preset to command ids and left the person's stored bindings in `{slot, kind, value}` as a migration of its own. This is it. A binding in the `midi` setting now writes `"action": "<command id>", "argument": {…}` beside its wire address and reading fields, the same pair the preset and `nu9ve-controller-map-v1` §3 use; learning names a command too (`midi_learn` takes `{action, argument}`).

- **Migrated as read, nothing lost.** `midi::load_bindings` reads each entry on its own. An old `{slot, kind, value}` becomes its command with `preset::binding_command`, the inverse of `binding_action`; a TypeScript twin (`bindingCommand`, `bindingAction` in `commands.ts`) follows the same rule. Every other field is kept as it was. Before, one entry that did not read emptied the whole list.
- **Exact or unavailable.** The conversion gives back the same action, with one documented exception: an action without a target goes on slot 0, whose slot the engine ignores (ADR-045; a sampler level learned on slot 2). A value its command would drop (`toggle` with 1), a slot no deck, unit or sample has, an unknown kind or an unreadable action is not guessed at: the binding is kept with `unavailable: {reason, was}`, `was` being the old action word for word. It is listed with its reason in settings, never dispatched, and learning that control again replaces it. Reasons are codes (`unknown_kind`, `no_such_target`, `value_not_taken`, `value_not_finite`, `unknown_command`, `argument_does_not_fit`, `unreadable`) that the interface words.
- **A stored continuous command keeps its value.** A preset leaves `value` out of a continuous command (ADR-046). A stored binding writes it, as the catalog's `input_schema` does: a button learned on a fader's command sends that value, and the DDJ-SB rows libraries saved before ADR-046 carry the tempo's `1`. Read without one, it is 0, as from a preset.
- **A copy first.** The first time an old shape is read, the setting as it was is saved to `midi-before-commands`, and only once that succeeds is `midi` rewritten. If any entry does not read at all (no device, say), `midi` is left as it was; the readable bindings are used, and the copy holds the rest. A later old shape (after running an older curado) overwrites the copy with that newer old value. An older curado reads the new shape as no bindings; the copy is how to go back.
- **Tested mapping by mapping.** `crates/midi/tests/stored-bindings/before.json` holds the 95 DDJ-SB bindings as this machine's library had saved them, one learned binding per command, older learned shapes and five that no command fits; `after.json` is what curado makes of them (written by the Rust test with `CURADO_WRITE_FIXTURES=1`, read before it was committed). Rust (`midi::tests`) and TypeScript (`midi-bindings.test.ts`) both check each pair: same command or same reason, same other fields, the same action back, and reading the new shape again changes nothing. Rust also checks every kind on every slot with several values, the copy before the rewrite, and the setting left alone when an entry does not read. All 95 DDJ-SB bindings convert.
- **Not checked on the device or in the app.** The app was installed but not opened, so the library on this machine has not been migrated yet; it will be at the next start.

## ADR-054 · Controllers without a preset mapped by class, through the agent or directly — accepted (2026-12-15)

Until now a controller without a curado preset did nothing until the person learned each control. The pinned core (`3f04861`, `nu9ve-midi` 0.3.1) brings controller-map §7: device classes (`grid`, `dj`, `keys`, `mixer`, `generic`), roles, three layers resolved by `resolve`, and `Discovery` for a device no profile names; agent 0.7.1 opens such a device when an app's map has `generic`. The maintainer chose (2026-12-15) that curado reads these devices **through the agent on macOS, and with its own MIDI when the agent does not serve curado**; the DDJ-SB stays on curado's own MIDI.

- **curado's classes** (`crates/midi/classes.json`, read and checked by `curado_midi::class`). `dj` is `auto: false` with no mappings: a DJ controller is never mapped by class, so the agent leaves the DDJ-SB to curado's MIDI and its preset. `mixer` (nanoKONTROL2): knobs 1–4 and 5–8 are EQ high/mid/low and the filter (Color FX) of decks A and B; faders 1–8 are volume A, volume B, crossfader, headphone mix, tempo A, tempo B, sampler level and master; mute/solo/arm 1–2 play, headphone cue and sync each deck; the transport plays or pauses both decks, moves the list and loads A (◀) or B (▶); record does nothing. `keys` (MPK mini): pads 1–8 the eight samples, knobs volumes, crossfader, headphone mix, filters and low EQ, the modulation wheel the sampler level, sustain plays both decks; pitch bend does nothing (it springs back). `grid` (APC mini): faders 1–4 deck A's volume and EQ, 5–8 deck B's, 9 the crossfader. `generic`: the default logic alone.
- **The default catalog**, in the order the default logic walks: the continuous actions without a deck (crossfader, headphone mix, sampler level, headphone level, master), then the deck ones class entries name; then triggers with their arguments (play A/B, sync, load, headphone cue, eight hot cues, eight samples, auto loop, play both, list up/down, key lock, beat FX on, beat jump ±4). A text argument is curado's short form: `a`, `b/1`, `master/1`, `3`, `-1` (`class::action`). **Limit:** §7.4 gives a continuous action no argument, so the default logic cannot give a fader a deck's volume; past the five deck-less actions, a fader the class does not name stays free. Noted for the core.
- **Through the agent (macOS).** The map file curado already writes (`controllers/_/curado.json`) now carries `classes`. The catalog declared in `hello` puts the class catalog first (continuous items as continuous, triggers momentary, with their arguments), then the grid's other ids. Actions from a device other than the grid (`device` not `<grid profile>-<n>`) go to `midi.rs`, which reads a value, a step or a press with the same paths as its own controls; the agent is never asked for 14 bits. A continuous id the grid shares (a volume pad) toggles 1/0 on each press in the agent, so from the grid it is read as a tap. The Launchpad's entry maps every free control to `surface.none`, so the `grid` class never fills its pages. The port curado's own MIDI has open gets an entry with the person's bound controls at `surface.none`, so the agent does not drive them twice.
- **Directly (no agent, the grid off, or Windows).** For the chosen port without a preset, curado runs the same `resolve` with its classes and keeps the result as bindings that are never saved; the person's saved bindings are the device layer and win, control by control. A port no profile names is learned as it is touched (`Discovery`), and resolved again when a control appears or changes kind. Settings → MIDI says the class and how many controls it drives.
- **Pinned.** The core's `class-vectors-v1.json` and `controller-map-example-v1.json` join the path list, at the same commit. No new crate.
- **Tested.** The core's class vectors through curado's build of `nu9ve-midi`; every class profile of the core against curado's classes (the DJ one maps nothing; every other gets class and default actions, each read into an engine action); the nanoKONTROL2, APC mini and MPK mini roles; the person's binding winning; discovery; the Launchpad's page alone through `resolve`; the agent catalog's order and kinds; which device presses the grid. **Not verified:** any of these devices on hardware, and the agent actually routing them (agent 0.7.1 or later).
- **Reconsider when** §7.4 hands continuous actions their arguments, a person wants to change curado's class entries (they live in the bundle), or the configurator shows the layers (`Layer`).

## ADR-053 · curado in the suite's installed apps, with an engine that only says what it is — accepted (2026-12-14)

The suite page of the nu9ve agent (surface §12) opens an app from `installed/<app>.json` (registry §10) and paints its button with the app's own `color`. curado wrote no record, so the page could not open it. The record must name an engine that answers `serve` (§10.3), and curado's engine runs inside the app.

- **The executable is the engine.** `curado serve` (exactly that; any other argument exits with 2) is checked before Tauri, like the stems watchdog, and serves NDJSON lines with `nu9ve_engine::serve_lines`: `engine_info` (`curado-engine/1`, `native: ["engine_info"]`) and `unknown_method` for the rest. It opens no window, library or device, so a client that launches it (§10.3) gets a truthful, harmless engine. Real methods come with `run`/`mcp` (see the commands catalog decision).
- **The record.** `src-tauri/src/installed.rs` writes `app: "curado"`, the version from Tauri, the bundle and `Contents/MacOS/<exe>` taken from the running executable, `serve: "lines"`, `profile_arg: false`, the team read from the bundle's signature with `codesign` (as the core agent does; `null` when ad hoc) and `color: "orange"`, the suite's choice for curado (`left-1` of the suite page, amended 2026-12-14; it was `red`, now Stalker's). `nu9ve_ipc::installed::publish_with_color` rewrites only when something but the time changed, with `nu9ve-fs`.
- **Who writes.** At every start, on its own thread, only from a `.app` right inside `/Applications` or `~/Applications` or one folder below; a build folder or `cargo run` writes only to an explicit `NU9VE_INSTALLED_DIR` (§10.2). macOS only: Windows is open in the contract (§10.6).
- **Pinned.** `nu9ve-engine` 0.1.0 and `nu9ve-ipc` as direct dependencies, with the engine and registry contracts, at core `dd35815`. No new external crate.
- **Tested.** The engine's replies; the bundle and the installed location from the executable; a record written once, not rewritten for the time alone, read back with its color; and, ignored by default, the installed copy passing `installed::find` (signature, team, engine inside the bundle) and answering `engine_info` when launched as the client would.
- **Reconsider when** curado serves real engine methods, or the registry lets an app without an engine be listed.

## ADR-052 · Three effect slots per channel and a touch unit apart — accepted (2026-12-08)

The maintainer asked for effects as separate units, so the filter and different touch effects can sound together, and for triggers that do not have to be the channel's or the master's selected Beat FX. On the DDJ-SB each side has three FX buttons that switch three different effects, with one knob for how much; release and trigger effects should not take the channel's unit.

- **What a music channel has now.** Color FX (the filter and its siblings), unchanged, before the fader. After the fader, in this order: its Beat FX unit (CH 1, CH 2, unchanged), **three effect slots** and a **touch unit**. The master keeps its Beat FX unit and gains a touch unit after it. Signal path: trim → EQ → LP/HP → color → fader → echo → Beat FX unit → slot 1 → slot 2 → slot 3 → touch → crossfader → master unit → master touch → master → limiter. A closed fader still lets every tail ring out, as ADR-023 wanted.
- **A slot is a whole Beat FX unit** (`BeatFx`), so it can hold any of the 16 kinds, keeps its own tail and takes the deck's clock. Each slot has its own kind and on/off; **depth and division are shared** by the three, one knob as on the DDJ-SB, kept on each unit's settings. Slots start as Echo, Reverb and Flanger, at depth 0.5 and one beat. They follow the track's tempo (no tap).
- **The touch unit** is where anything momentary plays: Trigger FX pads, XY STUTTER/RECYCLE/GATE/PITCH, the grid's beat touch (once remapped), and Release FX **Echo Out**. A touch that starts copies the division, depth and tempo of its channel's (or the master's) Beat FX unit, so a Trigger FX pad still sounds at the division set on the dial; a second touch while one is held only changes the kind. Its depth and division can then be set apart. Ending it stops the feed and the tail rings. Nothing is borrowed, so nothing is given back: Trigger FX lost its two-second restore and Echo Out its six-second one. Rolls (`loop.roll`) were already transport, not a unit, and stay so.
- **BEAT FX on the XY stays the dial's effect.** Only the surfaces that pick their own effect move to the touch unit; a face still never goes where a hand is playing a unit (beat or touch), which is now stricter than it needs to be.
- **Actions.** The engine's `Action` carries one value, and `slot` already means the deck for player-mode rules, toggles and the keyboard; a slot address would have needed a new address space or a second value. So the slot is in the command, one id per slot, with the deck as argument:

  | Command id                                        | Engine kind                   | Argument                    | Value                                                         |
  | ------------------------------------------------- | ----------------------------- | --------------------------- | ------------------------------------------------------------- |
  | `fx.slot1_on`, `fx.slot2_on`, `fx.slot3_on`       | `fxSlot1On` … `fxSlot3On`     | `deck`                      | 0 or 1; a toggle (MIDI and keys flip what the engine reports) |
  | `fx.slot1_kind`, `fx.slot2_kind`, `fx.slot3_kind` | `fxSlot1Kind` … `fxSlot3Kind` | `deck`                      | beat FX kind 0–15                                             |
  | `fx.slots_depth`                                  | `fxSlotsDepth`                | `deck`                      | continuous 0–1                                                |
  | `fx.slots_division`                               | `fxSlotsBeats`                | `deck`                      | a beat division (1/16 … 32)                                   |
  | `fx.touch`                                        | `fxTouch`                     | `unit` (`a`, `b`, `master`) | beat FX kind 0–15; held: MIDI sends `fx.touch_end` on release |
  | `fx.touch_end`                                    | `fxTouchEnd`                  | `unit`                      | —                                                             |
  | `fx.touch_depth`                                  | `fxTouchDepth`                | `unit`                      | continuous 0–1                                                |
  | `fx.touch_division`                               | `fxTouchBeats`                | `unit`                      | a beat division                                               |

  Ids keep `[a-z][a-z0-9_]*` per part, as `nu9ve-commands-v1` allows; curado's own id test had been stricter.

- **Snapshot.** `fxSlots` (channel A, B): `{slots: [{kind, on} ×3], depth, beats}`. `touchFx` (A, B, master): the same shape as `beatFx`.
- **The DDJ-SB.** Each side's FX buttons 1–3 toggle that channel's slots 1–3 and its FX level knob is their shared depth; Beat FX on, slip and reverse leave the hardware (they stay on the screen and keys). The DDJ-SB console on screen shows the same.
- **New DSP review (invariant 6).** _Smoothing:_ every slot and touch is a `BeatFx`, with its 5 ms send, depth and kind crossfades. _Bypass:_ a slot or touch that is off passes the input exactly (tested against an engine that never touched them). _Denormals:_ the existing `clean` on every feedback write. _Latency:_ none added. _Allocation:_ all buffers are written at creation; the audit runs three slots per channel and a touch on every unit through every kind, and a sleep and wake. _Memory:_ twelve units instead of three. To pay for it, Recycler now records into the roll line (a unit plays one kind at a time, and a change of kind empties both), so a unit holds two 8 s lines instead of three: about 6.3 MB at 48 kHz, some 75 MB for twelve, against 28 MB for three before. _Budget:_ a unit that is off and changed nothing for a whole echo line (8 s, −140 dBFS) **sleeps** and returns its input untouched; a setting wakes it and clears its short buffers (about 7,000 frames, bounded, once). Recycler and Vinyl Brake never sleep, since they record while off. Measured with `fx_budget` (release, off a real-time thread, 256 frames): see Status.
- **Tested.** Three slots at once beside the unit with one depth, in order (a gate in slot 3 is not refilled by the reverb in slot 2), per channel; slots that are off pass audio exactly; a touch leaves the unit and slots as they were and starts from the unit's division; the master's touch; Echo Out on the touch unit stops the deck and keeps its repeats with the unit untouched; Player mode switches slots and touches off; argument checks; a sleeping unit stays awake while its tail rings, then returns its input exactly and wakes to play; kinds sharing the roll line never hear each other. **Not verified:** how any of it sounds, and the DDJ-SB buttons on the device.
- **Touch voices (amended 2026-12-08).** The maintainer could not hold two touch FX at once: a second press only changed the kind. A touch unit is now **voices** (`dsp::Touch`): four per channel, two for the master, each a `BeatFx` in series. A press plays on the voice already playing that kind, else on a silent voice, else on the voice started longest ago (its tail cut by the kind crossfade). `fxTouchEnd` takes 0 to end every voice or kind + 1 to end one; releases from MIDI, the grid, Trigger FX pads and the XY send kind + 1. Depth and division set every voice. The snapshot's `touchKinds` is a bit per kind playing (A, B, master); `touchFx` stays the first voice playing. _Invariant 6:_ each voice is the same `BeatFx` (smoothing, bypass, denormals, sleep) and nothing allocates on a press; no latency; budget scales with voices that are awake, and silent ones sleep. _Memory:_ ten touch voices instead of three, so 19 units, about 120 MB at 48 kHz (some 44 MB more). Tested: two kinds at once, ending one leaves the other, four fill the voices, 0 ends all, argument limits.
- **Reconsider** a slot's memory if many decks come, or if machines short of memory matter: slots could hold only the inline kinds and leave the long lines to the unit.

## ADR-051 · The Launchpad through the nu9ve agent, with direct mode as the fallback — accepted (2026-12-08)

The nu9ve agent (with nüün or Stalker) owns the Launchpad when it runs, and curado drove it directly: both drew, and presses reached both. The maintainer wants the grid's colors, actions and pages configurable per profile and, once installed, through the suite, not only in a bundled file. Core `da1c0f5` brought the device lifecycle (`nu9ve-surface-v1` §7.1), object arguments (§4, agent 0.6.1), pages inside an app (§11, a proposal) and the Rust client `nu9ve-surface`.

- **Client of `nu9ve-surface/1`.** `src-tauri/src/grid.rs` starts `nu9ve_surface::Client` as app `curado` while the grid is on. Its modes decide who opens the device: `Agent` (curado's ports are closed inside the client's notice, before it connects), `Waiting` (nobody, 2 s), `Direct` (curado opens it with `forget`, as in ADR-050). The ports live in a mutex the notice and the grid thread share; the notice never takes the client's lock and the grid never calls the client while holding the ports, so the two cannot block each other. The main window's focus sends `focus` (§5).
- **A flat map for the page shown.** The agent does not carry pages yet, so curado writes `controllers/_/curado.json` (§6, §11 interim) from its grid file for the page shown and the set-up, with `nu9ve-fs` `Plain`, only when it changed. A pad keeps the file's own action and object argument; a position goes into the argument; modifiers are `grid.shift`, `grid.click` and `grid.delete`; Scene buttons are `surface.page.<id>`. The catalog lists every pad's action, the modifiers and the pages as momentary triggers.
- **Layers by control.** The agent sends a pad's own action with its `control`; curado resolves the press in its grid file by that control with the modifiers held, so the agent's routing and curado's layers read the same file. Lights stay computed from the engine snapshot and go to the agent as each action's state with curado's light.
- **The person's file.** `controllers/<profile>/curado.grid.json`, in curado's grid format, replaces the bundled grid when it reads; it is read in both modes and checked every 2 s. Its name is not an app name, so the agent and nüün skip it. The profile folder is `_` until curado adopts `nu9ve-profile-v1`. Settings writes the bundled grid there on request, never over an existing file.
- **Asked of the core, not worked around** (MIDI.md, «What the suite's map cannot say yet»): pages carried by the agent (§10.5); modifier layers; a light per control; position pads and their display; `idle` and per-state colors; `init` and capabilities (§10.6); MCP tools to read and write an app's map per profile.
- **Pinned.** `nu9ve-surface` 0.1.0 and `nu9ve-ipc` 0.1.1 with the surface, controller-map and profile contracts, at core `da1c0f5`. No new external crate: `libc` and `serde_json` were already in the lock.
- **Tested.** The plain map of each page reads back as a map of §3; every routed control has a light; positions make a column one state per pad; only the shared hot cue carries a color; the catalog has the pages and modifiers and no layer; the person's copy reads like the bundled grid and an unknown profile is refused. **Not tried:** the agent 0.6.1 with the Launchpad, and the hand-over between modes on the device. The core's own tests run the client against a fake agent and the real agent with a fake MIDI.
- **Reconsider when** the agent carries pages and layers: curado then writes its whole grid as its map and stops rewriting it.

## ADR-050 · The Launchpad as a grid whose pages follow the set-up — accepted (2026-12-08)

The maintainer may have the DDJ-SB, the Launchpad Pro or both. With only the Launchpad, curado has to be playable from it; with both, the Launchpad should leave the mix to the DDJ-SB and carry pads, effects and samples.

- **A grid is not the chosen input.** curado keeps one chosen MIDI input (learning, explorer, the DDJ-SB) and drives a grid controller by itself next to it, input and output, found by the profile's port names. Choosing the Launchpad as the input is refused, and an older choice of it is forgotten.
- **Capabilities, not device names.** A preset says what its controller brings (`"provides": ["mixer"]` on the DDJ-SB). Grid pages and pads carry `when` or `unless` a capability. Only `mixer` exists; a new one is added to `CAPABILITIES` with its use.
- **Its own file format, the catalog's actions.** `crates/midi/presets/novation-launchpad-pro.json` reads its actions with the same `resolve` as the DDJ-SB preset and adds colors, pages, page buttons, Shift and Delete layers and positions for continuous commands. The suite's proposal for pages inside an app (`pages`, `surface.page.*`, in the coordination of the suite) is close but not in the core yet; when it is, curado's file moves to it.
- **Lights from the engine.** The pads' state comes from the engine's snapshot (cues, loop, toggles, master deck, crossfader, beat FX) and from what is held, drawn with `nu9ve-midi`'s `LightBoard` and the profile's Programmer-layout init. Color is the section, brightness the state; deck is position (left A, right B).
- **Direct, not through the agent** (until ADR-051). curado opens the device itself. With the nu9ve agent running, both would draw on it; Settings → MIDI → Grid turns curado's use off. A Rust client of `nu9ve-surface/1` and object arguments through it would let curado share the device by pages; that is asked of the core.
- **More pages (same day).** Alone: Deck, Mezcla, EQ, FX, Sampler; with a mixer: Pads, FX, Sampler. Pads with a `position` draw a bar or a point (`show`) from the engine's value; a centred control's lit pad returns it to the centre. Three grid-only actions (`surface.page.next`, `surface.page.previous`, `app.mode`) never reach the engine: pages change in the grid, the mode through the interface's own switch. `init` sends actions once per engine when their condition holds.
- **One color, one meaning.** A color names a function on every page (EQ bands, filter, cues, loops, jumps), brightness the state, the half the deck. `idle` gives a pad another dim color (an empty cue, dim white) and `"show": "away"` lights a reset pad while the value is off its rest.
- **Layers show themselves; the screen shows the grid.** A Shift or Delete layer may carry a `color`, drawn while its modifier is held. The interface gets the shown page's pads (`GridStatus.pads`, at the lights' 25 Hz) for a side-panel guide and for dots on the controls the page drives; the interface never sends to the grid.
- **Three layers.** Shift, Click and Delete (`Mods`; Delete over Click over Shift). An empty hot cue saves on its press, freeing Shift for loop cues and Click for beat FX touch and samples. A few actions exist only in the grid (`loop.move`, `deck.tempo_reset`, `fx.beat_touch`) and become engine actions when pressed.
- **Quitting.** `RunEvent::ExitRequested` (and `Exit`) turns every pad off, waits 80 ms for CoreMIDI to send it and closes the ports. SIGTERM and SIGINT only set a flag (`libc` 0.2, already in the lock through Tauri and CPAL), and the MIDI thread turns it into the same exit. A crash or SIGKILL cannot; the next owner redraws.
- **Tested.** The grid file reads and holds together for every set-up; alone it shows Deck with the crossfader, with a mixer Pads with FX, PFL and banks; the halves mirror; Shift saves and Delete removes a cue; every action and its release are ones the engine accepts; lights follow the engine's state and held pads; the lit middle crossfader pad returns to the centre; the DDJ-SB says it provides a mixer. **Not on the device yet:** Programmer mode on connect, the colors on the real pads, pad response and reconnecting.

## ADR-049 · The stems worker of nu9ve-stems-worker-v1, run by nu9ve-stems — accepted (2026-12-08)

nu9ve/core made one worker out of curado's `separate.py` and SoundBender's (`3aecf8e`), with a contract (`nu9ve-stems-worker-v1`, a proposal) and a launcher in `nu9ve-stems` (`5a65d8a`). curado pins both at `9ea23bd` and drops `native/separate.py`.

- **What moves to the core.** The Python worker (`python/nu9ve-stems-worker`, embedded with `include_str!` and written to curado's cache as before), its probe (`probe_worker`, run with `-I` and a 12 s limit), the reading of its events (`WorkerReader`: a fraction that never goes back), the checks of `result.json` (64 KiB at most, the request's engine and model, exactly the model's stems) and, on macOS and Linux, the supervised run (`separate_worker` under `nu9ve-jobs`, curado's executable as the group's watchdog). The worker no longer takes `--group`.
- **What stays curado's.** Which Pythons it tries and in what order, where models go (beside an environment that has them, or curado's cache), the job folder, the room check, the checks of length, NaN and peak, the common gain, FLAC, the manifest, the library and every phrase. curado chooses the first engine that runs all its models (demucs-mlx, then Demucs); RoFormer (voice and instrumental) is not offered yet.
- **What changes.** The worker writes into `<job>/stems`, which must start empty; the input and the log stay beside it in the job folder, which goes as a whole. A failure shows curado's phrase chosen by the worker's `code` (memory, a missing engine, an unreadable track, an invalid result…), and the worker's technical message goes to stderr, not to the person. Python runs with `-I`: no user site packages, no `PYTHONPATH`.
- **Windows.** `separate_worker` is Unix-only, so curado keeps its own run there with the crate's command, `WorkerReader`, `finish` and `worker_stem_files`, and `--parent`. The probe there is curado's own with `CREATE_NO_WINDOW`, parsed by `WorkerProbe::parse`: the crate's probe would open a console window (left for the core). Not compiled or run on Windows in this session.
- **Tested.** The 15 stems tests (fake Pythons for events, failures and cancel; fake results for storing) and a new one for the engine choice. On this Mac, the real worker with demucs-mlx 1.6.1 from SoundShop's environment and its models: `real_stems` (an 8 s synthetic signal into four 8.00 s stems in 14.4 s) and `real_cancel` (cancelled while separating, ended 131 ms later, nothing left in the store and no worker process). The worker's own Python tests pass in the core (36, one skipped).

## ADR-048 · The notification queue and macOS adapter from the pinned nu9ve-notify — accepted (2026-12-08)

nu9ve/core made curado's queue of ADR-043 into `nu9ve-notify` (`70251ee`), with the same limits and vectors shared with Swift (`data/notify-vectors-v1.json`). curado pins it at `9ea23bd` and drops its own copy.

- **What moves to the crate.** `Queue` (30 an hour, replacement of a waiting copy, retries at 30 s … 30 min, 12 h expiry, 100 kept), `Plan` and its check, `clean`, `Fault`, `Permission`, `Adapter`, `Unavailable`, `send_next` (permission asked once, withheld with its reason, the adapter on its own thread under a 15 s deadline) and, behind the `macos` feature, the `UNUserNotificationCenter` adapter with its click delegate. `notify_macos.rs` is gone; the objc2 crates come through the feature, at the versions already in `Cargo.lock`.
- **What stays curado's.** The catalog (`Kind`, its titles and gestures, `kind_for`), Settings → Avisos, `plan_for`, the `Notifier` (inbox, thread, test notification, overview) and the identifier rule: only `curado.action.<progress id>` and `curado.test`. The crate checks what every plan must be; an `Ours` adapter wraps the system's and fails any other identifier as `invalid_plan` before it reaches the system. The click now arrives as the raw identifier, and `lib.rs` validates it with `notify::activation` before it navigates.
- **Small differences.** The check of a plan is stricter (no control or bidi characters in the identifier, title or body; `plan_for` never wrote any). A copy already taken for sending when the channel is turned off is no longer withheld at the last moment: turning it off still withholds every waiting copy (§3), as before. The click delegate's Objective-C class is now `Nu9veNotificationDelegate`. A delivery's `kind` is the catalog's name as text, which serializes as before.
- **Tested.** curado's 12 tests (catalog, settings, click, plan, and the notifier with a fake adapter: only what nobody watches, a source turned off, a refused permission, a foreign identifier, a stalled adapter, the channel off, the thread). The queue's own tests and the shared vectors run in the core (14 passed with `--features macos` at `9ea23bd`), so curado no longer repeats them.

## ADR-047 · Tempo pickup from the pinned nu9ve-midi — accepted (2026-12-08)

curado's `crates/midi/src/pickup.rs` was the candidate the suite asked to test before moving it. nu9ve/core now has it as `Pickup` and `Pickups` in `nu9ve-midi` (`83c50a2`), so curado pins `d137ff2` and drops its copy.

- **What moves to the crate.** The capture rule (cross the target or come within tolerance, then follow), `Pickups` keyed by control with its context (a different context starts that control over), the tolerance by bit depth (`default_tolerance`: 0.008 for 7 bits, 0.004 for 14) and the end-of-range rounding: a f32 tempo just past 0–1 counts as the end. `tempo_fader` no longer clamps the target by hand.
- **What stays curado's.** `TempoContext` (deck generation, revision, range, slot, direction), when to forget (output, range, device and learning), the waiting flag in `MidiStatus`, and the engine's rejection of a stale MIDI tempo by revision.
- **Unchanged behaviour.** The capture returns the clamped target and sends no tempo, as before: `tempo_fader` compares with `target.clamp(0., 1.)`. A non-finite position is now ignored, which curado never produced.
- **Dependency.** The same pin brings `slug` to `nu9ve-fs`, which pins `unicode-normalization` `=0.1.26` (MIT or Apache-2.0, for NFC). curado does not call `slug`, but the crate builds it: `Cargo.lock` gains only that package; `tinyvec` was already there.
- **Tested.** `crates/midi/tests/pickup.rs`: capture then follow, a new revision waits again, and a target rounding past the end. The crate's own tests run in the core. Not on the device: nothing a fader does should change.

## ADR-046 · The DDJ-SB preset names command ids — accepted (2026-12-07)

ADR-045 gave every action a command id with the deck as an argument and left the DDJ-SB preset as its next step. `nu9ve-controller-map-v1` §3 writes a mapping as `{control, action: <catalog id>, argument}`, so the bundled preset now does.

- **One table.** The kind → id rows move from `commands.ts` to `crates/midi/commands.json`. The catalog builds `COMMAND_SPECS` from it and `crates/midi/src/preset.rs` resolves preset actions with it, so the two cannot drift. Rust checks that no kind or id repeats; a test checks every group and target is known.
- **The argument is an object.** The contract's example passes one string (a preset's UUID); curado's commands take the deck, sample or unit and sometimes a value, so `argument` is the command's input as the catalog's `input_schema` describes it: `{"deck":"a","value":3}`. Asked of the core as a clarification of §3.
- **A continuous command leaves `value` out.** The control supplies it (§4). The two tempo faders carried `value: 1` as a placeholder that nothing read; they now resolve to 0. Every other mapping and both `init` actions resolve to exactly the `{slot, kind, value}` they were, checked one by one against the previous file before it was replaced.
- **`range` is `[min, max]`.** The contract reserves it in that shape; curado's tempo range is symmetric, so the reader takes `[0.9, 1.1]` as ±0.1 and refuses a range off-centre or on anything but the tempo. `scale`, `invert` and `deadband` stay curado's own fields.
- **What stays.** The wrapper (`profile`, `notes`, `init`, `mappings`) is still curado's preset, not a whole map with `schemaVersion` and `devices`. Saved and learned bindings keep `{slot, kind, value}`: moving the person's stored mappings is a migration of its own. A bad id in a bundled preset is a test failure, not a mapping kept as unavailable as §3 asks of a person's map.
- **Tested.** Rust: resolution, refusals (unknown id, missing or extra argument, a value on a continuous command, sample out of range, unknown fields) and the tempo range; the earlier DDJ-SB tests in `midi.rs` unchanged. TypeScript: `mappingAction` follows the same rule, and every preset entry resolves and writes back to the same command and argument.

## ADR-045 · Command ids with the deck as an argument — accepted (2026-12-07)

`nu9ve-commands-v1` asks each app for its commands as data, with ids that never change, so controller maps, flows and an agent can name them. curado's actions are `{slot, kind, value}`, with the same kind on either deck. The maintainer chose (the suite's question 59, as recommended) one command per kind, with the deck as an argument, over one id per deck.

- **Ids.** A domain and the action in snake_case: `deck.play_pause`, `deck.hot_cue`, `loop.auto`, `mixer.crossfader`, `headphones.cue`, `fx.beat_on`, `sampler.trigger`, `mix.play_pause` (both decks), `library.load`. The table is `COMMAND_SPECS` in `src/lib/commands.ts`, one row per kind; a new kind gets a new id and a gone one keeps its own.
- **Arguments.** `deck` (`a` or `b`, slots 0 and 1), `sample` (1–8, slots 2–9), `unit` for beat FX (`a`, `b` or `master`, slots 0–2) and `value` where the action's value matters. An action without a target goes on slot 0: the engine ignores its slot (the sampler level came on 0 from the keys and on 2 from learning). `toCommand` and `toAction` convert, and every action the app sends (keys, MIDI learning, mixer keys, the DDJ-SB preset and its init) goes there and back unchanged. The engine also takes deck controls on sample slots (gain, play); no part of curado sends them, so the catalog does not offer them.
- **Levels.** Playing and mixing touch neither the library nor a document, and the same command undoes them: `show`. What saves into the library without an undo is `act`: saving or deleting a hot cue, saving a loop cue, saving a loop to the library (commands §1, minor version of 2026-12-07).
- **No `run` or `mcp` yet.** curado serves no engine methods (`engine_info`), so the catalog says what exists; titles come from the interface's labels, in its language, and the revision is a hash of the commands. `keys` is left out: a command has a key per deck and per value, which one string cannot say.
- **Checked.** `catalogProblem` ports the reference's check and passes the 29 examples; the pinned `commands-examples.py --validate` accepts curado's catalog; every kind the engine's `Action::validate` takes has a command.
- **Next.** The DDJ-SB preset in command ids, with its lights as `onOff` once seen on the device (`nu9ve-controller-map-v1`); the keyboard panel and an MCP server can read the same catalog.

## ADR-044 · The record's rules from the pinned nu9ve-progress — accepted (2026-12-07)

`action.rs` had its own copy of what `nu9ve-action-v1` §1 and §3 ask of a record. nu9ve/core now has that core as `nu9ve-progress` (born from nüün's and nove's producers), so curado pins it and keeps only its store.

- **What moves to the crate.** Opening a record, every measure (`apply`: the fraction never goes back, a new total redistributes what is pending, 100 % waits for the close), every close (`finish`), who may start under an id (`may_start`), when a finished record may go (`expired`), the id and word patterns and the UTC instants. Records are the contract's JSON (`serde_json::Value`).
- **What stays curado's.** The in-memory store, its 4 s heartbeat over every running record, the 10-minute keep, cancellation, the `Meter` API that `lib.rs` calls, the cleaning of names and texts, and the `Record` that the notifications listener reads, now parsed from the JSON.
- **What changes in a record.** A `complete` record ends in stage `finishing`, as the crate writes it. `files_total` grows to `files_done` instead of capping it. A total too small to stay short of 100 % keeps the previous measure. All three are what the contract allows; the frontend reads them unchanged, and shows the stage only while an action runs.
- **Not used.** The crate's `Store`, `Heartbeat` and `Progress`: they write through a store per action, and curado's single process does not need it.
- **Tested.** Every read in a whole action passes the client checks of the crate (`problem`, `step_problem`); the earlier tests stay.
- **Re-pinned at `0ef9e1f` (2026-12-07).** The core took curado's encargo: a measure without a total now counts against the record's own total (`1d481fd`), so `Meter::reach` and the other measures no longer pass the record's total back in. `the_measure_never_goes_back_nor_fills_while_running` fails against the previous crate and passes against this one. The same pin moves `serde_json` from 1.0.154 to 1.0.157 in `Cargo.lock`, because the core's crates pin it exactly (`=1.0.157`, for its `cargo deny check`); nothing else in the lockfile moves.

## ADR-043 · System notifications when a long action ends unseen, on macOS — accepted (2026-12-04)

The maintainer approved notifications at the end of a long action on 2026-11-28 and confirmed doing them on 2026-12-04. ADR-039 had left them out because they needed a channel with its own permission, settings and limits, and a new dependency.

- **No plugin.** `tauri-plugin-notification` was the plan, but on desktop it goes through `notify-rust`: on macOS it uses the deprecated `NSUserNotification`, reports the permission as always granted, and gives no click callback. The contract needs all three (§3 permission state, §4 a click to the exact object). `notify_macos.rs` talks to `UNUserNotificationCenter` through `objc2-user-notifications` 0.3.2, `objc2`, `objc2-foundation` and `block2`, all already in `Cargo.lock` through Tauri: `Cargo.lock` gains only edges, no new package or version. No webview permission is added; five app commands are.
- **Where the queue lives.** curado has no separate engine, so `notify.rs` keeps the queue in this process, as the contract allows (§1), beside the action records it copies. A copy is lost with the process, like the record.
- **What is told** (§2): `import_done`, `analysis_done`, `stems_done` and `action_failed`, once per action when it ends, only if the main window is not focused, visible and unminimized. A cancellation is never told: the person asked for it. A failure names the action, never its message, which may hold a path or a system error. Text is cleaned of control and bidi characters, paths keep only their last part, and the length is bounded (§4).
- **Limits** (§5): one identifier per action (`curado.action.<progress_id>`), so a retry replaces; 30 an hour, the rest withheld and counted in Settings; 12 h expiry; six attempts from 30 s to 30 min; permanent and retryable faults apart; a 15 s deadline per delivery; the last 100 finished copies kept.
- **Settings → Avisos** (§3), stored as `notifications`: the channel, «Todo, salvo lo que desmarque» or «Sólo lo que elija» with both lists kept, the sound (system or none), «ocultar el detalle», a test notification, and the permission state with a link to System Settings when blocked. **The channel starts off**: turning it on asks macOS once. Turning it off withholds what waits. Titles follow the interface language; outcome summaries are still Spanish only.
- **The click** (§4, §8): the delegate validates the identifier (prefix and the action id pattern) before anything navigates, shows the window and emits `notification:open`; the frontend opens that action's large view if its run is still listed. Anything else opens the app without navigating.
- **Not done.** Windows and Linux adapters (`Unavailable` there), the theme sound (§7: «Del tema» waits for the suite's sound pack), action buttons, the reminder urgency (nothing in curado needs it) and restoring a backup (curado has none). Not seen by hand: the permission dialog, a real notification, the click with the window open and with curado in the background, «No molestar» and the lock screen.
- **Reconsider** when curado grows a separate engine process (the queue moves there), when the suite's sound pack exists, or when the Windows build needs notifications.

## ADR-042 · curado is MIT OR Apache-2.0 — accepted (2026-12-04)

The maintainer decided on 2026-12-04 that nu9ve's open code (nu9ve/core, the `nu9ve` agent and the open apps: nüün, Clipper, curado, Kyū and `ai/video`) is licensed under MIT or Apache-2.0 at the user's option, and confirmed applying it to curado in this session.

- **What changed.** `LICENSE-MIT` and `LICENSE-APACHE`, the same texts as nu9ve/core, holder «The nu9ve authors», 2026. `license = "MIT OR Apache-2.0"` in the three Rust packages and in `package.json`, which stays `private`. Both READMEs, Licensing, Quality, Roadmap and AGENTS now say so.
- **Trademarks.** The names curado and nu9ve, their logos and icons are not covered; a fork takes its own name and icon, as in nu9ve/core's README.
- **Why both.** The pinned nu9ve/core crates carry the same pair since `5297277`, so code can move between curado and the core without relicensing. Apache-2.0 adds the patent grant; MIT stays the short option.
- **Not done.** Contribution terms (the core uses DCO without CLA; curado has not decided), the assembled third-party notices and source instructions for a release (Symphonia is MPL-2.0), and opening the repository itself, which the suite does with a new single-commit history.
- **Reconsider** only by the maintainer's decision; grants already made cannot be withdrawn from their recipients.

## ADR-041 · Local builds signed by team with nu9ve_sign.py — accepted (2026-11-30)

Ad hoc signing made the designated requirement the build's `cdhash`, so every install was a new app to TCC and the camera grant was asked again. The suite's `nu9ve_sign.py` (nu9ve/core practices §2.1) is now pinned and `scripts/sign-local.ts` calls it after `tauri build`.

- **Identity:** `CURADO_SIGNING_IDENTITY`, then `APPLE_SIGNING_IDENTITY` or Tauri's `signingIdentity`, then `NU9VE_SIGN_IDENTITY`, then the only «Apple Development» identity in the keychain. Two candidates or none fall back to ad hoc, with a warning. The log shows a SHA-1 prefix, never the certificate name.
- **`--team-requirement .`:** `designated => identifier "studio.curado.player" and anchor apple generic and certificate leaf[subject.OU] = <team>`. TCC and the keychain keep trusting the app across rebuilds, a renewed certificate, another Mac's Apple Development or a later Developer ID of the same team.
- **Hardened runtime and `src-tauri/curado.entitlements`:** only `com.apple.security.device.camera`, for hand and face tracking. curado plays audio and opens no microphone. Library validation now applies; the bundle has a single executable and the stems Python runs as a separate process.
- **The first launch** after this change asks for the camera once more (when tracking is turned on), because the requirement changed. Later builds should not.
- **Reconsider** if a bundled helper or dylib appears (sign it with `--inner`/`--nested`), or if hardened runtime blocks something seen in the app.

## ADR-040 · The suite's Bender icon in the macOS bundle, generated at packaging — accepted (2026-11-30)

`nu9ve-icon-v1` (proposal, 2026-11-29) gives every suite app two icons from one generator in nu9ve/core: the **Bender** (curado's is BeatBender, pink `#FF6F9A`, the default) and the **original** (curado's 1-bit sonidero throwback). No repository keeps generated icons: each app pins the generator and runs it while packaging.

- **What changed.** The pin adds the contract, `brand/scripts`, `brand/sources` and `brand/fonts.json`. `bun run desktop:build` first runs `scripts/brand-icons.ts`, which calls `make-icons.py curado --out target/brand-icons` and writes `target/brand-icons/tauri.json`, an overlay whose `bundle.icon` points at the Bender's `.icns`, `.ico` and a 512 px PNG (resized with `magick`). The PNG is the default window and tray icon, embedded as raw RGBA, so 1024 px would add 4 MiB to the binary. `tauri build --config` applies it, so the `.app` carries the Bender. Nothing generated enters git.
- **Why the old icons stay.** `src-tauri/icons` (from `scripts/icon.py`) remain the base config's icons for `tauri dev`, `cargo test` and Windows: `tauri-build` needs icon files at compile time, and the generator only runs on macOS (`rsvg-convert`, `magick`, `iconutil`, Pillow, fontTools; fonts download once to `~/Library/Caches/nu9ve/brand-fonts`). Replacing them in git with generated files would break the contract's §4.
- **The accent is the icon's only.** Inside the app the identity color stays `#d66154` (theme §7); the icon's pink tells curado apart from Stalker and kyū in the Dock.
- **Not yet.** The Appearance → Icon preference (`icon` in the theme format, §5) and showing the original in the Dock while running (§6, `NSApplication.applicationIconImage`; curado has no `NuMacShell`) are separate work. So are the monochrome menu-bar template (S8), which the generator now provides as `template-18/36.png`, the title-bar mark (optional) and the Windows `.ico` on a Windows build machine.
- **Reconsider when** the generator runs on Windows, or a Tauri API sets the running app's Dock icon.

## ADR-039 · Long actions as nu9ve-action/1 records, and the shared state roles — accepted (2026-11-27)

`nu9ve-interaction-v1` §7 now requires that an action longer than a couple of seconds is shown with one bar for the whole action, read from a `nu9ve-action-v1` record. Import, re-analysis and stem separation did not meet it: import showed a spinner, stems a line of text.

- **Where the record lives.** curado has no persistent engine process speaking `nu9ve-engine` frames: its engine runs inside the app. So `action_progress` is a Tauri command with the contract's parameter and reply, and records live in memory in `action.rs`. The action and the reader share a process, so no read sees half a record. A finished record is kept 10 minutes (§2). A dropped `Meter` closes its record as `failed` with `internal_error`, never `complete` (§3.5).
- **Heartbeat.** One thread beats every running record every 4 s (§3.3 asks for at most 10 s). It stops when nothing runs. A step that is slow but alive keeps a fresh `updated_at`; in this process a dead action and a dead reader are the same event.
- **Who names it.** The frontend gives each launch a `progress_id` (`<action>-<UTC stamp>-<n>`). `import_media` starts its action only after the file picker returns files, so closing the picker leaves no record.
- **What each action reports.** Import: `listing`, then `analyzing` one file at a time in `files`, the file in hand, a log line per file (`imported`, `duplicate`, `relinked`, `skipped`, `failed`) and cancellation between files. What was imported before a cancel stays, and `cancelled` says so. Re-analysis: one item, not cancellable. Separation: `unit` `work` with five `phase`s (preparing, loading the model, separating, writing, storing). Its cancel goes through `stems.cancel()`.
- **The view.** `src/lib/action.ts` ports the reference's record check and client view and passes `data/action-examples-v1.json`. `ActionPanel` shows the compact size (one row per action, newest first) and opens the screen size from a row. Success leaves after 6 s; warnings, failures and cancellations stay until dismissed. A failure offers «Reintentar», which launches again under a new id.
- **Separation fraction** (added the same day). `separate.py` wraps `tqdm`'s `update` and `close` on the class, so every bar both engines open reports, however they import it; a bag of models counts one bar per model. A report can never fail the separation. Rust weights the phases (separating 80 %) into one measure of 1 000.
- **Outside the window** (added the same day). A title-bar chip, the Dock or taskbar progress (`setProgressBar`) and one informational attention request when an action ends unseen. Two window permissions were added for this, nothing else.
- **Not done.** A system notification: `nu9ve-notifications-v1` requires a channel with its own permission, settings and limits, and the notification plugin would be a new dependency, so it waits for a decision. Also the completion sound and the per-skin animation. The old `stems:progress` event stays as the library's own line while the panel reads the record.
- **State roles.** The shared `warning`, `info` and `warningSoft` roles become `--warning`, `--info` and `--warning-soft`. `--danger` and `--success` now start from the suite's semantic colors mixed 12 % toward the text, as `nu9ve-theme-v1` §2 requires, instead of curado's own hexes. They still hold 4.5:1 on every ground. The default dark danger moves from `#f0af9d` to `#ed7b74` (the Windows installer palette follows) and success from `#a9caa0` to `#53ae74`. `SUITE_ROLE_TOKENS` in `theme.ts` is the role-to-token table, tested against every style.
- **Reconsider** when curado grows a separate engine process (the record then goes through `nu9ve-fs`), or when the worker can report Demucs' progress.

## ADR-038 · Loudness, musical analysis and the stems process from nu9ve/core — accepted (2026-11-27)

The suite extracted three pieces curado had of its own, and this session adopts them from the pin `6d1d85a`.

- **Loudness.** `loudness::integrated` is now `nu9ve-loudness`'s BS.1770-4 meter, so every nu9ve app reads the same number from the same PCM. The old meter used RBJ cookbook biquads for the K-weighting and read low: on synthetic noise, a kick and bass and a 1 kHz tone at 44.1 and 48 kHz the shared meter reads 0.07 to 0.26 LU higher, inside the 0.04–0.3 LU the suite measured on its 23 fixtures. Loudness is measured on each load and never stored, so no saved value mixes the two. **Auto gain** keeps its −14 LUFS target: a track can now be turned down up to about 0.3 dB more. The real-time limiter and its true-peak detector are unchanged (the crate's detector came from it).
- **Musical analysis.** `beat.rs` and `music.rs` moved to `nu9ve-music` unchanged; the crate's sources are curado's, byte for byte apart from formatting. `ANALYSIS_VERSION` stays 3, so no stored grid or key is recalculated. Their 13 tests live in the crate.
- **Stems on macOS and Linux.** The separation worker runs under `nu9ve-jobs`: its own process group with a watchdog that is curado's executable started with `--curado-job-watchdog` (routed in `main` before Tauri, so the single-instance plugin never sees it). Cancelling sends the group SIGTERM, then SIGKILL after 5 s; if curado dies, even by SIGKILL, the watchdog's lifetime pipe closes and the whole group goes, Demucs' children included. The worker gets `--group` and stops watching its stdin, which is now closed. Its stderr goes to `worker.log` in the job folder, which goes with the folder. **Windows** keeps the previous runner (watching curado's process): the crate is empty there.
- **Tests.** The lib test binary is the watchdog in tests: its arguments pick a test (`stems::tests::job_watchdog`) because libtest refuses unknown options.
- **Dependencies.** Three path dependencies on the pinned copy; Cargo.lock gains only those entries (serde 1.0.229 and serde_json 1.0.154 were already locked).
- **Reconsider** the stems runner on Windows when the suite has a Windows supervisor, and auto gain's target if listening shows the change.

## ADR-037 · Controllers are explored by what they send, and known ones ship as presets — accepted (2026-11-17)

MIDI read Note On and 7-bit CCs only, learned the first message it saw and needed connecting by hand at each launch. A Pioneer DDJ-SB captured on Windows showed why that is not enough: every fader and knob is 14-bit, jogs and browse are relative encoders in two encodings, an FX knob repeats itself on three CCs, and both tempo faders move by themselves.

- **A crate of its own.** `crates/midi` (`curado-midi`) reads messages, detects kinds of control and holds presets, without Tauri or the engine, like `curado-audio`. Its only dependencies, serde and serde_json, were already in the lockfile; midir is a dev-dependency for the probe. `src-tauri/src/midi.rs` keeps ports, bindings and engine actions.
- **Learning binds a gesture, not a message.** Everything sent until the controller is quiet (400 ms) or every held note is let go is classified: 14-bit pairs, mirrors, button, absolute or relative and which encoding. The binding stores the kind, so the person never says what a control is. A 3 s baseline with nothing touched marks noisy controls.
- **Presets are JSON a person can write from a capture**, matched by port name, with evidence, notes and a `verified` flag per control. A test replays a capture fixture and requires the preset to agree with it. The DDJ-SB is the first.
- **A noise gate, not a filter.** Lone messages count only past a dead band; messages in a movement always count. Measured on the capture: the tempo preset's 0.8% passes 35 of 152 noise messages and 228 of 230 moved by hand. A filter would add latency to every fader.
- **MIDI's own actions** stay outside the engine: `jog` chooses scratch or bend from touch, `listMove`/`listLoad` reach the interface as `midi:local`. Everything else is the same `Action` contract as keyboard and screen.
- **The remembered port reconnects** within 2 s of appearing, by listing ports from the MIDI worker. It never opens a port the person did not choose.
- **Bindings left the 20 Hz snapshot.** A preset brings about a hundred; they are read on request with a version counter.
- **Reconsider** the gesture rules when a controller is misread (replay its capture), the gate when a fader is still too noisy or feels stepped, and port-name matching when two models share a name: the MIDI identity request is the next step.

**2026-11-22 update.** curado adopted `nu9ve-midi` v0.1.0 from the suite pin
`1114e0244f49`. The portable reader and DDJ-SB physical profile are shared.
The app keeps the action mappings, output initialization, native input ports
and saved binding format. See [suite adoption](SUITE.md#curado-adoption).

## ADR-036 · Text, state and selection colors hold their contrast on raised surfaces too — accepted (2026-11-16)

A palette audit against [nu9ve-theme-v1 §2](../vendor/nu9ve-core/contracts/nu9ve-theme-v1.md) found gaps the matrix did not cover: muted and accent text on raised and hover surfaces (down to 3.25:1), fixed danger and success colors (down to 3.46:1), selection tints under 7:1 for text and deck B under 3:1 in a few combinations.

- **One list of grounds.** `palette()` checks text roles against the sheet, the chrome, raised, hover and input surfaces, not only the first two. `accessibleOn` moves a color toward the text polarity just enough.
- **States are derived.** Danger and success keep their hues and move toward the text polarity until they reach 4.5:1 on every ground and, for danger, on its own background. They never take the user's accent.
- **Tints yield to text.** Raised, hover, accent-soft and deck-b-soft start from their old amounts and get fainter only when text would drop under 7:1.
- **Deck B may shift.** It keeps its hue and only moves toward the text polarity when it is fainter than 3:1 on the sheet. The user's accent is never changed.
- **Cost.** With the default color, 70 of 1 290 tokens change across styles and modes; in dark curado, muted, secondary and accent text are lighter. The Windows installer art was regenerated from the same palette. Verified by tests only: nobody looked at it, by the maintainer's preference.

## ADR-035 · Durable XML export through nu9ve-fs-v1 — accepted (2026-11-16)

The rekordbox XML export wrote a temporary file and renamed it without syncing the data or its folder, so a power cut or an unplugged drive could leave a short file after the rename. The suite plan names curado as the third user of [nu9ve-fs-v1](https://github.com/nu9ve/core/blob/77342dc888a87b974254a832533127a322f5aa9a/contracts/nu9ve-fs-v1.md).

- **Pinned, not copied.** `rust/nu9ve-json` and `rust/nu9ve-fs` join `vendor/nu9ve-core.paths` at the same commit (`c5be0f7`); `src-tauri` uses them by path, like Clipper. Their exact dependencies (libc 0.2.191, windows-sys 0.61.2, serde_json 1.0.154, sha2 0.10.9, tempfile 3.27.0) were already in `Cargo.lock`: the lockfile only gains the two crates.
- **`vendor` is excluded from the workspace.** Path dependencies inside the workspace folder become members otherwise, and `cargo fmt --all` could rewrite the pinned copy.
- **Full sync**, the suite's default: `F_FULLFSYNC` on macOS, with `fsync(2)` where the file system refuses it. The export has no Python twin to match.
- **Two messages.** A failure before the rename keeps the previous XML and says so; a failure syncing the folder after it says the new file is in place but not confirmed on disk.
- **Not yet:** the stems manifest and job files (`stems.rs`) still write directly. They belong with the stems supervisor (`nu9ve-jobs`).

## ADR-034 · A Windows installer with curado's identity: own NSIS template, generated art, never ends a running app — to be replaced by ADR-060 (2026-11-11)

The maintainer asked for an installer that looks and talks like curado, in the fewest steps, and that can serve as the example for the other nu9ve apps. See [The Windows installer](INSTALLER.md).

- **Own NSIS template, kept close to upstream.** `src-tauri/windows/installer.nsi` is the template of tauri-cli 2.12.4 (tauri-bundler 2.10.4), taken from the CLI binary already on disk, with every change marked `curado:`. Configuration alone, which [the suite proposal](SUITE-WINDOWS.md) suggested first, can add images and languages but cannot color pages, remove one, or change what happens to a running app. A Tauri upgrade is now a three-way merge of this file; `installer-check.ts --template` compiles any template with this project's values.
- **One file, not a Setup program around it.** A shaped window like nüün's Setup would need a second executable that runs this installer silently and cannot show real progress. NSIS already gives a 4 MiB file, silent mode, per-user install and an entry in Settings → Apps. The shaped Setup stays possible later.
- **Fewest steps.** Welcome, progress, finish: two clicks. The directory page is gone; the welcome page shows the folder and can change it on a first install, and `/D=` still works. An upgrade installs over the old version without the maintenance page, as `/UPDATE` and passive mode already did; the same version or an older installer still get that page. On the same version, choosing "uninstall" now removes the app and ends; upstream carried on and installed it again, which is not what the choice says.
- **Never ends a running app.** Upstream's `CheckIfAppIsRunning` calls Restart Manager's `RmShutdown` with `RmForceShutdown`, after a prompt with a window and with none in silent mode. That breaks the rule of never forcing an open instance to quit or interrupting audio. `NU_REQUIRE_APP_CLOSED` only asks whether the executable is in use: with a window it waits for the user, and silent and passive runs stop with exit code 2. A silent update of an open curado therefore fails on purpose.
- **Theme from the app, by generation.** `scripts/installer-art.ts` writes the bitmaps, `palette.nsh` and the display font from `palette(DEFAULT_THEME)`, `dither.ts`, `LOGO_CELLS` and Fontsource's Jersey 15, and a test fails when a committed file differs. Jersey 15 is rebuilt as TrueType from its WOFF because GDI does not load WOFF; the font and its OFL license are unchanged, and it is registered for the installer's process only.
- **System colors in high contrast.** Every colored control goes through one macro that uses Windows' own pair there. `SetCtlColors` takes fixed values, so the choice is made at run time per control.
- **Two things outside documented contracts, both optional.** The `DarkMode_Explorer` button theme, and a dialog background through `SetCtlColors`. If either stops working the installer is plainer, never unreadable: text and background are always set together.
- **`/DEMO`** walks every page and writes nothing, following the suite's rule that a Setup without a payload is a labelled demonstration. It is how the pages can be reviewed and pictured without installing.
- **Publisher `nu9ve`, homepage `nu9ve.xyz`.** They are who makes curado and what Settings → Apps should say. The install folder was remembered under `HKCU\Software\curado\curado`; it is now under `Software\nu9ve\curado`, the old value is read once and removed after a successful install. An MSI of 0.1.0 with publisher `curado` is no longer detected for migration; none was distributed.
- **NSIS is the Windows bundle.** `tauri.windows.conf.json` sets `targets: ["nsis"]`. The MSI installed per machine with administrator rights and none of this; `bun tauri build --bundles msi` still makes one.
- **Spanish first, English on an English system**, with no language dialog: one step fewer. Every text exists in both, by test.
- **Font notices.** The five bundled families' OFL texts are now in `licenses/fonts`, installed with the app.
- **No new dependency.** NSIS 3.13 and its plugins are what Tauri already downloads; the kit uses only the System plugin and documented Win32 calls, apart from the two items above.
- **Reconsider** when Tauri is upgraded (merge the template), when a signing certificate exists (`signCommand`, and the uninstaller is signed too), when the suite's shared repository exists (`installer-kit.nsh` and the check move there), and if the pages turn out to need more than Modern UI can draw.

## ADR-033 · Windows as a build target: thin native adapters, Unix-only tests stay Unix-only — accepted (2026-11-06)

The maintainer asked to install curado on Windows and to find which native layers were missing. The shared code already compiled; what was missing were the places that call macOS tools by path, plus tests and checkout settings that assumed Unix.

- **Adapters, not a platform layer.** `identity.rs` gets Windows versions of the three functions that shell out on macOS: `volume_root` (a drive letter `D:` to `Z:`, the same letters `devices::mount_points` lists, spelled as the path spells it so `strip_prefix` matches), `read_volume_id` (the volume serial number from `GetVolumeInformationW`, which, like a VolumeUUID, changes on reformat and not on a new letter) and `free_bytes` (`GetDiskFreeSpaceExW`, space available to the user). Before this, Windows returned nothing: the room check for stems always passed and a returning drive could not heal by id. Added dependency, Windows only: **windows-sys 0.61.2** with `Win32_Storage_FileSystem`, already in `Cargo.lock` through Tauri and CPAL with that feature, so no new crate is built.
- **Stems find a Windows venv** at `Scripts\python.exe`, and `USERPROFILE` stands in for `HOME`. FLAC compression stays macOS only (`afconvert`); Windows keeps WAV, which the existing fallback already did.
- **Tests that need Unix say so.** Tests that drive a `#!/bin/sh` stand-in process (stems, camera helper) are `#[cfg(unix)]`, following `devices.rs`. The rekordbox location test checks Windows drive syntax on Windows instead of a Unix path, which Windows reads as drive `a:`. Windows gains tests for its own volume root, serial and free space.
- **LF everywhere.** `.gitattributes` pins LF, because Git for Windows defaults to `core.autocrlf=true` and every Prettier check then failed. `.prettierrc.json` records the style the code already follows (single quotes, width 100), which had lived outside the repository.
- **No output at launch starts by itself; a lost one does not.** Found on a Windows machine with nothing in the jack. With no engine at all there is nothing to interrupt, so a watch tries the default output every 2 s. With an engine, even a failed one, recovery stays manual to avoid an unexpected route change. ADR-062 supersedes the original behavior of unloading all slots.
- **Modifier names follow the platform.** `⌥`, `⌃` and Option on macOS; `Alt` and `Ctrl` elsewhere, as the keys print them. `⇧` everywhere. Without a document the macOS form stays, so tests and documentation pictures are unchanged.
- **Stems on Windows use Demucs on PyTorch, set up like the Mac one.** `scripts/setup-separation.ps1` with `uv`, pinned in `scripts/requirements-separation-windows.txt`: demucs 4.0.1, torch 2.15.0 (CPU wheel from PyPI), torchaudio 2.11.1 and numpy 2.5.4, the versions resolved and verified on 2026-11-06. The worker reads curado's float WAV itself rather than through `torchaudio.load`, which since torchaudio 2.9 needs torchcodec and FFmpeg; keeps models under curado's cache through `TORCH_HOME`; and uses CUDA when torch has it. On Windows it watches curado's process handle, passed as `--parent`, instead of reading standard input, which deadlocked numpy's DLL load; Unix keeps standard input. Python starts with `CREATE_NO_WINDOW`. FLAC stays macOS only.
- **No Windows installer script yet.** `bun tauri build` already produces a per-user NSIS installer. A `desktop:install` equivalent with running-instance checks is worth it only once the app has been used on Windows. Superseded in part by ADR-034: the installer itself now checks for a running instance and never ends it.
- **Reconsider** when Windows needs more than these calls (device change notifications, power events, ASIO): then a `platform` module per OS is clearer than `cfg` in each file.

## ADR-032 · One library of pieces, identity apart from location, stems as a cache — accepted (2026-10-31)

The maintainer wanted to collect samples, loops and stems, tag and find them quickly, keep them relinkable when files move, and later coordinate with nüün, with no duplicates or files nobody needs.

- **One library, not a second one for samples.** Tracks, loops and stems are rows of the same table, so favorites, playlists, search, tags and every load path work the same. A sample is a tag on any piece, because it is a use, not a type. The pads' quick select also filters by length, for pieces nobody marked.
- **Loops copy no audio.** A loop is its parent's path and a stretch, decoded and cut on load. Calling one plays it as a loop through its first cue, in the existing cue bank.
- **Uniqueness moved to indexes** (schema v4): one row per file for tracks and stems, one per stretch for loops, one per parent, model and stem. Saving the same thing twice returns the same row. Importing the same content under another path is reported and not added; if the earlier entry's file is gone, that entry moves to the new copy, keeping its cues and tags.
- **Identity apart from location.** Size and a fingerprint of both ends of the file, 256 KiB each, because hashing whole tracks from a slow USB took minutes in earlier measurements. Plus the drive's UUID and the path inside it. SHA-256 of the whole file only for stems curado writes, and it is recorded in their manifests. Added dependency: **sha2 0.10.9**, already in the lockfile through Tauri.
- **Relink proves or asks.** A drive mounted elsewhere heals by itself. A search takes a file back only with one candidate of matching size and fingerprint. Two copies, or an entry never fingerprinted, stay for choosing by hand, and a chosen file that does not match asks first. A disconnected drive is shown as such, not as lost.
- **Stems are a cache with a limit.** Python stays out of the bundle and is found where it already is, so SoundShop's half gigabyte is not installed twice. Nothing downloads until a separation is asked for. A job works in a temporary folder that always goes, including after a crash; checks count, length, names and values; and stored files appear in the library together in one transaction. FLAC through `afconvert` takes about 38 % of the WAV on a test tone. One gain turns a whole set down if needed, so the stems still add up.
- **An exception to "never delete files", and only this one.** Removing a stem deletes its file, since curado made it. That needs both the flag in the database and a manifest beside it listing the file, so nothing of yours can qualify. Past the limit, the oldest stems nobody marked go first; a favorite, tag, playlist, bank, saved loop or deck holding one keeps it. A separation already complete costs nothing to ask for again.
- **Collections are saved searches,** so they cannot go stale or repeat tracks.
- **nüün is left for later, with the door open.** Same vocabulary of volume ids and SHA-256, and a manifest beside each set of stems. Reading its catalog, and telling it what curado depends on, is future work on its own. curado needs nothing from it.
- **Stems live on a deck, muting vocals as it plays, are also later:** four synced voices per deck is an engine change with four times the memory.

## ADR-031 · Stutter and Recycler, more surfaces, and a third axis and a third source for the camera — accepted (2026-10-31)

The maintainer asked for more effects on the XY surfaces, distance as a third axis, hands and face at once for three separate effects, and an effect like Denon's Recycler or a beat stutter.

- **Stutter and Recycler are Beat FX,** so channels, master, pads, MIDI and surfaces all get them. Stutter strikes a slice on each division with air between, taking a new one every four hits so it follows the track, unlike Roll, which holds one. Recycler cuts recent audio into slices of the division and plays earlier ones out of order, a quarter of them backward, crossfading to the live signal at each seam.
- **The name is an interpretation.** A search did not turn up what Denon's Recycler does, so this is built from what the name suggests, and should change if the maintainer finds it behaves differently.
- **New DSP review.** Parameters: depth uses the unit's smoothing, and a division change applies at the next slice. Latency: none. Bypass: the existing test covers every kind, and it passes the input exactly when off. Denormals: no feedback path. Allocation: 8 s is preallocated per unit for Recycler, about 9 MB for three, and the audio allocation audit runs over every kind. Budget: on all three units at once at 256 frames, about 5.6 % median, the same as no effect, measured off a real-time thread.
- **Surfaces gain STUTTER, RECYCLE, GATE and PITCH,** each picking its effect and turning it off on release. Unlike Trigger FX they leave that effect selected on the channel's dial.
- **Nearness is relative.** A hand's z starts at 0.5 where the pinch began, since apparent size varies by person, camera and distance. Vision gives no depth here, only size, so turning the hand also moves it. It moves a filter or echo, or nothing, per surface, and a surface already on those leaves them alone. Mouse and touch have no third axis.
- **`TODO` runs hand and face detection together,** about twice the Vision work at the same 15 a second. The face is a third source with its own effect: leaning in plays it, with x for division, y for level and nearness adding depth. It goes to the one channel being worked as a second effect, or to the master with none or both, and never takes a unit a hand is playing on. Losing sight of it lets go through the same path as everything else.
- **Fixed on the way:** the camera panel drew hands by their surface position after each got its own half, so they appeared in the wrong place.
- **Not verified:** all of it was driven by invented frames, so whether nearness feels controllable, whether pinch and lean interfere when used together, the CPU cost and how the effects sound are unknown.

## ADR-030 · Loop cues in one bank, an effect while held, a mixer under Option, keys in color — accepted (2026-10-31)

The maintainer asked for hot cue loops, an effect like Release FX that follows pressure without stopping the track, a third row of pad modes for curado's own, keyboard shortcuts for the mixer, and a quicker read of each deck's key and distance.

- **Loop cues share the A–H bank,** because rekordbox's do: a hot cue either has a loop or does not, and rekordbox exports and reads them that way. Saving during a loop now keeps the loop, in any mode and from the keyboard, as its pads do. **LOOP CUE** adds what is missing: an empty pad saves the loop playing or, without one, a new one from here with the last length, without entering it so the track carries on.
- **TRIGGER FX replaces the hidden PAD FX.** It reuses the channel's Beat FX with its existing smoothing, so no new DSP or callback work. Pressing starts at a gentle 35 %, more pressure or an upward drag reaches 100 %, Shift keeps it on, and letting go stops the effect but never the track. The unit's kind and level return after two seconds so a tail is not cut, or at once if it was already on.
- **Held pads listen on the window.** In a check, a pad lost its pointer capture during a drag and never heard the release. Rolls and Release FX pads had the same path and could have stayed stuck, so all of them now use the window.
- **Option, not Control.** Control with these letters already deletes cues and jumps, and a chord aimed at a control must never do that by accident. Hold Option, tap a control's key, then arrows, which keep working until Option is let go, so several moves need no re-aiming. ↑ is top, ↓ silent, ← → center, Shift ↑ ↓ steps. Each hand reaches its own deck, with the outer column down the EQ. The fader's ↑ stops at unity, since its real top is over 5 dB louder, and Shift reaches it. Badges appear only while Option is held, and the side panel's keyboard tab lists them. They are not remappable yet.
- **A key is a color and a difference.** The chip's color follows the Camelot wheel so neighbours look alike, and its number and letter stay readable. It reads what actually sounds, with transposition and, without key lock, tempo. Under it, the semitones to reach the other deck's wheel number, the shorter way: green when mixing already works, amber when it clashes, and = when it fits. Pressing applies it without touching key lock; Shift goes the other way, as −7 for +5.
- **Not verified:** pressure on real hardware, how a transposed track sounds at these distances, and whether colors and pads read well at a real session's distance. Option chords depend on the keyboard's own limits.

## ADR-029 · The keyboard belongs to the mix, a loop takes one press, lists sort by column — accepted (2026-10-31)

The maintainer found that dragging or touching a control stopped the keyboard, and asked for auto loops without marking IN and OUT, in the empty stretch above the decks, and for sorting lists by column.

- **Why it stopped.** Knobs and sliders took focus when pressed, and the global handler ignored keys whenever a slider had focus, so one touch ended the keyboard until focus moved. A focused menu did the same.
- **Who owns a key.** Text fields keep every key. A control reached with Tab keeps the keys it works with, Space, Enter and arrows, so the app stays usable without a pointer. Focus left by a click claims nothing, and list rows never claim arrows. Pressing anything but a field releases what held focus, even where a press takes none.
- **Not `:focus-visible`.** The first version used it, and broke the list: browsers turn it on for whatever has focus at the first key pressed, so a clicked row took the arrows, which then only scrolled, and Shift with an arrow did nothing. curado now tracks walking with Tab itself: Tab sets it, a pointer press clears it.
- **A modifier during a drag.** Shift can be there for fine movement, so while a pointer is down, a key with a modifier that means nothing acts as the plain key. A combination that means something, such as Shift + 1, keeps its meaning. Outside a drag, unknown combinations still do nothing.
- **`autoLoop` is an engine action,** not interface logic, so MIDI Learn gets it through the same contract. It starts a loop of the last length from the current position, or leaves the one playing. Unlike reloop, pressing again later starts from where the music is.
- **A new length keeps the start.** `loopBeats` on a playing loop now resizes it from its in point, for pads as well, since restarting it where the read head happens to be would move the loop off what was being looped. It only makes a new one if the new length does not fit. `loopScale` with no loop sets the next loop's length, within the pads' range.
- **Keys:** `B` and `N`, with Shift shorter and Control longer. A layout saved earlier gets them where they are free.
- **The load section moved up.** It hid deck 2's IN and half of OUT, and nothing had checked for that. `check:input` now asks the page whether each console control is on top at its center.
- **Sorting belongs to the view, not the list.** A click on a column sorts, the next reverses, the next returns to the list's own order, and in the player **#** does too. Text ignores case, numbers inside text count as numbers so 10A follows 9A, and unknown values stay last both ways. A playlist's saved order is never changed. The choice is shared by all lists and kept between launches. Arrows, the selector and **Play selection** follow what is shown, including a search, which the arrows ignored before.
- **Pictures with invented tracks,** at the maintainer's request for screenshots: they show the real interface with a stand-in engine, labeled as such, instead of anyone's library. The harness stays in `scripts/preview/` so they can be remade. Native dragging with the OS, a real keyboard's key limits and WebKit's own `:focus-visible` are not exercised by Chrome.

## ADR-028 · Covers from rekordbox first, taps per input, a picture under the XY — accepted (2026-10-31)

The maintainer asked for covers in the track lists, haptics by kind of control with finer movement under pressure, and a faint camera image inside the XY surfaces.

- **rekordbox's picture before the file's.** On the maintainer's USB, 2 of 250 sampled MP3s appeared to embed a cover, while 1,131 of 2,800 exported tracks name a picture in `PIONEER/Artwork` and 1,120 of those exist. Those files are small and need no audio file opened. So `export.pdb`'s artwork table comes first and Symphonia's reader of embedded pictures second. The path comes from the stick, so it must resolve inside the drive and be an image.
- **A library id still has its picture.** A track from a drive plays by library id, so `artwork:<id>` keeps the path, refreshed on every import. If the drive is gone there is just no cover. The interface asks by id, never by path.
- **Thumbnails, not originals.** The interface reads covers only as they scroll into view, two at a time so a USB is not kept busy while a track loads, drops what scrolled past, and keeps up to 600 small JPEGs in memory. Tracks without a cover are remembered too. The pattern from the track id, always dithered, is what shows otherwise.
- **`NSHapticFeedbackManager`, without a dependency.** One command over a raw `objc_msgSend`, doing nothing elsewhere. Each input maps its own passages: an end is `generic`, an origin or center `alignment`, a step `level`. Knobs have 24 steps, sliders 16, and dials, Beat FX steps, the XY grid and platter dimples have theirs. Passing notches give way to one every 28 ms, since a fast drag crosses many. **Toques** turns them off.
- **Pressure means finer, up to 4×,** as Shift does, and they multiply. Each move counts by the factor at that moment, so pressing harder never jumps a value. A slider normally follows the pointer, so once fine it moves relatively until released. It reads `webkitForce`, which reports 1 at a click and 2 at a force click.
- **Overlay as a third state.** **VER** shows the picture in the panel, **XY** shows each side faintly inside its surface, and neither is on by default. The picture needs the same lifecycle as **VER**, so nothing else starts it. It is placed so a hand lands under its point, which stretches it horizontally. Being true to the point mattered more than the proportions.
- **A hand owns its half.** Each half of the view is now a whole surface, so a hand reaches all of it without crossing into the other's, and the overlay shows exactly that half. The preview went from 160 to 320 pixels wide, since half of it fills a surface.
- **Not verified:** taps and `webkitForce` were not felt on a Force Touch trackpad, and a Magic Mouse has no haptic hardware, so nothing can happen there. The overlay has not been seen with a real camera. By the maintainer's standing preference, no visual review was done of this work.

## ADR-027 · Camera tracking in a process that can be killed — accepted (2026-10-30)

The maintainer asked for hand and face tracking as an option, with the camera released whenever it is not in view and recovered cleanly.

- **A helper process, like the Metal window.** Stopping kills it, which frees the device whatever capture is doing, and a crash cannot reach the app or audio. Its input closing ends it too, so it cannot outlive curado holding the camera.
- **Apple Vision, on the device.** No dependency, nothing remote. Images never leave the Mac and are not stored. The preview is a small JPEG sent to the interface only while **VER** is on, because a preview nobody looks at is wasted work.
- **On only while asked, on this screen and in front.** Off on every launch, not saved. Leaving Mix, closing the console, hiding the window or switching to another app stops the helper; native code also stops it on losing focus, in case the interface does not get to run. Coming back starts a new one. This means tracking does not run with another app in front, which is the point.
- **Recovery by starting fresh,** with backoff from 1 s to 10 s, when the helper dies, the device disconnects or the session fails. A denied permission or a missing camera does not retry, and the interface says which.
- **A gesture never stays on.** Losing sight for 300 ms, a helper dying, or a stop all release to neutral through the same path as lifting a finger.
- **Gestures:** a hand moves its own side's XY and acts only while pinching, since a hand in view is not a decision; pinch has hysteresis. A face moves XY 1 and acts on leaning in. Both are guesses at what will feel right, not yet tried.
- **Not verified on a real camera:** the lifecycle is tested against a stand-in process, and the interface against simulated frames. Publisher signing with the hardened runtime would need the camera entitlement. An ad hoc rebuild can make macOS ask permission again.

## ADR-026 · Keys by hand, a cue bus, and panels beyond the hardware — accepted (2026-10-30)

- **Each hand is a deck, and a modifier keeps one meaning.** Shift is the second function, Control the destructive or further one, Option the samples. Command stays the system's. The list moves with arrows, including a drive's, since that is where tracks come from. Toggles flip what the engine reports, because a key only knows it was pressed. A saved layout from before is left stored but not used.
- **Keys go through the same actions as everything else,** except moving through a list, which only the interface knows about.
- **Badges read from the bindings,** so remapping updates them, and they come from what a control already declares for feedback.
- **Keys hit hot cues whatever the pad mode.** Making them press the shown pad needs the mode in native code. Left for later.
- **A cue bus on outputs 3 and 4.** Touch Preview means nothing without it, and it also gives the channel CUE, MIXING and LEVEL a function, on any device with 4 or more outputs. A stereo output has nowhere to send it, so preview plays at half level through the speakers and says so, since that is useful at home and dangerous in front of people. **Not tried on a real interface.**
- **Release FX stop the deck,** except Build Up and Ducking, which last while held. Echo Out turns on the channel's echo, cuts the track after half a beat and puts the unit's settings back six seconds later.
- **Phrases are an energy estimate in the interface.** The maintainer's USB has no rekordbox phrase data in 400 files checked, and without it there was nothing to validate against, so they carry no claim to know a real verse or chorus. They come from the waveform already loaded and need no storage.
- **XY surfaces use mouse and touch for now.** Their mapping takes a point from any source. Hand tracking would add a camera, a permission and native Vision code, so it is its own piece of work.

## ADR-025 · Tempo maps, decode limits and a position stream — accepted (2026-10-30)

- **Beat maps next to the one-tempo grid.** A track whose tempo moves carries every beat, from a rekordbox grid with more than 0.1 BPM of spread or, when requested, from analysis that follows the pulse in overlapping windows. Everything local (quantize, loops, jumps, FX clock) reads the beat around the read head. A correction by hand wins, since it is one tempo. Sync matches local tempos and adds a small pull, at most 1 %, because matching speeds alone lets beats wander.
- **curado's own detector only runs when asked, per track.** On 348 tracks of the maintainer's USB it answered yes on 27 %, even after being tightened from 47 %. rekordbox has a constant grid on all of them, so most of those are probably false alarms, and a wrong map would damage a good grid. rekordbox's own variable grids apply automatically.
- **60 Hz position, not extrapolation.** The S2 choice: only the two positions, only while a deck moves, drawn once per screen refresh. Nothing predicts, so invariant 2 holds and the display cannot lead the engine. When reports stop for 120 ms the full state speaks again. IPC cost has not been measured in the running app.
- **Files are outside data.** Decoding stops at 180 s, a decoder panic becomes an error for that file, damaged frames are skipped up to 500 in a row, and a sample rate out of range or changing partway is refused.
- **Key:** measured against rekordbox on 986 tracks of a USB, it now always answers instead of on a quarter of tracks. A filter on correlation was refusing most tracks. Limiting notes to 65 Hz–1 kHz and removing third harmonics took exact agreement on tracks not used for tuning from 31 % to 41–45 %, and fifths from 26 % to 15 %. rekordbox is a reference, and this USB's keys may come from other tools.
- **Phase, not changed.** Five other ways to choose the beat were compared on 524 tracks. The most promising cut half-beat errors on the tuning set but not on the rest in the real pipeline, so it was reverted. About 11 % of same-tempo tracks still disagree by half a beat and 10 % by a quarter, with nothing to say who is right, so the grid editor gained a **½ beat** button.
- **Cues at 0:00 sit a microsecond in.** Zero means "no cue" in every store, in exports and in the interface. A sentinel changes nothing else and needs no migration.

## ADR-024 · The console follows the hardware's plan — accepted (2026-10-30)

The maintainer rejected an arrangement that only resembled an all-in-one, sent the product page, and asked for platters always present and playable. The console now follows the official [hardware diagram](https://downloads.support.alphatheta.com/software_info/all-in-one-dj-systems/XDJ-RX3/XDJ-RX3_HardwareDiagram_rekordbox_E1.pdf), with control positions measured from it.

- **Plan copied, identity not.** Layout, control names and their order follow the hardware, which the maintainer asked for explicitly. Logos, photos and artwork are not used, and the brand printed is curado's. Commercial distribution would still need the brand and design review noted in Mixer views.
- **Fixed coordinates, scaled as a whole,** like the object it follows. Below half size the console scrolls in its panel.
- **Platters always, and they behave like platters.** The top scratches with VINYL on and bends with it off, the edge always bends, a scroll gesture bends, and a stopped record moves under the hand. A click no longer plays or pauses here, since the hardware's platter does not.
- **Pads as printed:** HOT CUE, BEAT LOOP, SLIP LOOP, BEAT JUMP, and with SHIFT or their second label KEYBOARD, KEY SHIFT, PAD FX and SAMPLER. An empty hot cue pad saves, a saved one calls and SHIFT deletes.
- **Sound Color per channel stays,** which the maintainer asked for and the hardware does not do: each button applies to both channels, and its 1 and 2 to one.
- **What has no hardware function here stays visible and labelled unavailable:** mic, AUX, input switches, booth, headphones and channel cue. They need input and output routing that cannot be checked without that equipment.
- **curado's own tools moved to the side panel:** LP/HP, beat echo, grid and key editing, linked transport and the full mixer.
- **Differs on purpose:** MEMORY and DELETE act on hot cues because memory cues are not in the transport yet; KEYBOARD transposes and plays hot cue A; Release FX, X-Pad, Touch Preview and phrase display do not exist.

## ADR-023 · Effects per channel, and a transparent path — accepted (2026-10-30)

The maintainer asked for the RX3's missing effects and functions, with different effects on different channels, plus the audio quality items.

- **Each channel owns its effects.** Hardware shares one Sound Color selection and one Beat FX unit. Here each music channel has its own color effect, and CH 1, CH 2 and master each have a Beat FX unit, so they can differ and run at once. One panel edits the unit it shows.
- **Signal path:** trim, EQ, LP/HP, color, fader, echo, beat, then crossfader, master unit, master, limiter. Color goes before the fader and beat after it, as on a mixer, so a closed fader still lets a tail ring out.
- **Effects implemented:** Space, Dub Echo, Sweep, Noise, Crush, Filter; Delay, Echo, Ping Pong, Spiral, Reverb, Trans, Filter, Flanger, Phaser, Pitch, Slip Roll, Roll, Vinyl Brake, Helix. Original algorithms named for what they do, based on public descriptions. Their sound was not compared with hardware.
- **Real-time rules:** every buffer is written once at creation, so the callback neither allocates nor takes a first-write page fault; work per frame is fixed; the allocator audit covers every effect and transport mode. Selecting Reverb clears about 120 KB, which is bounded and only happens on a command.
- **A centered EQ leaves the path.** Linkwitz-Riley crossovers give a real kill and a flat sum, but even flat they spread an attack in time: transport tests caught a first sample at 0.18 instead of 0.3. So bands at unity bypass them and transients stay sample-exact. Moving a band crossfades them in over about 5 ms. LP and HP bypass the same way.
- **Sinc instead of linear interpolation:** 24 taps, Kaiser window, six tables by read speed so nothing folds back above the new Nyquist. A sample read in place at normal speed is untouched. Tables build before the first callback, and reading them takes no lock.
- **Auto gain defaults to off,** because changing levels unasked would surprise anyone who set them by ear. BS.1770 loudness is measured on the loading worker; it moves a track to −14 LUFS, within ±12 dB, and the limiter still catches peaks.
- **Slip uses a silent shadow position** that advances at normal speed during a loop, reverse, scratch or roll, and the return uses the existing crossfade. Key lock gives way to plain playback in reverse, scratch and brake, since a stretcher cannot follow them, and returns afterwards.
- **Not attempted: headphone cue, SOURCE and booth.** They need a second output and device routing that cannot be verified without that hardware, so these controls stay labelled unavailable.

## ADR-022 · Mixing as a fixed screen — accepted (2026-10-30)

The maintainer showed the console cut off by a scrolling page, with the library far below, and asked for a fixed view with internal scrolling and a compact sidebar.

- **Nothing scrolls but lists.** In Mix the sheet stops scrolling. The console fits its panel through the existing scale, and the panel's lists and tools scroll inside themselves. Below 0.65 scale the console scrolls in its own panel, because controls that small stop being usable.
- **Console left, side panel right,** with a draggable divider. Tabs hold library, tools and keyboard. The panel collapses for a mixing focus. An earlier version also let the platters be hidden; the maintainer asked for them always, so that option is gone (ADR-024).
- **The rail is per mode:** on by default in Mix, off in Player, since mixing needs the room and listening does not. Playlists show two letters because many lists sharing one icon cannot be told apart. A source selector in the panel reaches everything the rail abbreviates, including a drive's nested playlists.
- **The footer's playback row is hidden in Mix,** since the decks already have transport.
- **Preferences stay in local storage,** like the existing layout choice, because they are one viewer's conveniences. Each field falls back on its own if the stored data is old or wrong.

## ADR-021 · rekordbox.xml export, conservative by default — accepted (2026-10-30)

The maintainer wanted cues set in curado to reach rekordbox. `rekordbox.xml` is the documented route, needs no reverse engineering and leaves the decision to import with the user. It has **not been imported into rekordbox yet**: everything below about import behavior comes from third-party documentation and needs the maintainer's confirmation.

- **Destination from a native dialog.** The interface cannot name a path. The file is written through a temporary file and a rename, so a failure leaves any earlier export intact. Nothing is written to a drive unless the user picks it.
- **Only what has something to say.** Third parties report that importing a track overwrites its cues, grid and tags in rekordbox. So the collection holds tracks with cues set or edited here, or a grid corrected by hand, plus tracks in curado playlists. A drive's track nobody edited is left out, because resending it could undo newer work in rekordbox.
- **Estimated grids and keys are not sent.** Only `manual` corrections are. An estimate would replace rekordbox's analysis, and a one-tempo grid would flatten its variable ones.
- **Unknown fields are omitted, not written blank,** because curado never sees comments, genres or ratings. The placeholder artist is not sent either.
- **Stale styles are dropped.** A color or label describes the position rekordbox saved it for, so it goes away once curado moves that cue. The interface applies the same rule.
- **A `curado` folder with a `curado cues` playlist,** so playlists cannot land beside a same-named one in rekordbox, and importing "what changed" does not need the tracks that are only listed.
- **Locating originals.** rekordbox identifies a track by location, and its collection knows the computer's file, not the USB copy. A file with the same name and size under `~/Music` or a drive without a rekordbox export replaces the USB path, only if there is exactly one. Two copies leave no way to know which it uses. Without one, the USB path stays and the report warns that rekordbox will treat it as another track. Searching is bounded by 2 million entries and 120 s, never follows links and skips hidden folders. Comparing names by Unicode normalization changed nothing on 469 non-ASCII names, so exact bytes stay and no dependency was added.
- **Why not read rekordbox's own paths:** `master.db` is encrypted and stays closed. An XML exported by rekordbox would give exact locations, and importing one is the natural next step.
- **Sources:** [official XML format](https://cdn.rekordbox.com/files/20200410160904/xml_format_list.pdf), [pyrekordbox](https://pyrekordbox.readthedocs.io/en/stable/formats/xml.html), [Lexicon](https://www.lexicondj.com/manual/sync-rekordbox-xml), [DJ Tools](https://a-rich.github.io/DJ-Tools-dev-docs/conceptual_guides/rekordbox_collection/), [Mixed In Key](https://mixedinkey.com/rekordbox-cue-points/), [MIXO](https://www.mixo.dj/guides/tracks-to-rekordbox-via-xml). The official format omits `Red`, `Green` and `Blue` on `POSITION_MARK` and lists only three hot cue numbers; those come from third-party descriptions of rekordbox's exports.

## ADR-020 · Read-only device access with its own reader — accepted (2026-10-30)

The maintainer asked to see USB drives in the sidebar, browse their playlists and files, and integrate rekordbox's formats.

- **Read only, for now.** The original request included setting cues from here, but writing a device file has the highest cost of failure in this project: undocumented details decide whether hardware accepts a USB, and a mistake could damage a set's only copy. Edits stay in curado. `rekordbox.xml` is the next step because it is documented and rekordbox itself does the writing.
- **Own reader instead of `rekordcrate`.** The formats needed are small, `rekordcrate` describes itself as under heavy development and would add `binrw` and its tree to code handling untrusted files, against keeping dependencies minimal. It stays the reference to check against. The format knowledge comes from Deep Symmetry's public Crate Digger analysis; review this for interoperability before commercial distribution.
- **`export.pdb`, not `exportLibrary.db`.** OneLibrary needs a SQLCipher key that belongs to rekordbox. rekordbox still wrote both on this USB. A USB with only OneLibrary shows as plain files, which is honest and still playable.
- **Opaque ids instead of paths.** Invariant 4 forbids loading arbitrary paths from IPC. A drive's data is also hostile: `export.pdb` can contain `../` or a link, so everything is resolved natively and checked after following links.
- **Device tracks are not library tracks.** They need a stable id for cues and analysis, but 2,800 tracks should not flood a local library because someone plugged in a USB. A settings mark avoids a schema migration.
- **Eight hot cues in the engine,** so an imported cue is never lost. Keyboard defaults stay at three, to avoid changing a layout people have learned.

## ADR-019 · Long tracks in RAM and key lock in the callback — accepted (2026-10-30)

The maintainer asked for long tracks and real-time key lock. Both decisions came from measuring first, and the first replaces the streaming plan in S1 and ADR-003.

**In RAM, with a global limit, instead of streaming.** In the maintainer's library of 31,477 tracks, 25–32 % exceeded the old 96 MiB cap, but only 1.5 % exceed 10 minutes, 0.15 % an hour and 0.02 % 90 minutes. Decoding is far faster than expected: an hour-long MP3 took 5.1 s including analysis, using 1.2 GiB. Streaming would save memory on a tiny fraction of tracks in exchange for the failure a DJ can least accept: a callback waiting on a disk or USB stick. In RAM, playback cannot underrun from storage, a pulled drive does not stop the set, seeks and cues are instant and the callback's rules stay simple. Accepted costs: about 21 MiB per minute, a 3 GiB total, and a wait of seconds on very long files. Reconsider for tracks beyond about 90 minutes or machines without the memory.

**Key lock inside the callback, reversing ADR-014.** Preparing a whole clip made sync wait about 3 s on a four-minute track, kept up to 384 MiB extra and could not follow a moving tempo. Running on a worker with a ring buffer was rejected: jumps would have to flush and refill it, a non-real-time thread can miss deadlines, and timing would depend on scheduling. The callback is viable because Signalsmith allocates nothing after creation and costs 70–140 µs per deck per 256-frame block, and because PCM in RAM lets a voice read ahead so its latency is not heard.

- **Window 4096 at 48 kHz:** it kept kicks within 0.42 dB, against 0.56 dB for 2048 and about 1 dB for 3072 or the library's default preset window, and halved transposition errors. Accepted cost: about 1 ms per start.
- **Resample before processing:** correcting a sample-rate difference by transposing added pitch error to almost every track, because most of the library is 44.1 kHz.
- **Hidden warm-up of half a window** instead of a longer pre-roll, so hot cues keep their 3 ms and their attack. Accepted cost: the start spike. Decks at 64 frames could overrun on two simultaneous starts.
- **No stored crossfade for the mode switch beyond the existing voices:** two voices per deck cover every jump.

## ADR-018 · Whole-track grid, folding and an untrimmed timeline — accepted (2026-10-30)

The maintainer asked for accurate tempo, kick and bar detection compatible with rekordbox libraries. Choices were made against stored rekordbox grids, on a tuning set separate from the reported one.

- **Keep encoder delay:** the audit assumed trimming MP3 delay was right. Measuring both showed rekordbox's lines at the attack on the untrimmed timeline, and trimmed grids 25 ms off. Keeping it needs no cue migration and lets rekordbox positions match. Reconsider for real gapless playback, which could trim at playback without moving the timeline.
- **Epoch folding over autocorrelation alone:** a whole track resolves tempo far beyond one window, and survives breakdowns because it adds evidence instead of tracking. It costs about twice the analysis time, and more on long files, which is acceptable in a worker and bounded by limits on attacks, candidates and search steps.
- **Folded band rise over circular mean:** a mean is pulled between kick and off-beat. Requiring bass and broadband to rise together keeps a louder bass note or hi-hat from taking the grid.
- **1 ms before the attack:** the maintainer's concern was cutting kicks. rekordbox's lines sit about 2 ms later, which is close enough to mix, and starting slightly early cannot cut a transient.
- **Follow rekordbox's half/double convention:** it is the only reference available and it is what this maintainer's library uses. Accepted cost: drum and bass can read at half tempo, fixed with ×2.
- **`downbeat` as a position:** a beat index would break whenever BPM or offset are edited. No schema change: it lives in the versioned JSON, and `ANALYSIS_VERSION` updates old estimates on load while keeping manual ones.
- **Rejected for now:** dynamic grids for variable tempo, which need a new data model and evidence; bar-aware sync, while bars are this uncertain; decrypting `master.db` for reference data.

## ADR-017 · Pre-roll crossfades, exact cues and a true-peak limiter — accepted (2026-10-30)

An audit requested by the maintainer confirmed loop clicks, softened attacks and hard clipping. Replacing the old `gain × envelope` ramp and held-sample transition with a second read voice costs little and fixes the cause rather than the symptom.

- **Pre-roll over a shorter fade:** a fade on the destination audio always attenuates its attack; the old path lost 17.7 dB in the first 2 ms from pause. Starting 3 ms early delivers the target at unity. Accepted cost: 3 ms more between a command and the attack it targets. Loop boundaries have no such cost because both voices are scheduled ahead.
- **Raised cosine over equal power:** equal power adds up to 3 dB on correlated audio, and loop material is often correlated. A brief dip on uncorrelated audio is preferred to adding level before a limiter.
- **Exact cues:** quantize re-snapping on recall destroyed off-grid cues and would destroy imported ones. Q now applies when setting; a synced follower still uses its nearest grid line at trigger time, because staying in phase is what the user asked for there, without changing the saved cue.
- **Nudge beats sync:** realigning undid every nudge, which removed the only by-ear correction for a wrong grid. A nudge now lasts until the next realignment. No stored offset was added; revisit with continuous sync.
- **Limiter over soft clipping:** a look-ahead limiter stays transparent below the ceiling and distorts far less above it (55 Hz at ×3: −29 dBc against −11 dBc for the old clamp). Accepted cost: 1.6 ms latency at 48 kHz and about 6 µs per 256-frame block. −1 dBTP over the previous ±0.98 leaves room for converter overs. The default gain staging stayed unchanged: defaults do not reach the limiter with two 0 dBFS decks. Reconsider ceiling, release and gain staging after listening tests.

## ADR-016 · English documentation and bilingual entry points — accepted (2026-10-26)

The maintainer requested English documentation, a friendly README, a Spanish welcome/README, agent-assisted setup, mixer imagery and a nu9ve.xyz credit. English is the technical documentation language; README.es.md remains Spanish, with reciprocal top links. Existing Spanish UI labels are retained in usage instructions; this is not UI localization. SETUP is the user/agent installation path; AGENTS retains engineering invariants and Spanish communication with the maintainer.

Reuse the user-provided mixer capture, labeled as a development session rather than current release verification. No new visual test or app launch is implied. Documentation-only sessions run required checks but need not rebuild/reinstall an unchanged native app.

The maintainer prefers maximum freedom, including commercial forks, and is considering free downloads, donations and paid editions. LICENSING recommends MIT and compares Apache/MPL/GPL and commercial implications; **no project license is applied**. Holder/year, explicit license selection, contribution/brand/asset terms and complete dependency notices/source obligations remain separate decisions. Do not treat a recommendation as a license grant.

## ADR-014 · Editable musical analysis, native sync and prepared pitch — pitch superseded by ADR-019 (2026-10-26)

Requested: BPM, letter/Camelot key, transposition, key lock/sync, default quantize and synchronized loops. Offline analysis is bounded to 90 s, using attack autocorrelation/refinement and chroma/[Krumhansl-Kessler profiles documented by Humdrum](https://extras.humdrum.org/man/keycor/). Synthetic success is not product accuracy. Offset/BPM/key are editable and stored by ID in settings, without migration or original-tag changes. Camelot follows its [creator's reference](https://mixedinkey.com/camelot-wheel/0/); letter/Camelot represent the same key.

New exact dependency **signalsmith-stretch =0.1.3**: MIT Rust wrapper and C++ library. [Official API/license](https://github.com/Signalsmith-Audio/signalsmith-stretch); notices in `licenses/signalsmith-stretch` and bundle resources. Cargo.lock includes transitives; existing dependencies were not routinely updated and bun.lock stays. C++/libclang/bindgen are build requirements.

Prepare equal-length/sample-rate PCM outside callback with input/output latency compensation. This avoids callback FFT/C++/allocations while clips remain fully loaded; playback rate stays native. Accepted costs: preparation delay, extra source/result memory and quality pending corpus/listening. It is neither continuous pitch DSP nor streaming; S1 must move to budgeted incremental preparation with latency measurement.

Engine owns Q/tempo/phase/deferred cues; React timers never sync audio. Sync does not start transport or convert major/minor mode. One-shot key sync selects nearest compatible tonic/relative. Generation/ticket/revision validate batches; even rejected batches acknowledge so current work can retry.

## ADR-015 · Local installer and LaunchServices — accepted (2026-10-26)

Requested: leave an updated local app after app changes for Spotlight/Raycast. `desktop:install` builds by default, installs at `~/Applications/curado.app` without sudo, verifies identifier/signature/executable hash, stages before replacing, renames with rollback and registers LaunchServices. No preferences/library/original changes, automatic launch or forced quit. It refuses an open installed app to avoid replacing playing resources. As of 2027-01-01 it rechecks the destination after staging, unregisters the build and requests indexing of the installed copy. Both search metadata fields list BeatBender, Beat Bender, BendBeat and Bend Beat under macos-app-v1 §9. Discovery and manual launch remain separate checks. Documentation-only edits do not change that binary.

## ADR-013 · Playing hot cues and linked transport — accepted (2026-10-26)

B stayed silent when retriggered while A played. `Cue` sought but preserved `playing=false` after pause/EOF; two regressions failed before the fix. Hot cue now jumps+plays in one command. Save cue and seek retain distinct contracts. Jumping outside loop disables it.

Deck state was already independent and summed in one renderer. Separate devices/streams would not fix cue semantics and would complicate clocks. Explicit `playBoth`/`pauseBoth`/`cueBoth` share one queue entry, including at the 64-command callback boundary. No routing/volume changes; linked transport itself is not beat sync. Physical playback/latency still need hardware tests.

Queue load+play and repeat each use one entry to avoid partial acceptance. Session revision invalidates old prefetch successes/errors. Failures allow one early attempt and one on advance, not repeated decode every tick.

Context help uses exact action IDs/current mappings with label/title fallback, not visual proximity. Text is maintained in code; help sends no engine controls.

## ADR-001 · Rust + Tauri 2 + React + Bun — accepted

Audio/OS services need native access; React serves library/decks. Bun manages packages/tools, not audio runtime. Tauri uses system WebView. UI is not AppKit/WinUI; menus/tray/audio/Metal helper use native APIs.

Reconsider JUCE/C++ when immediate professional routing/plugins/controller SDKs or available DSP justify FFI cost. Assess component licenses/maturity before commercial distribution; one C++ DSP library is not a reason to migrate the whole project.

References: [Tauri architecture](https://v2.tauri.app/concept/architecture/), [commands](https://v2.tauri.app/develop/calling-rust/), [tray](https://v2.tauri.app/learn/system-tray/).

## ADR-002 · CPAL 0.16 and Symphonia 0.5.5 — accepted for beta

Known bounded APIs were chosen. Newer releases do not imply their features exist here; lockfile determines resolution. CPAL 0.16 uses CoreAudio/WASAPI/default ALSA; optional ASIO/JACK are off. PipeWire may work via ALSA/Pulse compatibility, not an advertised native backend.

Symphonia `all` enables included codecs, not every codec. App validates mono/stereo. AAC-LC depends on profile/file; no HE-AAC/Opus/DRM promise. Library capability alone does not give app gapless behavior. Symphonia's MPL-2.0 distribution obligations need review independently of the project's future license.

Update after fixture/API/latency/OS tests. [CPAL 0.16](https://docs.rs/cpal/0.16.0/cpal/), [Symphonia 0.5.5](https://github.com/pdeljanov/Symphonia/tree/v0.5.5).

## ADR-003 · Bounded preloaded PCM — superseded by ADR-019

Simple cue/seek/loops, no callback IO. 96 MiB prevents unbounded reads; about 262 s at 48 kHz stereo float32, half at 96 kHz. Costs: rejecting long files and no strict total budget. Streaming/windowed buffers around cues are next; keep preload for short samples.

## ADR-004 · Native musical state, snapshot UI — accepted

Renderer owns transport/DSP; SQLite persists data; React owns navigation, not clock. MIDI/tray do not depend on UI. Focused keyboard events/direct IPC retain accessibility/portability. If latency measurements fail, add native per-OS capture/timestamps aligned to device clock. Current shortcuts are not sample accurate.

## ADR-005 · SQLite and referenced files — accepted

Transactions/relationships with explicit initial migration. No copying all music, tag edits or original deletion. Moving a file breaks its reference; repair/file watching pending. Cues/mode persist, deck loops/positions/state remain temporary. v2 AUTOINCREMENT prevents deleted IDs from identifying another file and inheriting cues.

## ADR-006 · Metal separated from audio — accepted for macOS prototype

AppKit/MTKView demonstrates native GPU rendering and UI isolation, with 20 Hz reduced telemetry. GPU renders images; Metal is not low-latency DSP optimization. Do not move short-block effects to GPU without measuring synchronization/transfers/shared Apple Silicon load.

Before distribution, use signed in-bundle helper. Consider wgpu→Metal/D3D/Vulkan parity with same telemetry contract. [MetalKit](https://developer.apple.com/documentation/metalkit).

## ADR-007 · Honest state and quality gates — accepted

Compilation proves neither live stability, perfect isolation nor physical controller support. Record verifiable state/limits per feature. Local testing is available; production readiness requires QUALITY.

## ADR-008 · Semantic color and integrated header — accepted

User chose `#d66154` and light/dark/variant/HSV controls. One pure TypeScript palette feeds CSS/Canvas; Metal receives reduced RGB. Separate exact accent from readable text tone. SQLite preferences/local first-paint cache never enter engine.

macOS keeps native controls with Overlay/hidden title integrated into header, without HTML system-button replicas. User requests no further Computer Use/visual tests unless explicitly authorized; config/code/build tests are not visual review.

## ADR-009 · Local fonts through Fontsource — accepted

Requested Jersey 15 and pixel lettering. CSP disallows remote fonts, so bundle exact **5.3.0** `@fontsource/*`: Jersey 15 display, Pixelify Sans labels (requested “pixel basel” unavailable on Google Fonts/Fontsource), Geist Mono numbers, UnifrakturMaguntia gothic display, Michroma y2k. Latin subset covers Spanish, ~120 KB woff2. All OFL 1.1: include exact family notices on distribution. General UI remains system font for legibility/native feel. Reconsider for other alphabets/variable fonts.

## ADR-010 · Offline binary three-band waveform — accepted

Compute in existing decoding pass, 50 bins/s `[peak, low, mid, high]` u8 using EQ splits; schema-v3 BLOB/raw ArrayBuffer IPC. Rejected: FFT/bin (cost/memory without visible gain here), float JSON (~10× bytes), peaks in `get_library` (poor scaling). Club colors: bass blue/mids amber/highs white; optional RGB/mono. Revisit with streaming/beatgrid reuse (S1/S4).

## ADR-011 · Token-based styles — accepted

curado/pixel/gothic/y2k/minimal are `palette()` seeds plus `data-style` rules; user keeps their color. Typography/texture independently default to style. Theme v2 SQLite, v1 migrates in TS/Rust. Theme-generated Bayer textures, no external images. Arbitrary user CSS skins rejected for CSP/injection/layout risk.

## ADR-012 · Isolated integrated web browser — accepted, foundation implemented

User requested internal browsing after external windows. A native child WebView reserves space in React, avoiding reliance on providers permitting HTML framing under local origin. Fixed URLs: `https://www.fractos.app/es/radio` and SoundCloud Discover. Owner confirms fractos embeds YouTube/SoundCloud; audio remains outside engine/mixer/sync/panic.

Resolved **tauri 2.12.5** gates `Window::add_child` behind **unstable**. Enable feature without version/lockfile changes. Future minor APIs may change; review contract on upgrade. React controls logical bounds validated by Rust. Actual size/focus/player compatibility remains untested. Switching/stopping/leaving closes child; dialogs temporarily hide it without stopping. Tray/single-instance use Window for multi-WebView compatibility.

HTTPS exact service/widget hosts, incognito, no popups/downloads; local CSP unchanged. AppManifest enumerates commands for generated ACL. **webviews: [main]**, with no `windows`, grants only local frontend (window scope would include children). Additional label rejection in handler. No remote grant/generic creation command. Permissions regenerate from app_commands.rs; tests compare registry/handler/capability and URL/bounds policy, not actual playback/cookies/login.

Iframe volume/transport mixing needs a fractos protocol and its own session. It supplies no PCM for native EQ/sync; direct authorized sources/native streaming are separate work. No injection or embed-audio extraction. [Tauri capabilities](https://v2.tauri.app/security/capabilities/), [SoundCloud Widget API](https://developers.soundcloud.com/docs/api/html5-widget). See S5.
