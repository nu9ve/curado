# Priorities and dependencies

Large work topics have dedicated briefs in [Sessions](SESSIONS.md), S1…S11.
See [Suite integration](SUITE.md#suggested-delivery-order) for the current
DDJ-SB/LPLBZ baseline, the shared loudness meter and the theme/locale work.

## Agreed delivery sequence · 2026-10-26

Footer help and A/B transport fixed a concrete problem but did not complete musical synchronization. The subsequent musical session adds the sync/grid/key-lock foundation recorded in STATUS. No delivery replaces QUALITY gates.

| Delivery                         | Dependencies                     | Remaining verifiable completion                                                                  |
| -------------------------------- | -------------------------------- | ------------------------------------------------------------------------------------------------ |
| 1 · Long tracks and import       | S1                               | Done in RAM with a global limit, import progress and cancellation (ADR-039); corrupt-file corpus |
| 2 · Smooth transport and session | S2 native clock; session storage | Smooth playhead without drift; action acknowledgement; coherent paused deck/loop restoration     |
| 3 · Quality and recovery         | S3; device lifecycle             | Aliasing/discontinuity/limiter/RT measurements; hotplug, sleep/wake, deterministic shutdown      |
| 4 · Everyday player              | Robust library/queue             | Editable queue, shuffle, reorderable playlists, media keys, albums/artwork and moved-file repair |
| 5 · Advanced mixing              | Clock/DSP; S4/routing            | Editable BPM/grid, beat loops and sync; then validated key lock and hardware headphone cue       |

Executed three-OS CI, codec/error corpus, two-hour stress, accessibility and signed distribution must accompany progress. S1 remains the structural priority; raising the PCM limit is not a replacement for a memory budget.

## P0 · Before production stability

1. **Long tracks (S1):** resolved in RAM with a global limit, see ADR-019. Import progress and cancellation exist since 2026-11-27 (ADR-039). Remaining: a corrupt-file corpus and decode time limits. Reconsider streaming only for tracks over about 90 minutes or machines without the memory.
2. **Native session contracts and smooth position clock (S2):** mode/track cues already persist. Finish deck loops/session, transactional transport acknowledgements and paused restoration. Do not persist incoherent snapshot positions.
3. **Audio quality (S3):** loop/jump crossfades and the true-peak limiter exist, pending listening. Bandlimited resampler, isolator EQ, 24 dB filters and auto gain exist, measured. Remaining: listening and comparison with hardware.
4. **OS/device resilience:** hotplug/sleep-wake, controlled reconnect without surprise volume; deterministic thread teardown/join; recoverable DB errors. Measure UI/input/DAC/callback under load.
5. **Distribution/physical testing (S10):** executed three-OS CI, signed in-bundle helper, signing/notarization, dependency/license audit, two-hour stress; explicit Linux exit without usable tray. The project license (MIT or Apache-2.0) is applied; notices are in [Licensing](LICENSING.md).

## P1 · Small open items

- Keys that act on the pad mode shown, so Trigger FX, loops and rolls can be held from the keyboard. Keys always mean hot cues today.
- Option targets in **Settings → Keyboard**, and badges for the effect targets, which only appear in the keyboard tab.
- Surfaces and the face returning the channel's dial to its effect on release, as Trigger FX does, and remembering their modes and Z between launches.
- Thresholds for pinch, lean and nearness tuned on a real camera, and a calibration if they differ too much per person.
- Taps' strength and density once felt on a trackpad; hints in the footer for the newest controls.
- Dimmed RX3 controls that need other inputs and outputs: mic, AUX, input switches, booth and LINK.

## P1 · Pieces

- nüün: read where a file is from its catalog, and tell it what curado depends on so it does not free those copies. Both can use the identity already stored. Needs a full SHA-256 of library files, computed only then.
- Stems live on a deck, muting parts as it plays: four synced voices per deck, an engine change.
- Clearing pads from a bank, which needs an unload in the engine. Today empty pads keep what they hold.
- Moving existing stems when their folder changes. Today new ones go to the new folder and old ones stay working where they are.
- Merging duplicates instead of only listing them; audition before loading to a pad; multi-select to tag.

## P1 · Complete player

- Editable queue/shuffle; next-track prefetch exists. Real gapless depends on the native clock.
- Reorderable playlists, reading file tags, albums (covers show, but are not edited or searched) and cancellable incremental scans.
- Theme/style/mode persist; finish navigation state and validated startup output.
- Alternate views (S6): mini exists; compact/focus/stage/floating visual and per-view size persistence remain.
- macOS template tray icon/now-playing (S8); the suite generator already writes the template (ADR-040).
- Appearance → Icon (BeatBender or original, `icon` in the theme) and the original in the Dock while running (`nu9ve-icon-v1` §5–6).
- System notifications when a long action ends (`nu9ve-notifications-v1`, approved 2026-11-28; needs the Tauri notification plugin, a new dependency).
- Media keys/macOS Now Playing, Windows SMTC, Linux MPRIS; opt-in autostart/file associations.
- Accessibility: modal focus trap/restoration, Escape, audited contrast beyond palette math, dynamic scaling/screen reader.

## P1 · rekordbox and devices

- Try the cue bus on a real interface, keys that press the shown pad, camera tracking with a real camera, and taps and pressure on a Force Touch trackpad.
- USB reading and `rekordbox.xml` export exist (S11). Next: confirm the export in rekordbox, then import an XML from rekordbox, which also gives exact file locations, then writing to a USB only with validation on real players.
- Memory cues in the transport, queueing from a device playlist, tracks across a device and the local library, and Engine DJ libraries.

## P1 · Deeper mixing

- S4 foundation exists: whole-track BPM/key, editable grid and bars, beat loops, native sync/deferred cues and a benchmark against stored rekordbox grids. Need listening, ground truth for phase and bars, a variable-tempo strategy and uncertain-grid handling.
- Real-time key lock and transposition exist. Need listening quality and better transposition of low notes; preserve position and transport contracts.
- Multichannel cue/master output and pair selection; ASIO/JACK/PipeWire per platform require configuration/routing/UI/hardware tests.
- Continuous jog/nudge by dragging platter, timestamped actions, LEDs/UI MIDI feedback (S7). Relative MIDI, 14-bit, reconnecting and presets exist ([MIDI](MIDI.md)); next for controllers: play the DDJ-SB, calibrate its jogs, soft takeover, the identity request and shareable user presets.
- Native keyboard capture only if measurements justify it; global shortcuts opt-in with conflict/permission review.

## P2 · Expansion

- Shared wgpu GPU renderer → Metal/D3D/Vulkan; worker FFT/timestamped smoothed musical features; adaptive GPU budget.
- Scene presets, 3D waveform, landscapes, set recording/export with explicit permissions.
- VST/AU hosting only with fault isolation/license review.
- Integrated isolated web browser exists for SoundCloud/fractos (S5/ADR-012), audio outside engine. Validate players/cookies/login and design fractos transport/volume protocol. Native source integration requires authorized streaming.
- Video/network/music-service integration into engine are separate projects, not implied Symphonia/Tauri features.
- Shareable validated theme-v2 export/import and more styles.

Every delivery updates STATUS/CHANGELOG, adds contract evidence and reevaluates affected behavior. Avoid simultaneous DSP/scheduling/visual changes that obscure performance or failure attribution.
