# Roadmap

The goal is to **listen, prepare and play** from the same library. First make installation and recovery dependable. Then make it easier to organize a set, rehearse it and play it on hardware.

[Status](STATUS.md) records what has been verified. The table orders work as of 2027-01-02. Its numbers refer to this plan. The S1–S11 identifiers in [Sessions](SESSIONS.md) remain stable references to technical topics.

## Current milestone

[0.3.0-rc.3](RELEASE-CANDIDATE.md) adds the [integrated viewer](CONTROLS.md#integrated-viewer) and [staged handoff](AUDIO-TIMING.md#key-lock-at-128-frames) to RC2 for local Apple Silicon testing. Prioritize output loss during a queue transition, routing, small buffers and a two-hour hardware run. In parallel, verify the packaged Windows build on Windows and the signed distribution path on Mac. Record results against the [hardware checklist](RELEASE-CANDIDATE.md#hardware-checklist) before advancing the public downloads. The table tracks acceptance, including work already implemented.

Start with the [first listening pass](RELEASE-CANDIDATE.md#first-listening-pass). Follow the [physical comparison](AUDIO-TIMING.md#komplete-and-live-meter-feed) with a sustained audio run using the live Metal panel and compare with rendering off. Verify docking, focus and transitions at different scales, including reduced motion. Check the Canvas fallback on Windows and Linux.

## Delivery order

| Session                           | Priority    | Outcome                                                                                                     | Acceptance evidence                                                                                                                                                                            |
| --------------------------------- | ----------- | ----------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1. Documentation and coordination | Complete    | One current summary, with the development build distinguished from each download.                           | [Status](STATUS.md), [suite adoption](SUITE.md) and the platform guides agree with the pinned source.                                                                                          |
| 2. Install and update             | P0 · active | A user can install, update, cancel and reopen without interrupting audio or losing the library.             | [Installer validation](SESSIONS.md#installer-validation) on a Mac and on Windows, including a second PC.                                                                                       |
| 3. Reliable playback              | P0 · active | A failed output change preserves the active session. Device loss and sleep have a controlled recovery path. | [Output and session recovery](SESSIONS.md#output-and-session-recovery), latency measurements and a two-hour load test.                                                                         |
| 4. Everyday listening             | P1 · active | Restore paused, edit the queue, order playlists and use Mac media keys.                                     | [Restart and queue](QUALITY.md#paused-restart-and-queue) and [playlist and Mac tests](QUALITY.md#playlist-order-and-mac-media-controls) passed locally. Packaged use and hardware remain open. |
| 5. DJ hardware and sound          | P1 · active | Master, cue, jogs, pads, effects and sync behave predictably during a set.                                  | [Controller and sound checks](QUALITY.md#controllers-and-sound) cover simulated inputs, routing, sync and silent CoreAudio. Physical controls and listening remain open.                       |
| 6. Suite integration              | P1 · active | Add verified audio from nüün and use the controller agent on Windows.                                       | [Catalog and simulated controller checks](QUALITY.md#suite-integration) passed on Mac. Validate the installed MSIX, named pipe, background activation and direct MIDI on Windows.              |
| 7. Stems and rekordbox            | P2 · active | Mix verified four-part sets and exchange cues and grids for registered tracks.                              | [Mac checks](QUALITY.md#stems-and-rekordbox) passed with Demucs, offline decks and XML fixtures. Verify listening, full-length sessions, a backed-up rekordbox collection and a player.        |

## P0 · Before relying on a live set

- Run the [native checks](STATUS.md#where-to-resume) on Windows and exercise the signed Mac disk. The shared focus fix is in the development build. Keep NSIS until the new Windows setup passes its checklist. Track platform test failures separately from installer behavior.
- Validate the [paused handoff](ARCHITECTURE.md#output-recovery) with a physical interface. Test hotplug at a queue transition, default changes, rejected driver buffers, suspend and wake. Record end-to-end latency, callback timing and memory during a two-hour set. Session 4 covers restoring state after process exit.
- Follow the [silent Komplete runs](AUDIO-TIMING.md#komplete-and-live-meter-feed) with an audible RC3 and RC2 comparison at automatic, 256 and 128 physical frames under sustained viewer load. Check cold starts, stem switches, loops and paired starts with matched and 44.1 kHz parts. Listen to the extended handoff, cue timing and pitch on real tracks. Long tracks already play from RAM. Expand damaged-file coverage and test slow reads before reconsidering streaming for sets over about 90 minutes per track or machines with tighter memory limits.
- Keep [quality gates](QUALITY.md#gates) open until measured. These include database recovery, accessibility, distribution checks, Linux exit without a usable tray and three-platform builds. CI runs only on explicit request.

### Release decision

Mac 0.3.0 is [public](STATUS.md#030-for-mac) with its listening and hardware checks still open. Do them on the published build: audible transitions, restart and independent routing first. Answer any reproducible playback, data loss or installation regression with a new version, never by moving a tag. Follow the [quality gates](QUALITY.md#gates) and record which platforms have actually passed. Verify the signed, notarized Mac package on a clean account. Keep Windows on its own validation track. Use a clean versioned source revision for distribution.

The next engineering priority is output diagnostics in Settings. Show the requested and observed period, device rate, channels, and a readable reason if automatic recovery selected another output. Keep timing and reporting off the real-time thread. Follow with a way to export a local diagnostic summary without track names or paths.

## P1 · Listen and prepare

- Verify [paused restart and queue editing](SESSIONS.md#everyday-listening) in the packaged player. Check first load with a slow drive, hidden startup, keyboard focus and mini navigation. Measure gapless playback separately once the engine can schedule a transition.
- Check persistent playlist order and Mac media keys in the [installed player](QUALITY.md#playlist-order-and-mac-media-controls). Add album and tag browsing, multi-select tagging, duplicate review, incremental scans and system media controls on Windows and Linux. Preserve file identity when a drive moves. Keep file associations and autostart opt-in.
- Verify [pad keys](CONTROLS.md#default-keyboard), mapped MIDI feedback and held controls on the installed build. [Measure both jogs](MIDI.md#measure-a-ddj-sb-jog), test master and cue on separate pairs, then check DDJ-SB lights, pickup and shareable controller presets. Check camera, trackpad input and other audio backends on hardware.
- Validate the [4/4 improvements and regressions](QUALITY.md#dj-grid-comparison) on independently annotated recordings, especially half and double tempo, drum and bass, ambiguous keys, silent intros and variable tempo. Compare effects, auto gain, low transposed notes and key lock by ear.
- Follow up on library and pad controls with audition before loading, clearing banks through engine unload, moving existing generated stems, memory cues, queueing from device playlists and cross-library matching. Keep changes reversible and originals untouched.
- Carry the [shared components](SUITE.md) forward in separate changes. Include bilingual labels, accessible focus, tray controls, icon selection, alternate views, common skins and notifications as their platform surfaces change.

## P2 · Play and expand

- Validate [live stems](CONTROLS.md#live-stems) by ear and round-trip XML through a separate rekordbox library. Back up and validate before any writable device experiment. Keep existing USB libraries read-only.
- Explore set recording and export with explicit permission, a shared GPU renderer across platforms, saved scene sets and 3D waveforms within the main window.
- Later candidates include portable themes, external plug-ins with fault isolation, Engine DJ libraries and authorized streaming. Web players remain isolated from local mixing and recording.

Keep DSP, transport and rendering experiments separate so timing regressions can be attributed to a change. Record the evidence and remaining limits in [Status](STATUS.md) and the delivery in [Change history](CHANGELOG.md).
