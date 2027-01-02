# Quality and release criteria

curado is in early development. Use the [0.3.0-rc.3 checklist](RELEASE-CANDIDATE.md#hardware-checklist) to collect results across the seven sessions. [Status](STATUS.md) separates public downloads and development builds. Record evidence per platform for every gate before claiming production readiness.

## Gates

| Gate         | Required evidence                                                                                 |
| ------------ | ------------------------------------------------------------------------------------------------- |
| Build        | Reproducible release from lockfiles on three OS; fmt/lint/types/tests passing                     |
| Real time    | No callback alloc/dealloc/locks; load/jitter tests; physical keyboard/MIDI→DAC latency            |
| Stability    | Two-hour sessions, six sources + FX, concurrent import/visuals, no glitches/crashes/memory growth |
| Devices      | Hotplug, no output, default changes, rejected buffers, sleep/wake/recovery                        |
| Files        | Mono/stereo 44.1/48/96 kHz MP3/FLAC/WAV/AAC/ALAC/AIFF/Vorbis; corrupt/large/Unicode/moved paths   |
| Persistence  | Restart, migrations, backup/restore, corrupt DB, full disk, missing references                    |
| Input        | ES/US layouts, focus/text, conflicts/repeats, real three-OS MIDI/dense events                     |
| Distribution | macOS/helper signing/notarization, Windows signing, Linux packages, licenses/notices              |
| UX           | Tab/focus, modal Escape, screen reader, contrast, scaling, remap labels and visual style review   |

## Automated checks

```sh
bun run check
bun run core:check
bun run build
bun run format:check
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

Engine tests cover transport/seek/EOF/loops/panic/crossfader/bounds/rate conversion/backpressure/mode transitions/shared cues. Allocator audit covers zero alloc/dealloc in tested render operations, including clip replacement, seek/filter/cue. WAV tests include mono/stereo/garbage; waveform tests cover 50 bins/s and 60 Hz/9 kHz band separation. SQLite covers relationships, playlist dedup/cascades/settings/migration through v4 and non-overwriting waveform backfill. Queue covers advance/repeat/prefetch timing/stale IDs/release.

TypeScript covers five-style palette, v1→v2 theme migration, waveform binary contract, Bayer/logo, window permissions, keyboard uniqueness/Shift/modifier/mode policy, hints, installation rollback and musical notation. The rules of both Windows installers are tests too. For the setup: the package's identity and permissions, the library kept out of virtualization, no way to end a running app, and the earlier installation removed only by its own uninstaller. `bun run installer:check` compiles both. None of that shows a page on screen. Browser contracts scope ACL to the local WebView and check native child wiring; Rust checks URLs/bounds. Musical tests use synthetic clicks/triads and prepared audio. Latest actual counts/results are in STATUS.

## Manual local test plan

Added automated regressions on 2026-10-26 cover cue after EOF without interrupting the other deck; rapid L/R-separated retriggers at 44.1/48/96 kHz; independent samples/transports/shared PCM; atomic A+B/load+play under queue bounds; allocator; bounded failed/stale prefetch. Help checks text/mappings/diagnostics/accessibility markup. These do not validate perceived audio, real WebView interaction or footer appearance.

The following is a **plan**, not a completed test record. Respect current authorization before launching/inspecting the app:

1. Load demo, play A, switch to mix/play B, check both crossfader ends.
2. Save distinct cues; jump; IN/OUT/loop; vary rate/EQ/filter/echo/master.
3. Trigger Z/X/C/V during deck playback, repeat with focus on buttons/inputs.
4. Import 44.1/48 kHz fixtures; verify duration and unchanged pitch across source sample rates.
5. Playlist add/remove/favorite/search; restart persistence; removal must never delete originals.
6. Queue EOF/advance with hidden window; pause must not advance, panic must stop queue.
7. Run `bun run visuals:mac:check` on Metal hardware for the automated in-memory scene checks. With visual review authorized, check Player → expanded → Mini → Mix, scroll clipping, overlays, keyboard focus, reduced motion, tray hide and resume at different screen scales. Confirm a single window, continuous audio, unchanged queue and responsive controls. Compare CPU/GPU and audio misses with visuals on and off at automatic, 128 and 256 frames.
8. Exercise the [output recovery sequence](#output-recovery) both with a queue and in Mix. Verify the old output survives a rejected change and a successful switch waits for Play.
9. Real MIDI learn/restart/disconnect/reconnect; inspect dropped/error state. Follow the [DDJ-SB Mac checklist](MIDI.md#macos-hardware-check) for transport, jogs, the two output pairs and the LPLBZ flow. See STATUS for terminal and silent-stream evidence.
10. Integrated browser: native panel bounds/focus, resize/footer expansion, dialog hide/restore, switch/leave/mini stopping audio, blocked navigation/popups and player/login compatibility.

11. Connect a rekordbox USB: sidebar entry, playlists in order, load with grid and cues, pads and colors; unplug during playback; plug in another with the same name.

12. Export to rekordbox with its library backed up: import one local and one USB track; cues, loops, colors and corrected grid at the same positions, no duplicate, other fields untouched, and accents and symbols in paths.

13. Pieces in the app: a real separation of a full track with its time and memory, stems on the decks, moving a folder and a drive, the quick select during a mix, and the limit reached.

14. **TODO** with a real camera: CPU against hands alone, pinch and lean used together without interfering, nearness as a usable axis, and Stutter and Recycler by ear.

15. Trigger FX by pressure and by ear, loop cues sent through `rekordbox.xml` to rekordbox, and the key colors and differences read during a real transition.

16. Touch: taps per control on a Force Touch trackpad and their timing, whether `webkitForce` arrives and a deep press stays comfortable and does not open a lookup, and no effect on audio at the fastest drag.

17. Camera: permission prompt, MANOS and CARA, the light going off on leaving Mix or switching apps and back on return, unplugging a camera, another app holding it, CPU use with and without VER, and whether the XY overlay lines up with a real hand.

18. Keyboard in real use, every badge against its action, keys during a drag in the app's own WebKit, and how many keys a real keyboard takes at once. Release FX by ear. A 4-channel interface: cue, MIXING, LEVEL and Touch Preview apart from the mains. XY on a touchscreen with two hands.

19. Mixing screen in the real app: the console against the hardware, rail and window controls, every style and theme, position stream smoothness and cost. Platter feel: scratch, bend, scroll. Each color and beat effect on each channel and master, tails, EQ kills, roll, slip, reverse and brake on real music, with and without key lock, watching for dropouts. MIDI toggles and roll on a controller. A real variable-tempo track.

## Paused restart and queue

Run `cargo test --locked -p curado --lib -- resume:: playback::` and `bun test src/lib/queue.test.ts`. The native test uses temporary SQLite data, generated WAV files, the production decoder and two offline renderers. It closes the first session after the callback confirms the second occurrence of an ID but before the next queue tick. It reopens at a different rate and checks silence, source times, loop, repeat and index. Additional cases cover a missing file, deleted IDs, an offline registration, corrupt state, write refusal and retry, late prefetch, manual loading, Mix and panic.

Manual verification remains open. With a disposable library, reorder, shuffle and remove entries near EOF. Pause, use next and previous in both window sizes and change repeat. Quit from the tray while playing, relaunch with a missing disk, then reconnect and relaunch. Check the notice, the available deck, the exact current occurrence and silence until Play. Test a large queue, keyboard focus, hidden startup with an explicit suite action and quitting with no output.

## Playlist order and Mac media controls

Run `bun test src/lib/playlist.test.ts` and `cargo test --locked -p curado --lib playlist`. Cover both directions, the 500-row page boundary, preserving hidden positions, stale submissions and invalid permutations. A failed second update must roll back the first. Reopen SQLite and compare the sequence read by the library and the suite.

On macOS run `cargo test --locked -p curado --lib media::` and `bun run media:mac:check`. The first uses offline audio and temporary files. The second compiles the Objective-C adapter against simulated command and Now Playing centers, including main-queue delivery, seek, button availability, teardown and a late update. It does not register real keys. Verify `otool -L target/release/bundle/macos/curado.app/Contents/MacOS/curado` lists MediaPlayer.

Manual cases remain open. Play a playlist, reorder it in a filtered view, undo, save a BPM sort and verify the active queue is unchanged. Restart and compare the saved order in Player, Mix and the suite page. With another audio app active, check that a paused restore leaves the keys alone. Start Player, hide the window and check play, pause, previous, next, headset buttons, Control Center position and title, repeat boundaries and an unavailable file. Switch to Mix while a skip is decoding, then try panic, output loss, reconnect and quit. Confirm no stale action starts either deck.

## Controllers and sound

Session 5 · Apple Silicon, 2027-01-01. Repeat against the same engine and record the pin, rate, block size, output and controller separately. The first command lists MIDI ports. Replay reads a fixture and sends nothing to hardware.

```sh
bun run midi:probe
bun run midi:probe --replay vendor/nu9ve-core/rust/nu9ve-midi/tests/fixtures/ddj-sb-2026-11-22.txt
cargo test --locked -p curado-midi --example midi_probe
cargo test --locked -p curado --lib -- live_controls live_grid
cargo test --locked -p curado-audio --lib -- master_and_pre_fader leaving_mix ddj_loop_lengths
bun test src/lib/pad-keys.test.ts src/lib/hints.test.ts
```

- **Input.** The only MIDI input listed was Komplete Audio 6 MK2. The DDJ-SB fixture yielded 18 gestures across 13 recognized controls from 1,165 messages. Synthetic turns covered both directions, decks and surfaces. The offline app used the preset, extra test mappings and temporary SQLite. A roll survived release of an older pad and stopped on disconnect. Separate touch voices ended independently. A saturated command queue accepted a deferred release. The grid released its roll on page change, disable, overflow and simulated port loss.
- **Routing.** At 48 kHz two synthetic sources with distinct stereo ratios verified master 1–2, closed-fader PFL 3–4, a half mix, master cue, headphone mute and silence on extra outputs 5–6. With known 120 and 125 BPM source grids, the synced deck stayed within one output frame of the master’s beat phase at the sampled positions after wrapping 1, 2, 4 and 8 beat loops at 44.1 and 48 kHz. This measures transport positions. Listening remains open.
- **Timing.** The [render probe](AUDIO-TIMING.md#session-5-regression-check) measured repeated starts offline and on the six-channel Komplete with digital silence.
- **Initial analysis before the DJ pass.** On a local collection with existing grids, `bun run music:eval --split holdout --limit 100 --threads 2` read 100 of 166 located matches. One version mismatch was excluded. All decoded. Of 99 compared, 64 were within ±0.1 BPM, seven doubled tempo and six halved it. Of the 64 tight matches, 54.7% also agreed within 20 ms of phase. Bar alignment agreed in 36 of 50 comparisons. The report contains aggregate agreement only. Keep this set separate from tuning.
- **Shared analysis before refinement.** In a temporary package, the pinned `nu9ve-music` passed 13 unit tests and the vector suite using `data/music` from the same upstream commit. Known misses remain visible. A 70 BPM example returned 140, and a 174 BPM example returned 130.5. No shared detector or analysis cache changed.

For hardware acceptance, follow [the physical checks](MIDI.md#macos-hardware-check). In each Mix layout, change pad mode on one deck, hold two pads, change focus and release in reverse order. Try a mapped controller with the window focused and hidden. Repeat with the Launchpad alone, beside the mixer and through the agent. Log reconnection time, stale presses, MIDI drops and physical input-to-DAC latency. With monitoring levels down initially, check the left and right of each output pair separately, PFL with the channel closed and preview with no master bleed. Compare transitions, limiter, auto gain, EQ, key lock and loop seams by ear. Record each song’s independently checked tempo and beat positions outside the repository.

## Stems and rekordbox

Session 7 on Apple Silicon, 2027-01-01. The [controls](CONTROLS.md#live-stems) are in development.

- With `CURADO_TEST_PYTHON` set to an existing separation environment, run `cargo test --locked -p curado --lib stems::tests::real_ -- --ignored --test-threads=1 --nocapture`. Demucs MLX 1.6.1 and the cached `htdemucs` model produced four 8 s FLACs from a generated stereo signal in 11.24 s and 3.11 s on successive runs. Cancelling during separation of a 60 s signal returned after 39 ms and 631 ms respectively and left the temporary store empty.
- The second run committed the four outputs to temporary SQLite, counted 14,112,000 bytes of decoded PCM for the 44.1 kHz source and parts, loaded one deck, toggled two parts in the same block, sought and recovered paused at a different output rate. A low budget and a damaged part both rejected the set. The ordinary tests repeat the flow with generated parts. The engine tests cover all 16 selections, mismatched rates, impulse alignment, stale requests, independent decks, Player reset and the [callback and mute measurements](AUDIO-TIMING.md#session-7-prepared-stems).
- `cargo test --locked -p curado --lib rekordbox_import::` round-tripped two registered tracks through the exporter and reader with a Unicode path, escaped attributes, a cue at zero, an eighth-pad loop, colors, a memory loop, a 4/4 bar, key and ordered playlists. Repeating it added nothing. Tests cover loaded tracks, preserved edits, unsupported tempo changes, unknown paths, external entities, malformed documents and rollback after an injected SQLite failure.
- The connected USB's unencrypted `export.pdb` yielded zero tracks. `real_import` and `real_xml` ran with an in-memory library and a temporary XML destination. This is only an empty-export check. No encrypted database was opened. Verify a populated export and both XML directions in a separate, backed-up rekordbox collection and on hardware.

## Suite integration

Session 6 on Apple Silicon, 2027-01-01. All catalog fixtures used temporary state and all controller playback tests used an offline renderer.

- `cargo test --locked -p curado --lib nuun::` covers absence, invalid roots, offline and duplicate locations, revision and digest mismatches, moved files, retained loop IDs and rejection of an unproven match.
- Run `cargo test --locked -p curado --lib installed_nuun_with_empty_catalog -- --ignored` with a verified installed nüün engine. It uses a private empty state directory. For `real_catalog_in_temporary_folders`, set `NUUN_FIXTURE_ENGINE` to the nüün test engine and `CURADO_NUUN_FIXTURE` to its temporary fixture root with a `state` directory and an `intro` project containing one WAV. Both checks passed. The fixture returned a single eligible track, rejected a stale revision, decoded the file and kept a single registration after a second request.
- The installed engine correctly reported the fixture's synthetic volume identities as offline. On a separate temporary copy of the test catalog, the same WAV passed the full selection and decode check with a local work directory identity registered by the installed engine. This used a temporary catalog prepared for the test. curado only called read methods.
- `suite_playlist_actions_drive_the_player` exercised ordered and shuffled suite actions, repeat-all and an unknown playlist. The SQLite playlist stayed in order and the failed request preserved the queue. Startup tests simulated failures, delayed checks and first-use decisions. A separate harness ran 13 pinned surface client and session tests with local sockets and simulated messages.
- A second temporary harness ran the pinned IPC tests and the registry examples from the same upstream revision. All 14 child engine checks and 24 client, installed and registry tests passed. The additional signed-app test accepted the installed curado signature and rejected a different team ID without starting the app. The child test uses `harness = false` as in the pinned manifest. This covered simulated live routing, retry on busy, rejection of incompatible replies, timeouts and installed fallback.
- An isolated Cargo harness included curado's `agent.rs`, `installed.rs` and `suite.rs` with the pinned IPC, engine, progress and surface crates. `cargo check --target x86_64-pc-windows-msvc --all-targets` including the surface tests and Clippy for the library passed. The IPC tests, including the Windows pipe cases, also passed a separate target check. This checks types only. Full cross-checks of the app and agent stopped at missing MSVC C and C++ headers for SQLite, Signalsmith and ring. No Windows binary ran.
- Check [Windows installation and controllers](WINDOWS.md#suite-integration), actual hardware, visual behavior, physical volume removal and a live nüün handoff separately. The fixtures exercise process discovery and direct child engines.

## DJ grid comparison

Apple Silicon, 2027-01-01, after the initial session 5 check. The [offline pass](ARCHITECTURE.md#musical-analysis-and-control) uses the pinned `nu9ve-music` at `1b9bc8d`. Both versions see the same decoded samples. A file-name hash selects the split. Use only `dev` to tune and inspect per-track results. Run the reserved split once the implementation is fixed. Use a new collection for the next independent evaluation.

```sh
cargo test --locked -p curado-audio dj_grid
cargo test --locked -p curado-audio --example grid_eval
bun run music:eval --split dev --limit 1000 --threads 3
bun run music:eval --split holdout --limit 1000 --threads 3
```

The evaluator reads local rekordbox analysis files and audio without writing to either library. The default report contains aggregates. Optional `--rows` writes anonymous numerical results by format in stable job order. Of 169 development and 166 reserved matches, the duration check excluded one and two respectively. All decoded. Agreement with stored grids can reflect different interpretations of the same recording. File names and duration cannot prove identical versions.

| Paired criterion                          | Development, core → curado | Reserved, core → curado | Reserved gained / lost |
| ----------------------------------------- | -------------------------- | ----------------------- | ---------------------- |
| Tempo within ±0.1 BPM                     | 120 → 129 / 168            | 109 → 113 / 164         | 4 / 0                  |
| Phase under 20 ms on common tempo matches | 69 → 75 / 120              | 55 → 62 / 109           | 9 / 2                  |
| Downbeat on commonly comparable bars      | 72 → 77 / 98               | 56 → 57 / 81            | 4 / 3                  |
| All three on the full split               | 54 → 65 / 168              | 43 → 52 / 164           | 13 / 4                 |

- **Method.** `core` gives the baseline, `result` the app estimate and `paired` the intersections and losses. At the eighth beat and eighth from the end, measure the signed distance to the nearest **predicted** beat using its own period. Earlier reports used the shorter of reference and predicted periods, which understated drift for slower estimates. Phase agreement uses the first point. The endpoint difference can wrap. Bar comparison requires tempo within 0.5 BPM, phase under a quarter of the mean reference beat and a labeled first beat. Round the downbeat difference to whole predicted beats and compare modulo four.
- **Limits.** On the reserved split, 11 double tempos remained. Half tempos fell from seven to five. Seven tracks still had no tempo. Among the app’s 113 tempo matches, 65 met the phase threshold. Of 99 comparable bars, 70 agreed. The common bar gain was only one track. Check disagreements by ear against independently annotated beat and bar starts, including pickups, breakdowns and tempo changes. Current grids are constant 4/4 unless a separate beat map is in use.
- **Cost.** Median analysis time on the reserved split went from 134 to 170 ms per track with three workers. Maximum went from 482 to 533 ms. This excludes decode and playback. The extra analysis runs only when estimating a grid.
- **Controlled signals.** Five regression tests cover stereo cancellation, a silent lead-in, phase wrapping, half time, a broken drum pattern and protected metadata. Two evaluator tests check slow drift and changing denominators. SQLite tests cover stale writes, relinks and reopening with v3, manual and imported grids plus a tempo map. For the suite comparison, copy the pinned crate and matching `data/music` into a temporary tree. Run its unchanged tests, then run a separate copy of `tests/vectors.rs` with `dj_grid::analyze` and `truth` for every case, including known misses. All 14 recipes met the specified checks, including 70 and 174 BPM and the bar starts at 128, 140 and delayed 100 BPM. Known misses remain in the shared crate.

## Physical Komplete periods

[Hardware probe](../scripts/komplete_probe.py) for the default Komplete Audio 6 MK2 at 48 kHz on Mac. First close other audio clients or arrange an idle test window. Fixed requests below temporarily set the HAL frame size and request the same size on the named CPAL stream. Other clients can be affected. Omit `--frames` to leave the current buffer untouched. The wrapper refuses a busy interface before changing its size. Reserve `--shared` for an explicitly authorized test where all affected clients can tolerate a possible interruption.

```sh
cargo build --release --locked -p curado-audio --example render_probe
bun run visuals:mac:check
python3 -B scripts/test_komplete_probe.py
python3 -B scripts/komplete_probe.py --jobs 2
python3 -B scripts/komplete_probe.py --frames 128 --jobs 2
python3 -B scripts/komplete_probe.py --frames 128 --stem-rate 44100 --jobs 2
python3 -B scripts/komplete_probe.py --frames 256 --stem-rate 44100 --jobs 2
```

Compare each case with `--no-viewer` and with zero background jobs. Reverse the order on a repeat. Each job is an independent offline mix rendering six synthetic sources with effects, visual capture, key lock, repeated starts and 44.1 kHz stems. No extra output device is opened. The default 15-second device run sends silence. Use `--seconds 90` with a fixed period for a longer run (15–120 seconds). The control thread feeds the viewer probe every 50 ms with the render's actual master meters, waveform, spectral bins and pulse. The ten production shaders cycle across four moving anchors in memory. The GPU test waits for submissions and bypasses the live window, WebKit composition and display clock.

The wrapper verifies the default identity and reads the HAL property before, during and after each measurement. A client can read a different value from another process. The delivered callback lengths, count and timestamps establish the actual stream period. It rejects mixed callback sizes, slices, wrong formats and an inactive viewer. Check `original`, `observed`, `restored` and the measured `frames` together. The guard attempts restoration on normal exit, exceptions and handled interrupts. Disconnects, force kills and external changes can defeat restoration. Verify the original setting before resuming work. No volume, routing, sample rate, library or app preference is written.

Keep all misses. The timer covers the scratch render and initial silence fill. `streamGaps` counts nonincreasing CPAL callback timestamps and advances over 1.5 times the previous period. These timestamps come from CoreAudio host time. A render over budget and an irregular timestamp are separate observations. Neither measures physical latency or proves an audible dropout. Repeat A1–A3 on the installed candidate with listening, loopback and a long set.

## Viewer load on Mac

Run `bun run visuals:mac:check`. It compiles the adapter and runs the motion, pressure and shader checks without launching curado. To repeat the [paired comparison](AUDIO-TIMING.md#viewer-under-load), build the release probe below first. Use an idle 48 kHz Float32 output. The probe sends silence to the default device and times synthetic audio in preallocated memory. It never requests a buffer change.

```sh
cargo build --release --locked -p curado-audio --example render_probe
target/release/examples/render_probe --silent-device --key-lock --stems --restarts
target/curado-visual-tests --load &
gpu=$!
# Start after “GPU load ready” and verify that the GPU run ends after the audio run.
target/release/examples/render_probe --silent-device --key-lock --stems --restarts --visual-analysis
wait "$gpu"
```

Repeat in reverse order. For the [key-lock comparison](AUDIO-TIMING.md#key-lock-at-128-frames), alternate old and new binaries in both orders with analysis and Metal. Keep all startup samples. To test smaller internal renders, add `--slice-frames 128` or `--slice-frames 256` to both audio calls. The GPU probe cycles four layouts and ten shaders for 18 seconds using the lower rendering budget. Separate processes share system load. The GPU receives synthetic uniforms independently of the audio probe. Compare elapsed deadlines for complete physical blocks separately from internal slices. Check display cadence, composition, audible continuity and real small-buffer behavior in the manual plan.

## Output recovery

The workspace tests inject failed and successful output changes, simulate a long callback gap, check silence and bounded teardown, and exercise a 48 → 44.1 kHz restore. They also compare curado’s stereo loudness adapter with 23 pinned recordings. To exercise an actual Mac device silently, use the optional test below with the system buffer. The separate probe renders synthetic audio offline. Its visual capture flag requests samples without opening a window.

```sh
cargo test --locked -p curado-audio silent_coreaudio_reconnect -- --ignored --nocapture
cargo test --release --locked -p curado-audio --lib -- pitch::tests resample::tests allocation_tests --test-threads=1
cargo build --release --locked -p curado-audio --example render_probe
target/release/examples/render_probe --visuals --key-lock --restarts --seconds 16
cargo test --locked -p curado-audio --example render_probe
for frames in 128 256 512 1024; do
  target/release/examples/render_probe --seconds 32 --frames "$frames" --visuals --stems --key-lock --restarts
done
target/release/examples/render_probe --visuals --key-lock --restarts --stagger --seconds 16
/usr/bin/time -l target/release/examples/render_probe --visuals --key-lock --seconds 300
# Optional on Mac with a 48 kHz Float32 default device, automatic buffer.
target/release/examples/render_probe --visuals --key-lock --silent-device --restarts
target/release/examples/render_probe --visuals --key-lock --silent-device --stagger
/usr/bin/time -l target/release/examples/render_probe --visuals --key-lock --silent-device
/usr/bin/time -l target/release/examples/render_probe --visuals --varispeed --silent-device
/usr/bin/time -l target/release/examples/render_probe --visuals --silent-device
```

For a [key-lock comparison](AUDIO-TIMING.md#small-buffer-optimization), build the same probe against both engines. Use `--source-rate` and `--stem-rate` offline to cover conversion from 44.1, 48 or 96 kHz. The default source rate is 48 kHz and the parts default to the source rate. Check tone, attacks, mute response, allocator behavior and scalar equivalence independently.

```sh
cargo test --locked --release -p curado-audio --lib -- pitch::tests stems::tests allocation_tests --test-threads=1 --nocapture
cargo test --locked -p curado-audio --example render_probe
target/release/examples/render_probe --seconds 32 --frames 128 --source-rate 48000 --stem-rate 44100 --visuals --stems --key-lock --restarts
# Optional, silent on a 48 kHz Float32 Mac output with whole multiples of the requested slice
target/release/examples/render_probe --silent-device --slice-frames 128 --visuals --stems --key-lock --restarts
```

On a device, `--slice-frames 128` or `--slice-frames 256` times consecutive small renders inside each callback. It leaves CoreAudio on the automatic buffer. `--source-rate` and `--stem-rate` select synthetic PCM rates (44100, 48000 or 96000) independently of the 48 kHz device. Use `--stems --stem-rate 44100` to exercise converted parts. Compare `isSlice: true` rows only to their own duration. The full callback row includes all slices and measurement overhead. Never combine the two counts or treat the render slices as a hardware buffer setting. The restart counter uses renderer calls and can trigger more often with smaller slices.

Compare with the [recorded measurements](AUDIO-TIMING.md). Offline, `--frames` selects 128, 256 (default), 512 or 1024 stereo frames. `--restarts` switches both decks back to 1× after 4,096 frames and reapplies the target rates every 8,192 frames. The report counts whole blocks. The silent device uses the driver’s buffer for 15 seconds and rejects `--frames` and `--seconds`. `--stagger` delays B by one block in the probe only. Offline `startPeaks` covers both blocks of a staged start at 128 and one block at larger sizes. Staggering includes one additional block. Compare whole-run percentiles with earlier probes that sampled only the first block. Both options require `--key-lock`. On a device, use one option at a time. The control thread can send B after the first callback or alternate rates after at least 16 callbacks. `confirmedStarts` counts observations of both target rates. Commands can land in different blocks.

The optional `--silent-device` run measures 15 seconds on a CoreAudio callback. The device receives zeros. The same six sources render into a separate preallocated buffer. Both `--key-lock` and `--varispeed` start A at 1.06× and B at 0.94×. Only the first keeps pitch constant. Omit both for 1×. Group elapsed times by actual block size. Record the first block and zero-based worst index within each group. Compare each to frames / sample rate. This excludes the host’s own work before and after the callback and cannot detect an audible glitch.

1. Record device, driver, rate, channels and buffer. Start without a device and connect one. During playback change the system default and verify the Mac stream stays on the selected device. Reject an unavailable device and an unsupported buffer. Confirm the original queue and next transition still work.
2. Disconnect during playback and at a track boundary, reconnect, sleep and wake. Check that no speaker, cue or sample starts on its own. Recover in Audio. Check index, repeat, source position, loop, levels and cue routing before Play. Repeat with duplicate IDs, a new rate and the source drive removed.
3. Repeat changes while moving controls. Confirm a stale candidate cannot overwrite a command and a stopped worker releases its stream. Check exit and reopen. For two hours play six sources with effects while importing and running visuals. Record callback distribution, input-to-DAC latency, memory over time, clipping and observed dropouts.

## Measurement

Synthetic clicks/triads do not certify musical accuracy, and `bun run music:eval` measures agreement with stored rekordbox grids, not truth. Before claiming professional analysis/sync: known-tempo and variable-tempo corpus, silent intros, human timing, unpitched percussion, ambiguous/modulating keys and every supported rate/transpose. Listen for transient/stereo-phase/bypass quality, loop fades on real material and limiter pumping; measure total memory during preparation/cancel/mixing under load. Music probes measure no DAC/perceived quality.

Process RSS alone is not Tauri's total memory: WebKit/GPU have separate processes. CPU percentage does not prove glitch freedom. Callback budget = frames/sample_rate, 256/48000 ≈5.33 ms. Compare P50/P95/P99/max under load. Measure end-to-end latency by loopback/timestamps: buffer + OS + hardware + scheduling.

Offline tests do not validate DAC/hardware jitter/perception. Do not claim exclusive backend, ASIO, extra RT priority or zero-copy without checking actual configuration. Keep the [historical callback outlier](STATUS-2026.md#automated-baseline--2026-10-25) alongside newer probes.

## Known risks

Controlled listening comparisons of interpolation, EQ, filters, effects and limiting remain open. The [986-track comparison](STATUS-2026.md#console-as-an-rx3-measured-key-tempo-maps-and-damaged-files--2026-10-30) found 58% tempo agreement with rekordbox and 67% phase agreement within 50 ms among tempo matches. Independent annotations are still needed. Decode cancellation and the 180 s deadline are checked between packets. Expand mutation coverage and test blocked reads. Repeat [controller checks](MIDI.md#macos-hardware-check) after mapping changes.

Appearance tests cover math/configuration, not screenshots. The authorized web-preview review covered curado at 1100/1440 px without audio; loaded native decks, alternate styles and later changes remain unreviewed. Further Computer Use/visual tests require explicit authorization. Existing screenshots may be reused in docs without becoming evidence of current validation.

## Release licensing

curado's code is MIT OR Apache-2.0. For each new package, check [Licensing](LICENSING.md), dependency and source obligations, font notices, asset rights and the actual signature. Record what ships in that package separately from a local development build.
