# curado 0.3.0-rc.3

**2027-01-02 · Published as [0.3.0](https://github.com/nu9ve/curado/releases/tag/v0.3.0) for Apple Silicon.** The public build adds the library recovery and the notice of newer versions to RC3, and its notes say what nobody has tried by hand. This page keeps the identity of the local candidates and the checklist, which stays open. Windows remains at [0.2.0.8](https://github.com/nu9ve/curado/releases/tag/v0.2.0.8).

## Identify the build

| Item            | Evidence                                                                                                                                                                                                                         |
| --------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Tested artifact | `target/installer/curado-0.3.0-rc.3-macos-arm64.dmg` · 19,056,475 bytes                                                                                                                                                          |
| Disk SHA-256    | `8c4ba1e0fcc708079960f623e46ccf613bcc2a21c1ba43b3d26502623e08b307`                                                                                                                                                               |
| Player SHA-256  | `2c0cabf4887bc1c9445ed80adbea3d0051dd510fb2c08e4cde9bb63ba3a075b2`                                                                                                                                                               |
| At RC3 install  | `~/Applications/curado.app` · `studio.curado.player` · numeric version 0.3.0 · signed `CuradoCandidate` value 0.3.0-rc.3                                                                                                         |
| Origin          | Working tree based on `42eb798` with local changes. No build commit or tag. The adjacent `.dmg.json` records the base, core, three lockfile hashes and UTC build time. The `.dmg.qa.json` file preserves the raw timing reports. |
| Host            | macOS 26.5 arm64 · Bun 1.4.4 · Rust 1.99.1 · agent 0.26.1                                                                                                                                                                        |
| Trust           | Apple Development app, installer and agent. Unsigned disk. No notarization, launch, GUI review or Gatekeeper test.                                                                                                               |

Verify the preserved disk and installed version first. The [physical tests](AUDIO-TIMING.md#komplete-and-live-meter-feed) exercise the same engine in a separate release probe. The five loaded 128-frame viewer runs met all 56,319 deadlines on the Komplete with a 1.361 ms peak against 2.667 ms available. Keep the installed player checks below separate. Rebuilding with [the candidate command](INSTALLER.md#local-mac-candidate) requires a fresh number and produces new hashes.

```sh
(cd target/installer && shasum -a 256 -c curado-0.3.0-rc.3-macos-arm64.dmg.sha256)
app="$HOME/Applications/curado.app"
plutil -extract CuradoCandidate raw -o - "$app/Contents/Info.plist"
codesign --verify --deep --strict "$app"
shasum -a 256 "$app/Contents/MacOS/curado"
```

## Previous local builds

Keep the pre-viewer RC2 disk at `target/installer/curado-0.3.0-rc.2-macos-arm64.dmg` with SHA-256 `aea3ac70cf733f3911ffb7f93eb84d80faf2d622fd832361a66d241fa2b172fa` for comparisons.

RC1 remains in `target/installer/curado-0.3.0-rc.1-macos-arm64.dmg` with disk SHA-256 `764dfb1a7e23e257dafa472860056a1a8ebf40f9f837e65e8db2f079c4df1404`. Keep its timing record with that artifact. The RC2 QA file contains paired runs, the 256-frame repeat, longer simulations and the CoreAudio series. Each was measured through the standalone release-mode probe. The installed application stayed closed.

## Seven-session review

The rows combine session evidence with the [current reruns](STATUS.md#checks-of-the-candidates). Evidence from an earlier build stays scoped to that build.

| Delivery                          | What the checks established                                                                                                                                                                                                                                                                                                                                                                                                                  | Remaining checks                                                                                                               |
| --------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------ |
| 1. Documentation and coordination | [Pin](../vendor/nu9ve-core/SOURCE) integrity passed. All 504 files matched upstream `1b9bc8d`. The separate local core branch diverged in both directions.                                                                                                                                                                                                                                                                                   | Recheck any new pin separately. Reconcile the upstream Windows focus change and local Swift history in core before refreshing. |
| 2. Install and update             | The built, read-only mounted and installed copies matched. Strict signatures, arm64, aliases in metadata, contents, licenses and local path checks passed. Earlier portable tests covered installer logic.                                                                                                                                                                                                                                   | M1, W1, D1                                                                                                                     |
| 3. Recovery and key lock          | Rejected opens preserve the queue. Replacement and simulated failure restore paused. RC1 passed 5,630 silent callbacks at 512 frames. [RC1 measurements](AUDIO-TIMING.md#candidate-review) exposed small-buffer risk. [RC2 measurements](AUDIO-TIMING.md#small-buffer-optimization) show lower median CPU cost. [RC3 probes](AUDIO-TIMING.md#komplete-and-live-meter-feed) verify delivered hardware callback sizes with live analyzer data. | A1–A3                                                                                                                          |
| 4. Everyday listening             | Reopening temporary SQLite data preserved paused positions and duplicate occurrences. Tests covered stale navigation, playlist rollback and simulated Mac media commands.                                                                                                                                                                                                                                                                    | M2, D1                                                                                                                         |
| 5. DJ controls and analysis       | DDJ-SB recording recognized 13 controls. Tests covered held releases, cue routing and sync. [Grid agreement](QUALITY.md#dj-grid-comparison) rose from 43 to 52 of 164 on all three criteria, with four regressions.                                                                                                                                                                                                                          | A2, C1, C2                                                                                                                     |
| 6. Suite                          | The installed nüün engine answered with isolated state. The bundled agent installed into temporary folders. Fixtures covered missing and relocated tracks. Windows checks from Mac were partial.                                                                                                                                                                                                                                             | C1, S1, W2                                                                                                                     |
| 7. Stems and interchange          | Demucs MLX produced four 8-second parts in 3.56 s. Cancellation returned in 78 ms. Temporary XML round trips preserved protected edits. The earlier USB export contained zero tracks.                                                                                                                                                                                                                                                        | A3, X1, X2                                                                                                                     |

## First listening pass

1. Use copies of two familiar tracks, including a clear kick and sustained bass. Start at the automatic buffer. Verify a queue transition, pause, restart paused, layout changes, media keys and correct track order.
2. Compare the viewer off and on while switching Player, expanded, Mini and Mix. Check focus, one window, control response, music continuity and the scene staying alive.
3. Verify master and headphone routing at a comfortable level. Test 256 then 128 only on an available interface. Check both decks going from 1× to ±6%, then cue, loop and change parts. Record the actual period, any discontinuity and its timestamp. Return to automatic after testing.
4. Stop on an unexpected output route, corrupted state, crash or repeatable dropout. Preserve the exact steps and build identity. A clean short pass qualifies the build for extended hardware testing. Public distribution still needs the release checks below.

## Hardware checklist

Use a disposable library, copies of test media and a backed-up separate rekordbox collection. Keep original USB libraries read-only. Record each run separately. Leave an unchecked item open until its result is reproducible. Start A1–A3 on the Komplete at 48 kHz with its automatic buffer. The only MIDI input seen during this review was the Komplete. Book the controllers and physical player separately.

### P0 · Audio and installation

- [ ] **A1 · Interface and removable drive.** Follow [output recovery](QUALITY.md#output-recovery) with a duplicate queue entry. Reject a buffer or device, then unplug at a track boundary, switch defaults, reconnect and sleep/wake. A rejected open must preserve playback and advance. After loss, verify silence, position, loop, queue occurrence, levels and routing before explicit Play. Repeat at another rate.
- [ ] **A2 · Master, headphones and loopback.** Check master 1–2, closed-fader cue 3–4 and unused 5–6 in isolation. Measure physical keyboard and MIDI input to DAC with a common clock. Test paired key-lock starts, cue attacks and stem switches at each driver-supported size. Capture the actual frame count. Recheck 128 and 256 frames with 44.1 kHz parts and matched 48 kHz material. Compare bass transposition, stereo and dry bypass. Investigate every overrun, missing event or leak into master.
- [ ] **A3 · Two real hours.** Run six sources with effects, simultaneous changes on both decks, full-length material, imports and live visuals. Sample app, WebKit and GPU memory throughout. Record driver errors, callback percentiles and maximum, missed deadlines, clipping, dropouts and endpoint memory after unload. Investigate growth, audible glitches and crashes before approval. Offline audio duration and digital silence cannot close this check.
- [ ] **M1 · Mac distribution.** Validate a fresh Developer ID signed and notarized disk on a clean account and an upgrade. Run [installer validation](SESSIONS.md#installer-validation) in ES/EN and both styles. Check search aliases, cancel, focus transfer exactly once, an already playing instance, VoiceOver, keyboard, contrast and Reduce Motion. _Done on 0.3.0: signature, notarization, stapling, anonymous download, checksum, Gatekeeper, and an upgrade over RC3 with the library intact. Open: the clean account and everything done by hand in the installer._
- [ ] **W1 · Windows 11 x64 and second PC.** Run [native checks](WINDOWS.md#3-install-dependencies-and-run-the-checks) with MSVC, then build the real setup and MSIX. Test final and browser-renamed files, focus with music, trust, upgrade while playing, cancel, silent codes, NSIS migration and uninstall. Compare library state before and after. Check Narrator, contrast and scaling. Retain NSIS pending the [installer checklist](INSTALLER.md#what-is-verified).

### P1 · Installed player and controllers

- [ ] **M2 · Mac keys and restart.** Use a missing drive, normal and hidden startup, tray exit, duplicate tracks and both window sizes. Confirm paused relaunch. Exercise filtered reorder, undo and persistent sort without changing the active queue. Check physical media keys and Control Center alongside another player, in Mix and after exit. See [playlist cases](QUALITY.md#playlist-order-and-mac-media-controls).
- [ ] **C1 · DDJ-SB and Launchpad.** [Measure marked jog turns](MIDI.md#measure-a-ddj-sb-jog) in both directions on each deck. Hold pads across focus loss and disconnect. Check feedback, migration, remapping, dense events and direct MIDI fallback without stuck controls or double triggers. Repeat with an unknown controller and ES/US keyboards.
- [ ] **C2 · Independent annotations.** Compare tempo, phase and downbeats with human marks, including silent intros, half/double tempos, the four regressions and variable tempo. Listen to sync, loop boundaries, bypass and transitions before changing shared analysis.
- [ ] **S1 · nüün and external storage.** Add verified tracks, disconnect, relocate and remount. Confirm offline reporting and identity checks, no wrong duplicate and no unexpected relink. Check suite playlist actions and agent first use with isolated state.
- [ ] **W2 · Packaged suite.** Validate [MSIX discovery and agent ownership](WINDOWS.md#suite-integration), background activation, named pipe, controller handoff and loss of agent during playback. Repeat A1–A3 and C1 on the installed Windows build.

### P2 · Mixing and exchange

- [ ] **X1 · Prepared parts.** On full tracks, test four-part load, simultaneous toggles, mute, seek, sync and loop with key lock. Check memory limits, cancellation, paused device recovery and return to original on restart or leaving Mix. Listen for bleed and clicks. Check the Windows CPU worker separately.
- [ ] **X2 · Populated USB, rekordbox and player.** Compare cue positions, colors, loops, tempo, first beat and playlist order through [XML interchange](QUALITY.md#stems-and-rekordbox). Check missing paths, pre-existing edits and skipped tempo maps. Use rekordbox to prepare a separate test device for the player.

### Cross-platform gates

- [ ] **D1 · Data and accessibility.** On disposable data exercise the [format and persistence matrix](QUALITY.md#gates), database migration, backup/restore, corrupt input, slow media and disk full. Run the [manual checks](QUALITY.md#manual-local-test-plan) for camera, touch, display scaling, focus and styles when authorized. _Closed by tests on 0.3.0: a damaged database, its backup and restoration, a full disk, opening a 0.2.0 library and damaged audio files. Open: slow media and every manual check._
- [ ] **D2 · Release inputs.** Retest a clean locked build per target, including Linux trayless exit. Review [licenses and notices](LICENSING.md) and signed final packages, then record remaining failures and the release decision. CI and publication require separate instructions. _Done for Mac 0.3.0: clean locked build, licenses and the signed final package. Open: Windows and Linux._

## Run record

Copy one entry per device, configuration and artifact. Preserve failing rows when a later retry passes.

```text
Date / tester / check ID / result (pass, fail, blocked)
Artifact name / SHA-256 / revision / core pin
OS / CPU / driver / interface / controller / firmware / physical routing
Requested and actual frames / sample rate / channels / key lock / stems
Steps / expected / observed / reproduction count / log or trace
Duration / callback count / P50 P95 P99 max / over-budget count / driver errors
Input-to-DAC method and latency / clipping / dropouts / memory samples
Library comparison / rollback / next action
```
