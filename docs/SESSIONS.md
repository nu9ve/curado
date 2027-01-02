# Dedicated sessions

Use the [roadmap](ROADMAP.md#delivery-order) for order. Each session below lists its acceptance checks. S1–S11 are topic IDs, independent of delivery order. Record the platform, revision, observed results, unresolved risks and next step in [Status](STATUS.md). Follow [AGENTS.md](../AGENTS.md) for manual checks and publication.

The [candidate review](RELEASE-CANDIDATE.md) maps all seven deliveries to a single hardware checklist. Carry the artifact hash and exact device settings into each run. Keep session-specific procedures below.

## Installer validation

Session 2 · S9 and S10. The [shared focus fix](SUITE.md#suggested-delivery-order) is pinned. Repeat the [native checks](WINDOWS.md#3-install-dependencies-and-run-the-checks) and test the finished setup with its release filename and a browser rename. Record the exact name, SHA-256, OS, observed result and library state.

- **Windows.** Exercise the demo in both styles, change language during progress and waiting, and switch focus while audio plays. From Explorer, verify an upgrade over MSIX with curado open, cancellation, automatic NSIS removal and uninstall. Check the library before and after. Record certificate handling on another PC, silent exit codes, 150% scaling, keyboard, high contrast and Narrator. Then test packaged audio, MIDI and CPU separation.
- **Mac.** Test the signed disk in both styles and languages. Check version-aware actions, scratch, cancellation, VoiceOver, keyboard, contrast and Reduce Motion. Opening must transfer focus to the installed player once, even with an inherited installer destination.
- **Exit.** Record each result against the [installer checklist](INSTALLER.md#what-is-verified). Keep blocked items open. Release and NSIS retirement are separate actions.

## Output and session recovery

Session 3 · S1, S2 and S3. [Implemented and tested locally](STATUS.md#checks-of-the-candidates) with an injected output factory, an offline renderer and silent CoreAudio streams. Preserve the regression where rejecting a replacement used to disable the queue. Confirm the index, repeat mode and prefetched clip survive, then verify an accepted switch restores acknowledged loads paused.

- On hardware, repeat [the recovery sequence](QUALITY.md#output-recovery) during playback and queue transitions. Verify disconnection, default changes, reconnect and sleep. Capture driver timing and whether the old worker completes its shutdown.
- Run the [physical Komplete probe](QUALITY.md#physical-komplete-periods) with recorded device and callback sizes. Compare RC2 with the [staged handoff](AUDIO-TIMING.md#key-lock-at-128-frames) in RC3. Use two active decks with 48 kHz originals, matched and 44.1 kHz parts, and the integrated viewer moving between layouts. Measure actual driver periods. Listen for comb filtering during engagement, attack shifts and bass transposition errors.
- Use the [simultaneous and staggered comparisons](AUDIO-TIMING.md) as a baseline. Both decks still start together in the app. Check cold starts and repeated key-lock changes at smaller hardware buffers. Measure input to DAC latency, callback percentiles and worst block, clipping, dropouts and memory during the [two-hour scenario](QUALITY.md#gates). Record the device, rate and buffer. Keep CPU probes and physical measurements separate.

## Everyday listening

Session 4 · S2, S6 and S8. [Paused restart and the editable queue](ARCHITECTURE.md#paused-restart) are implemented and tested with a temporary library and offline audio. Both decks restore source positions and ordinary loops. Player restores the order, current occurrence and repeat policy. Edits invalidate old prefetch results. Previous and next respect the active order in Player and mini.

- Run the [manual restart cases](QUALITY.md#paused-restart-and-queue) with the installed app. Check a missing drive, a slow decode, a large edited queue, keyboard navigation and hidden launch. Verify repeat, pause, manual loads, Mix and panic.
- Saved playlist order is independent of the active queue. Filtered moves, undo and explicit column sorts use an order check in SQLite. The Mac Player now integrates media commands and Now Playing. Run the [playlist and system checks](QUALITY.md#playlist-order-and-mac-media-controls) with a packaged app and physical keys.
- Album navigation and equivalent system controls for Windows and Linux remain open.

## Hardware and listening

Session 5 · S3, S4 and S7. [Local checks](QUALITY.md#controllers-and-sound) cover the pad rows, MIDI dispatch, held control release, independent buses, synchronized loops and a read-only tempo comparison.

- Repeat the [DDJ-SB checklist](MIDI.md#macos-hardware-check). Compare saved mappings with the original device, record [marked jog turns](MIDI.md#measure-a-ddj-sb-jog) and check both headphone channels with the master fader closed.
- Test Launchpad pages and layers directly and through the agent. Disconnect while holding a roll or touch effect. Verify that the deck keeps playing and that no effect remains held.
- The [paired grid comparison](QUALITY.md#dj-grid-comparison) covers the local 4/4 pass. Check the four lost combined matches and remaining half and double tempos. Compare known tracks by ear and against independent annotations. Keep signal routing, measured callback time, perceived latency and musical accuracy separate.

## Suite integration

Session 6 · The [Mac checks](QUALITY.md#suite-integration) covered both engines in temporary catalogs and controller actions on an offline player.

- In Player → Library → nüün, check the project selector, offline copies, refresh after a move and matching the same file twice. Repeat with nüün absent and confirm ordinary import remains available.
- On Windows follow [the package checklist](WINDOWS.md#suite-integration). Check the offer and the suite page with the player closed, hidden and visible. Test agent loss with a pad down. Keep direct MIDI and local library access available independently.
- Decide how to report dependencies to nüün separately. This reader neither reserves a copy nor writes the catalog.

## Advanced mixing

Session 7 · [Local checks](QUALITY.md#stems-and-rekordbox) cover real model separation and cancellation, four synchronized parts per deck, budget enforcement, [mute latency and callback timings](AUDIO-TIMING.md#session-7-prepared-stems), and XML exchange between temporary libraries.

- Compare **Original** against subsets at normal speed, key lock, reverse and cue jumps. Exercise both decks for two hours, including recovery, smaller buffers and low memory. Check the four-part fine-tuned model separately.
- Round-trip a small backed-up collection through rekordbox and a physical player. Compare hot and memory cues, loops, grid phase, key, playlist order and local file mapping. Keep the source USB read-only.

## S1 · Long tracks and global memory budget (P0)

**Implemented 2026-10-30 without streaming.** See ADR-019 and [long-track measurements](STATUS-2026.md#long-tracks-and-real-time-key-lock--2026-10-30). A 60-minute track plays, seeks and loops with no callback allocation and a global memory limit; playback touches no disk. Import progress and cancellation came on 2026-11-27 (ADR-039).

- **Remaining:** extend the existing corrupt-file tests to AIFF and more codecs. Verify stalled reads and hour-long waveform behavior. The 180 s check runs between packets and cannot interrupt a blocked read.
- **Reconsider streaming when:** tracks over about 90 minutes matter, or target machines cannot spare the memory. Its risks are distant seeks in unindexed codecs, cue latency and dropouts from slow drives.

## S11 · rekordbox interchange (P2)

**USB reading implemented 2026-10-30:** see Status and ADR-020. **XML export implemented 2026-10-30, not yet confirmed in rekordbox:** see ADR-021.

- **Context:** curado reads a rekordbox USB and exports an XML. The real LPLBZ parser, in-memory registration and export were exercised on macOS on 2026-11-22. An earlier Windows install played two USB tracks. Confirm the current packaged builds and import XML from rekordbox. See [Status](STATUS.md).
- **Scope:** [XML import](CONTROLS.md#importing-from-rekordbox) handles registered local paths. Verify both directions against a backed-up collection. Existing device exports stay read-only.
- **Done when:** cues set in curado appear in rekordbox and on a real player, confirmed by the maintainer.
- **Risks:** undocumented details of the formats decide whether hardware accepts a USB; never touching an existing library without a backup.

## S2 · Position clock and smooth playhead (P0/UX)

**Implemented 2026-10-30:** a 60 Hz position stream, see ADR-025. IPC cost and drift are not yet measured in the running app.

- **Scope.** Compare the 60 Hz position events with the engine during seeks, tempo changes, pause and resume. The 20 Hz snapshot still carries full state.
- **Done when** measured IPC cost and visual drift are recorded at the target frame rate. The UI must never invent progress or lead the engine by more than one interval.
- **Risks.** WebView load, stale events and applying the wrong position after a track change.

## S3 · Audio quality: resampler, EQ and limiter (P0)

**Implemented 2026-10-30.** Hardware comparisons remain open for transport/loop crossfades, true-peak limiter, sinc resampler, isolator EQ, 24 dB filters and auto gain; see ADR-023.

- **Context.** Playback has been heard on real systems. Controlled comparisons of these individual stages are pending.
- **Scope.** Compare the existing resampler, EQ, limiter and bipolar filters under automation. Review smoothing, denormals, latency, bypass and callback budget (invariant 6).
- **Done when** aliasing tests and the allocator audit pass, the offline P99 and worst block are recorded and listening results cover real transitions.

## S4 · Beatgrid, BPM, key and sync (P1 mixing)

**Foundation implemented 2026-10-26:** offline analysis, editable grid, quantized loops, native sync, letter/Camelot notation and pitch/key lock, now real time. See the [2026 analysis results](STATUS-2026.md#console-as-an-rx3-measured-key-tempo-maps-and-damaged-files--2026-10-30) for agreement with stored rekordbox grids. Quality is not complete: listening, ground truth for phase and bars, and variable tempo remain.

- **Context:** three-band waveform exists; rhythmic structure needs validation/refinement.
- **Scope:** offline BPM/onsets in decode worker near `analysis.rs`, persistent grid metadata (currently versioned settings in SQLite, see ARCHITECTURE), visible beat markers, quantized loops/tempo sync. Check real-time key lock on transitions and low notes.
- **Done when:** known-BPM corpus within ±0.1 BPM, measured with `bun run music:eval` and listening; 1/2/4/8-beat loops without discontinuity on real tracks.

## S5 · Web explorer: SoundCloud/fractos radio (P2)

**Foundation implemented 2026-10-26:** native browser inside main, replacing external windows; closes on leaving/switching; WebView-scoped ACL and URL/bounds tests. Confirmed fractos HTTPS URL returns HTTP 200. Real WebView players remain unverified; no native mixing.

- **Context:** explore external services without leaving the app.
- **Scope:** isolated child WebView with exact-domain policy, no native IPC/files/commands. Capability selects only the `main` WebView, not its entire window. WebKit audio does not enter engine/mixer/recording. See ADR-012.
- **Done when:** contract tests deny remote permissions, preserve local CSP and restrict navigation; real player compatibility needs separate platform evidence.
- **Next:** validate embeds/cookies/login under incognito without popups. Now-playing/transport/volume require a protocol with fractos, whose maintainer confirms YouTube/SoundCloud iframes. Widgets provide no raw PCM source for native decks.
- **Risks:** provider terms, third-party cookies and confusion over audio ownership.

## S6 · Alternate views (P1 UX)

- **Context:** the always-on-top 460×132 mini and five in-window [Mix layouts](MIXER-VIEWS.md#switch-views-during-playback) exist. A separate desktop monitoring window remains open.
- **Scope:** compact library/player, a separate focus/stage monitor, per-view size/position and shortcuts.
- **Done when:** transport/queue/samples/focus/keyboard survive changes; size restoration covered by contracts.

## S7 · MIDI feedback in UI (P1)

- **Implemented.** A bounded `input:action` batch on telemetry highlights matching controls and names the latest MIDI action. Tests cover coalescing, backpressure and held gestures. [Shared MIDI adoption](SUITE.md#shared-midi-handoff) uses the recorded fixture.
- **Open.** Check the installed UI and device together, measure MIDI-to-audio latency, calibrate both jogs and verify controller LED addresses before enabling DDJ-SB output. The grid already has lights. See [hardware checks](MIDI.md#macos-hardware-check).

## S8 · macOS template tray icon (P1 polish)

- **Context:** menu bar uses colored app icon. Since 2026-11-30 the pinned generator (`nu9ve-icon-v1` §4, ADR-040) writes the suite's monochrome template (`template-18.png`, `template-36.png`) to `target/brand-icons/curado/bender/`; §6 says the menu bar always uses it.
- **Scope:** ship the template as a bundle resource (generated at packaging, never committed), monochrome `icon_as_template`, playback/now-playing menu state.
- **Done when:** correct light/dark appearance; requires explicit authorization for visual validation.

## S9 · Accessibility and visual audit (P1)

The [integrated viewer](ARCHITECTURE.md#integrated-viewer) landed after RC2. Run `bun run visuals:mac:check` without opening the app. See the [silent comparison](AUDIO-TIMING.md#viewer-under-load) for automatic buffers and simulated smaller periods. When visual testing is authorized, include Player, Mini, both Mix layouts, expanded transport, scroll docking, dialogs, tray return, keyboard-only operation and reduced motion. Check the native overlay at different display scales. Record GPU load alongside deadline misses and compare with the eye switched off.

- **Context:** palette contrast is mathematically tested across styles/colors/modes/variants; full visual audit remains unavailable by preference. See the [earlier preview](STATUS-2026.md#press-fix-layout-review-and-camera-tracking--2026-10-30) for its limited scope.
- **Scope:** modal focus trap, knob/fader screen-reader behavior, text scaling and all-five-style visual review when authorized.

## S10 · Distribution and executed CI (P0)

- The Mac 0.2.0 and 0.3.0 disks were signed and notarized. Windows 0.2.0.8 uses a self-signed certificate. [Licensing](LICENSING.md) records the applied MIT OR Apache-2.0 license, bundled notices and remaining review.
- Verify actual packages, signatures, helper coverage, notices and operating system behavior on each target. Check the latest [Windows limitations](WINDOWS.md#3-install-dependencies-and-run-the-checks).
- The [workflow](../.github/workflows/check.yml) covers macOS, Windows and Ubuntu by manual dispatch only. Record a run only when explicitly requested and executed. Physical checks and the [release gates](QUALITY.md) remain separate.
