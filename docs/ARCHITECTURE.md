# Architecture and contracts

## Main flow

```mermaid
flowchart LR
  UI[React / WKWebView] -->|validated actions| APP[Tauri / Rust services]
  MIDI[Native MIDI / 2 ms worker] --> APP
  TRAY[Menu bar / tray] --> APP
  APP -->|bounded queue| AUDIO[CPAL callback / transport + DSP]
  DB[(SQLite / WAL)] <--> APP
  DECODE[Symphonia worker + three-band analysis] -->|immutable PCM| AUDIO
  DECODE -->|waveform BLOB| DB
  AUDIO --> OS[CoreAudio / WASAPI / ALSA]
  AUDIO -->|atomics / snapshots| TELE[20 Hz telemetry worker]
  TELE --> UI
  AUDIO -->|snapshot| VIS[Independent visual worker]
  VIS -->|latest frame / 20 Hz| METAL[Embedded MTKView]
```

## Ownership and state

| Domain                         | Authority                                | Persistence                            | Frequency                                                                |
| ------------------------------ | ---------------------------------------- | -------------------------------------- | ------------------------------------------------------------------------ |
| Transport, position, loop, DSP | `Renderer` and eleven `Deck` instances   | A/B bookmarks in SQLite, DSP in RAM    | Per sample/callback                                                      |
| Commands                       | `EngineHandle`                           | None                                   | Queue of 256; at most 64 consumed per callback                           |
| Library, favorites, playlists  | SQLite `Database`                        | WAL, foreign keys, schema v4           | On-demand worker                                                         |
| PCM and waveform               | Symphonia + `analysis`, outside callback | Temporary PCM; waveform BLOB in SQLite | One decode at a time                                                     |
| Playback queue                 | `playback::Queue`                        | Order in SQLite, one clip in RAM       | 50 ms native worker                                                      |
| Library selection              | React                                    | Temporary                              | Interaction                                                              |
| Keyboard shortcuts             | TypeScript registry, validated in Rust   | SQLite `settings`                      | Interaction                                                              |
| MIDI mappings                  | `Midi`                                   | SQLite `settings`                      | Minimal input callback + 2 ms worker                                     |
| Visible audio state            | Engine snapshot                          | None                                   | 20 Hz; approximate consistency across fields                             |
| Visuals                        | Canvas or in-process Metal               | Latest frame only                      | Up to 60 FPS on Metal, 24 requested in thumbnails, Canvas capped near 30 |
| Appearance                     | `theme-store.ts` / `preferences.rs`      | SQLite `settings`, theme v2            | Interaction                                                              |
| Keyboard feedback              | `feedback.ts`, direct DOM                | None                                   | Per key, no React render                                                 |

Telemetry never causes the UI to re-emit an action. No PCM crosses IPC. Library UI is separate from telemetry consumers. Slider parameters coalesce for 16 ms; transport goes directly. Focused hotkeys follow DOM → IPC → Rust queue without waiting for React. They are not sample accurate; MIDI bypasses the WebView. Web Animations illuminate `data-action`/`data-key` controls, keycaps and the HUD in the input handler, without reading layout or awaiting the engine.

Mix offers RX3, DDJ-SB, classic curado, Compact and Monitor. The selector
writes only `curado.mix-layout.v1` to frontend localStorage, with RX3 as the
default when storage is missing or invalid. The recognized MIDI preset may
mark a suggestion in the toolbar. Layout selection remains independent of
controller recognition, bindings, the native mode, queue and audio output.
RX3 and DDJ-SB use the same actions and snapshots. DDJ-SB Browse and LOAD
call the same current-list handlers as MIDI and keyboard, including device
libraries. Per-deck pad modes and the DDJ-SB on-screen SHIFT toggle are local
presentation state. A screen jog gesture releases on unmount. RX3 uses
CSS zoom with a 65% floor and DDJ-SB uses scrolling at its minimum usable
width. See [Mixer views](MIXER-VIEWS.md).

`ContextHelp` delegates `pointerover` and `focusin` once per mount, not `pointermove`. `hints.ts` resolves exact actions/current mappings and derives transport/routing diagnostics from snapshots. Help never controls audio, extrapolates position or writes preferences. Unspecified controls use their label/title and fallback text. Its fixed footer row expands the shell's reserved height and repositions notices.

## Waveform and UI rendering

`analysis::WaveformBuilder` consumes each decoded frame without a second pass: 50 bins/s, each `[peak, low, mid, high]` as linear `u8`, using one-pole splits at the EQ's 220/2600 Hz. `analysis::encode` prepends `[1, 50, 0, 0]`; SQLite stores the BLOB (~48 KB for four minutes), returned by `track_waveform` as raw `ArrayBuffer` via `tauri::ipc::Response`, not JSON.

`get_library` excludes peaks. UI requests only displayed track waveforms, with a bounded 24-track FIFO cache. Pre-v3 tracks have `waveform NULL`; the next deck load fills it through non-overwriting `fill_waveform`, and UI requests it again.

Overview canvas repaints for data, size or theme changes. Position, played area,
loop and cues are DOM overlays. Detail renders 1,024-bin tiles on demand and
keeps four tiles per deck. Original-time mode spans eight source seconds and
the default tempo-scaled mode spans eight output seconds at the current deck rate. Beat
lines, loop bounds and pointer seeks use the same geometry. The overview
retains the full track. Playheads and platters derive position from native
snapshots and the 60 Hz position stream. Platter centers show elapsed source
time, the native deck BPM (local beat grid times the tuning rate), and the
estimated sounding key from the track key and current tuning.
Mix deck readouts show Camelot and conventional key names together. The
workspace stores which notation appears first, independently of the layout.

## Engine

Slots 0/1 are A/B; 2–9 are one-shots. Each deck uses immutable stereo PCM, fractional position and windowed-sinc interpolation (`resample.rs`). Actions addressing a Beat FX unit or a touch unit use slot 2 for the master's; a channel's three effect slots are named by the kind (`fxSlot1On` … `fxSlot3Kind`) with the deck as slot (ADR-052). Rate multiplies the step. A/B key lock and transposition run in real time, described below. Mono outputs downmix L/R; extra output channels are silent. Files with more than two channels are explicitly rejected.

Outputs 3 and 4, on a device with them, are a cue bus: pre-fader channels marked CUE plus slot 10, the preview, mixed with the main by MIXING. On fewer channels the preview goes to the main at half level. Slots 0/1 are decks, 2–9 samples and 10 the preview.

Signal chain: source → trim and auto gain → Linkwitz-Riley EQ at 220/2600 Hz, out of the path when centered → 24 dB LP/HP, likewise → Sound Color FX → gain → beat echo using output BPM (feedback ≤.55) → channel Beat FX → effect slots 1, 2, 3 (one shared depth and division) → touch unit (four voices in series) → A/B crossfader, or .5 × sampler level for samples → master Beat FX → master touch unit (two voices) → master → limiter. Every unit after the fader is a `BeatFx`; one that is off and silent for a whole echo line sleeps and costs nothing until a setting wakes it (ADR-052). Gains, crossfader, EQ, wet and filters are smoothed. `fx.rs` holds the effects and `loudness.rs` the BS.1770 measure taken on the loading worker, through the suite's `nu9ve-loudness` (ADR-038). Slip keeps a shadow position, published as the snapshot's `real` while the deck will return to it; a roll returns to it unless `rollSlip` is off and slip is too, and then carries on from inside the rolled section; reverse, scratch and brake use plain playback instead of the stretcher.

`limiter.rs` is stereo-linked with a 1.5 ms look-ahead, 120 ms release and −1 dBTP ceiling (0.891). A 12-tap Hann-sinc detector reads three positions between samples, and a sliding minimum followed by a box average guarantees the gain has reached a peak's requirement when that peak leaves the delay line. It adds a constant 77 frames at 48 kHz (1.6 ms). Below the ceiling its gain is exactly 1, so it only delays. Buffers are sized at engine creation; non-finite samples become silence. A final clamp stays as a safety net, and `clipped` counts only samples it touched. Snapshots expose `limited` frames and `limiterDb`, a reduction held for 200 ms so 20 Hz telemetry cannot miss a short event.

Transport changes never step the audio or fade the destination's attack. Each deck has a main voice and one outgoing voice, mixed before the EQ with raised-cosine gains that sum to one, so a fade cannot add level.

- **Pre-roll (`preroll_to`):** cues, play and sample retriggers start 3 ms early and reach their target at exact unity gain, so a kick on a cue is intact. This delays that attack by 3 ms relative to the command. Nothing precedes the start of a file, so a target within the first 3 ms plays immediately at full level.
- **Loop boundaries (`wrap_loop`):** the two voices meet exactly at the boundary over 8 ms. The old voice ends at OUT, never reaching the next beat's attack, as the new one reaches IN at unity. This adds no delay. The fade shortens to half of very short loops; a loop with no audio before IN starts there directly while the old voice fades past OUT.
- **Other changes:** seek, nudge and sync alignment land exactly on their target and crossfade over 3 ms. Pause and panic stop the position immediately while real audio fades out. A retrigger during a fade keeps the louder of the two voices.
- **Replaced PCM:** a load moves the old clip to `tail_clip` while the outgoing voice reads it, then returns it through `retired` at a later block, or at once if nothing reads it. Each command retires at most one clip per deck, within the two free slots the callback reserves. Fade lengths and master/crossfader smoothing derive from the sample rate.

Loading retains each slot's FX. A/B reset tempo to 1×, transpose to 0, key lock on and sync off. Loading the master disables follower sync. An [output replacement](#output-recovery) restores confirmed clips paused on a new renderer.

`Cue(i)` atomically jumps and plays that slot; no clip means no start. A saved cue plays exactly where it was stored: quantize never moves it on recall, which later imported cues rely on. Unsaved cues read 0:00 and start at the first grid line, because the current storage cannot tell them apart from a cue saved at 0:00. `SetCue(i)` saves without transport changes. Seek/nudge preserve playing/paused state. A jump outside the loop disables it. With Q on, SET CUE, IN, OUT and beat loops use the nearest beat. Only the tail-fitting of a loop near EOF rounds down, and OUT moves one beat past IN if its nearest beat is not after it. `playBoth`, `pauseBoth`, `cueBoth(i)` use one queue entry and apply to A/B before the first sample of the same block, leaving samples/gains/crossfader/master alone. Player mode blocks them in native and keyboard policy. Individual commands may land in different blocks. Musical sync/deferred cues are separate from explicitly linked block-boundary transport.

## Musical analysis and control

`nu9ve-music` (the suite's crate, formerly curado's `music.rs` and `beat.rs`, ADR-038) analyzes the whole track after decoding, as an additional offline pass separate from waveform construction; its `beat` module provides the initial grid, and FFT/chroma/major-minor profiles give the key. The engine re-exports it as `curado_audio::music`.

1. **Onsets:** log-energy rise per 5 ms in three bands (below 180 Hz, 180–2200 Hz, above 2200 Hz), each normalized.
2. **Tempo candidates:** an autocorrelation comb over the combined curve, kept to 70–180 BPM. The comb rejects readings that are too fast and phase coherence rejects those too slow. 70–90 and 140–180 BPM can read either way; the fast reading wins through 165 BPM, and beyond that only with a kick on every beat or a clear backbeat.
3. **Exact tempo:** epoch folding. Attacks wrapped onto one period pile up only if the period is right, so a whole track resolves tempo much better than a window. Round tempos win when the audio cannot tell them apart.
4. **Phase:** all bands folded onto one beat. The combined rise favors kicks, though a strong offbeat can still win. A full-rate search around the strongest beats then finds the real start of the attack, and the grid sits 1 ms before it.
5. **Bars:** the first sound and the top of the track are the starting belief; kicks on 1, backbeat energy on 2 and 4 and section changes on a downbeat have to outweigh it. `downbeat` stores a position in seconds, so editing BPM or offset cannot invalidate it. Bars are displayed and editable; sync still works per beat.
6. **First sound:** the first sample within 50 dB of the peak. An unsaved cue starts there, on the grid with Q.

curado applies a second, offline 4/4 pass in `crates/audio-engine/src/dj_grid.rs`. It requires an automatic 70–180 BPM estimate, at least 16 seconds and a sample rate of 8–192 kHz. It reads at most the first ten minutes, measuring bass, residual and sample differences separately per channel before combining power. The three working arrays use about 4.2 MiB at the cap. No new work runs in the audio callback.

- Normalized attack correlations at half, one, two, four and eight beats compare competing pulse rates and triplet subdivisions. Prefer the original estimate when the evidence is ambiguous.
- Fold attacks into one beat, favoring the first audible attack. With unchanged tempo, retain the original sample-level timing unless a competing pulse aligns with the opening. Low-confidence unchanged tempos keep the whole grid.
- Compare repeated bass accents and energy changes across one, four and eight beats at each position in a four-bar phrase. Signed beat numbers preserve a downbeat just before the first nonnegative grid line.

The [paired evaluation](QUALITY.md#dj-grid-comparison) measures the effect on new estimates. Core’s original `bpmConfidence` is `1 − 1/folding`, how clearly attacks pile up. It is the track's own evidence, not a probability, and it does separate right from wrong tempos against stored grids (see the [beat analysis comparison](STATUS-2026.md#whole-track-beat-analysis--2026-10-30)). No BPM is reported without level movement over 200 ms, a pulse standing out from other tempos and minimum folding. Default analysis estimates a constant grid. A track can also use an imported beat map or an opt-in tempo map from `track_follow_tempo`. Modulation is not detected.

**Timeline:** decoding deliberately keeps encoder delay. Against stored grids, rekordbox's MP3 timeline includes it, so curado's positions match rekordbox's directly; trimming with Symphonia's gapless option moved grids about 25 ms away from them. `first_sound` skips that silence for cues.

Versioned analysis with a manual flag lives in `settings["music:<id>"]`. Library data includes it optionally; a track's estimate is recalculated on load or reanalysis when older than `ANALYSIS_VERSION`, so listings show the older BPM until then. Loading preserves current v3 estimates, manual corrections and imported grids. Explicit reanalysis replaces the selected grid. Workers check the path and saved grid again after decoding so a concurrent edit or relink takes precedence. A separate tempo map remains untouched. Editing accepts registered IDs and validated values, saves to SQLite and updates metadata for every renderer slot holding the track. Original tags are never written.

`bun run music:eval` compares the analysis with the grids rekordbox stored on this machine, reading `ANLZ0000.DAT` and never `master.db`, and prints aggregates without titles or paths. A hash splits tracks into `dev` for tuning and `holdout` for reporting. rekordbox is a reference, not ground truth; its local analysis files carry no cues and only a file name, so audio is found by unique name. A USB export does carry cues, and `real_bars_against_hot_cues` compares bars with them.

Each deck starts with Q enabled and has beat-loop length and sync state. Master guides tempo/phase; follower derives rate from both BPMs. Tempo changes apply in the block they arrive, with or without key lock. Sync never starts transport.

Phase alignment moves a playing follower to the nearest matching beat. It happens once per triggering event, with no continuous correction, so a grid error still drifts. Nudges and pauses do not trigger it, so a nudge on either deck changes the relative phase until the next realignment. A paused follower keeps the position it was given and aligns when it starts. With SYNC+Q, follower cues start their pre-roll per sample so they land on the next master beat, on the nearest grid line of the follower so phase holds; the saved cue is unchanged. Follower pause, panic, linked transport, mode/master/metadata/load changes cancel pending cues. Master EOF also cancels waiting cues. There is no JS musical clock.

## Real-time key lock

`pitch.rs` runs **signalsmith-stretch =0.1.3 (MIT)** inside the callback for A and B. This reverses ADR-014 because the measurements allow it: `process`, `seek`, `reset` and the transpose setters allocate nothing after creation, confirmed for C++ on macOS with the system allocator's logging hook. A deck uses it only with key lock and a tempo at least 0.05 % from the original, or with a transposition; otherwise it plays PCM directly, and moving between the two crossfades at the same position. Samples never use it.

- **No added delay:** the processor needs about 85 ms of audio ahead of its output. PCM is in memory, so a voice reads that far ahead of the deck's position. Position stays the engine's, and attacks stay within 1 ms of it at −6 %, +6 % and +20 % by median onset in the 48 kHz kick test.
- **Exact key lock:** the file is resampled to the output rate before processing, so a file at another sample rate needs no transposition, which is the less exact operation. Key lock alone measured under 0.01 cent of error on six test tones from 55 Hz to 3.5 kHz at ±6 %.
- **Transposition.** The 4,096-frame window at 48 kHz scales with the sample rate. A 19 ms hop produces three spectral updates through the first 256 output frames at 48 kHz. The previous hop needed five. In the synthetic sweep at 1.06×, maximum absolute error across −12, +3 and +12 semitones measured 60.53 cents at 55 Hz, 21.16 at 110 Hz, 15.95 at 220 Hz and under 5 cents from 440 Hz. This is a separate operation from keeping pitch constant during a tempo change.
- **Jumps:** each deck has two voices, so a cue or loop fades between old and new while both stay pitched. Starting a voice resets it, seeks and renders half a window silently, because overlap needs that long to be complete; the first 10 ms of test tones then measured within 0.1 dB of the dry signal. Loops use the same mechanism as direct playback, and several jumps in one block cost one start.
- **Handoff from 1×.** For settled direct playback at the original speed, with no bend or transposition, a key-lock rate command advances transport immediately. If the extra displacement stays within 1 ms, the outgoing voice holds full gain for 128 output frames (2.667 ms at 48 kHz) before the normal 3 ms fade. During that hold the incoming voice seeks and renders whole 64-frame chunks up to the first hop (896 frames at 48 kHz). When the hold ends, it completes the same half-window and discards 128 frames using the saved step and stem levels. This preserves the original pitch while the two read heads briefly diverge. The split follows sample count at every buffer size. A new release resets both fade counters and can keep the audible dry voice. A new start replaces any unfinished work. Jumps, transposition, larger displacements and changes during a fade take the immediate path.
- **Start cost.** The device worker primes each voice with a silent FFT. Apple Silicon builds use Accelerate. Pitch input uses spans of 128 stereo frames. A settled subset of stems can be summed in source space with guard samples before applying one linear sinc filter. The fixed 280-frame scratch array uses 2,240 bytes of stack. Equal rates can share a kernel or copy integer frames. At a shared source rate the sum may include the dry track during a stem fade. File edges, mixed-rate dry blends and downsampling above 2× retain the scalar reader. The engine processes both commands in the same callback. See [timing limits](AUDIO-TIMING.md#key-lock-at-128-frames).

The stereo echo delay preallocates 8 s on each music deck (~5.86 MiB across A and B at 48 kHz), covering up to two beats across the tempo range. HP/LP, wet and delay time are smoothed; changing echo time may sweep pitch. HP adds no buffering. Transient/spectral quality and the loop and limiter fades need real listening/corpus validation.

## Memory and real time

- Tracks stay fully in RAM by design: nothing in the callback depends on a disk or USB stick, so a slow or unplugged drive cannot cause a dropout, and a seek is always instant. An hour-long MP3 took 5.1 s to decode and analyze on this Mac.
- `memory.rs` limits decoded PCM to **3 GiB** across all live clips, including queue prefetch and clips awaiting reclamation, and to 2 GiB per track, about 90 minutes at 48 kHz. Each minute takes about 21 MiB. Decoding stops with an explanation when a track would not fit, and allocation failures are errors rather than aborts. Analysis adds about 215 MiB temporarily on an hour-long track. UI and WebKit memory are separate.
- At most two pending loads. Decoding serializes, but imports release the gate per file, so a load waits for one track at most. A newer load for a slot cancels the older one at its next packet, and `load_track` reports that it was replaced.
- Loads create PCM outside callback. Replacement moves the old reference into `retired` (capacity 256), after its fade if it was still audible; a worker reclaims every 50 ms.
- A full reclamation queue pauses command consumption until space returns; queues do not grow.
- No DB, filesystem, locks, logging, Tauri events or buffer allocation in callback. DSP, delay and pitch buffers are prepared at engine creation.
- Atomic snapshots are best effort; 20 Hz telemetry is not a musical sync clock.

## Queue and modes

“Escuchar selección” sends filtered IDs in playlist/library order. Within 15 seconds of the end the worker can prefetch the next track. After observing playback and EOF, it loads and plays the prefetched clip or decodes on demand. The transition can still leave a gap. An accepted manual A load, panic or mode change cancels the queue. Normal pause preserves it. Repeat modes: off/one/all.

Player uses A with crossfader left and pauses B/samples on entry. Mix centers the crossfader. Rust owns and persists mode, filtering UI/keyboard/MIDI identically. One audio command applies crossfader/pauses together. Mode changes must not recreate the device.

The Player and mini transport step through the active order. Manual steps preserve the play or pause state at the point the renderer applies the load. Only repeat-all wraps at either end. Automatic repeat-one still triggers the same track. With no active queue the controls use the library. The compact status includes a revision and a busy flag. [QueueEditor](../src/components/QueueEditor.tsx) requests IDs on demand with `queue_entries` and sends `edit_queue` with the observed revision. The native queue rejects stale edits and edits during a transition. Move, remove and shuffle affect only the unplayed suffix. Every reorder or repeat change invalidates prefetched PCM, the failure marker and late results. Cancelling or clearing leaves the current track loaded.

## Paused restart

[Session storage](../src-tauri/src/resume.rs) uses one versioned SQLite setting, `playback-session-v1`. Every two seconds and before normal exit, a worker looks for a complete engine block after submitted commands have settled. A failed output can supply its last complete block. A pending queue transition must match both the ticket and the ID, including for duplicate tracks. On exit the worker retries a busy snapshot for up to about 100 ms. The write runs after releasing mode, queue and output. Unchanged sessions skip the write. A failed write raises a notice and is retried. A crash or interrupted restore can leave the previous checkpoint.

On startup the playback worker waits for a usable output. It decodes registered IDs through the existing memory gate. A newer manual load supersedes restoration of its slot. Each deck load carries its source position and ordinary loop in one paused command. The worker bounds the values to the new clip before enqueue. Rolls and slip use the underlying playhead. Preview, samples, play intent, mixer state, rate, effects and sync are excluded. Player mode can reattach the order, current occurrence and repeat policy. The queue waits for playback before advancing.

The reader caps the setting at 64 KiB and the queue at 2,000 IDs. It discards invalid records and prunes deleted registrations, adjusting the current occurrence. An unavailable file raises a notice and leaves the other deck independent. An offline registration retains its bookmark for a later launch. A missing current track cannot start its successor. Device replacement inside a running process retains more state as described below.

## Output recovery

With no engine at launch, curado retries the default device. On Mac the [output worker](../crates/audio-engine/src/output.rs) resolves that default once and opens an enumerated device with CPAL disconnect reporting. Duplicate names are refused. Reapply the default to follow a new route. A stream error, a callback gap of at least two seconds or a stalled callback counter latches a failure. The Mac gap clock includes sleep. Further blocks return format-correct silence before consuming commands. A failed engine remains available for manual recovery and the startup watcher leaves it alone.

[OutputSwitch](../src-tauri/src/lib.rs) serializes replacement with decoding. The current stream continues during preparation. The candidate must open within five seconds and deliver a block within two more seconds. Commit checks the active command revision, the candidate and the shutdown flag under mode → queue → output. A rejected candidate leaves the old stream and queue untouched. Success changes generation once, disarms the old engine and invalidates stale EOF and prefetch work. Outside those three locks, replacement and exit wait up to 500 ms for the old device thread to release its stream. A stuck driver can outlive that wait. At most two device owners may coexist.

[Recovery](../crates/audio-engine/src/recovery.rs) reads a complete block before starting the candidate. A publication counter brackets the atomic meters. Only the reader retries. Control workers hold references to acknowledged PCM and pending loads in the existing memory budget. A slot needs a matching ticket and track ID. A and B and sample slots 2–9 return paused with source time, regular loops, shared cues, tuning, mixer levels and cue routing. Preview, rolls, sync, transient gestures and effect tails reset. During a live switch the old stream can advance beyond the captured position while the new driver starts. Recovery is in memory for this process.

The [queue](../src-tauri/src/playback.rs) commits its next index and retires the prefetched successor only when a complete block reports the submitted load ticket and ID. A lost stream cannot count as EOF. After handoff, the queue must observe playback again before advancing. If the first track of a new queue never reached the engine and the restored track differs, the queue stops with a visible error.

## Library and security

Native file/folder pickers. Recursive import does not follow symlinks, caps batches at 2000 files, validates by decoding and returns at most 30 individual error messages. Paths are canonicalized/deduplicated. Originals never move or get deleted. Loads take registered library IDs, not JS paths. No video tags or native remote streaming.

SQLite schema v4 includes `tracks`, `playlists`, `playlist_tracks`, `settings`, `tags` and `collections`. Foreign keys and cascades remove relationships only. The v1→v2 migration preserves IDs, playlists and favorites, checks relationships and adds AUTOINCREMENT to prevent ID reuse. The v2→v3 migration adds `tracks.waveform BLOB`. The v3→v4 migration rebuilds tracks for [pieces and file identity](#pieces-and-files) and checks foreign keys. [Database::open](../src-tauri/src/library.rs) rejects newer schema versions before writing. Future migrations must preserve references and test rollback and backup.

[store.rs](../src-tauri/src/store.rs) owns the file around it: the damage check at launch, the daily copies in `backups/` and the copy before a migration (ADR-078). To restore one by hand, quit curado, move `curado.sqlite`, `curado.sqlite-wal` and `curado.sqlite-shm` out of the data folder, and copy `backups/curado-<day>.sqlite` there as `curado.sqlite`.

Trusted frontend has local CSP, no remote scripts or generic shell/file API. Fonts are bundled; client-generated dither `data:` PNGs are allowed by `img-src`. Window permissions cover drag/theme/background and mini `set-size`, `set-min-size`, `set-always-on-top`; no generic window/WebView creation permission. Rust validates app commands. Decode checks cancellation and a 180 s deadline between packets and allows up to 500 consecutive decode errors. A blocked read can still delay cancellation. Expand the [existing mutation tests](../crates/audio-engine/src/decode.rs) and audit dependencies.

## MIDI and visuals

midir uses CoreMIDI/WinMM/ALSA. The input callback copies three bytes of notes, CCs and pitch bend into a queue of 256. A worker handles at most 64 messages every 2 ms and sends the same engine actions as keyboard and screen; the library list's `listMove`/`listLoad` go to the interface as a `midi:local` event. The pinned `nu9ve-midi` crate owns message parsing, 14-bit pairs, relative encodings, the noise gate, gesture detection and physical profiles. `crates/midi` (`curado-midi`, no Tauri) maps stable hardware IDs to app actions and runs the terminal probe. `src-tauri/src/midi.rs` owns ports, bindings and dispatch. Learning binds a whole gesture, so a control is stored with its detected kind and LSB. A remembered port reconnects within 2 s of appearing. Bindings and explored controls are read on request, not in the 20 Hz snapshot. No MIDI Clock or SysEx. The Launchpad grid has LED feedback. DDJ-SB LEDs remain open. Method, rules and preset format: [MIDI](MIDI.md).

The MIDI worker keeps release targets for held controls. A direct queue overflow discards stale messages. Port loss or a grid page change ends active gestures even if Note Off never arrives. A full engine queue defers the end by target and engine generation. The worker retries it before the next batch and a new press on that voice supersedes it. The renderer also clears Build Up and Ducking when leaving Mix.

The telemetry worker drains up to eight recent submissions every third tick and sends `input:action` only to `main`. Continuous controls replace earlier values for the same target. A busy feedback buffer drops visual work. No feedback event returns to the action dispatcher. Direct list navigation stays on `midi:local`.

The MIDI probe records milliseconds from connection, so replay measures its idle
baseline from zero even when the first message follows several seconds of silence.
The DDJ-SB tests use the CoreMIDI regression fixture from the pin.
The MIDI worker applies preset initialization once per audio engine generation.
Actions that need Mix mode wait until it is active.

Absolute tempo controls use pickup on the MIDI worker (`Pickups` from
`nu9ve-midi`, ADR-047). The engine publishes
a lightweight rate and revision. Loading, tempo and sync commands advance
the revision, and a queued MIDI fader action applies only against the
revision it captured. Output or range changes invalidate the worker's
pickup state.

### Integrated viewer

The same React surface stays mounted in the main shell when changing Player, Mini and Mix. A placeholder defines the drawable rectangle. Expansion covers the content sheet and leaves the underlying workspace mounted and inert. The player docks in the header when scrolled out of sight. The four anchors are Player, Mini, expanded and the header. During a native Mini resize, React holds the previous placement until the new tree commits. A 320 ms smoothstep moves from the last drawn rectangle and clipping insets to the latest destination. Interruptions rebase that rectangle to fit the new viewport. Reduced motion selects immediate placement and disables time drift. Camera drags update a ref without refreshing the library. Scene controls persist in `curado.visual.v1`. Only transport buttons send engine actions.

On macOS, `set_visual_view` accepts bounded geometry and settings from `main` alone. Geometry is relative to the webview, with vertical clipping kept separate from drawable size. Once Metal is ready, the UI sends destinations and settings. MTKView computes intermediate positions on its display clock. One in-flight command and the latest pending placement bound traffic. Canvas interpolates locally, using fixed backing dimensions during movement and limiting scene redraws to about 30 Hz. AppKit attaches a click-through clipping view with a single MTKView to WKWebView on its main thread. A background task creates four pipelines from embedded Metal source. Status 0 means preparing, 1 ready and −1 unavailable. A simplified Canvas renderer uses the existing snapshot during preparation, on failure and on other platforms. There is no audio path in the browser.

Metal requests 60 FPS while moving, with a fixed 896×560 drawable or 640×400 in conservation mode. The projection uses the visible panel's full aspect ratio before clipping. Live resizes settle for 100 ms before choosing final texture dimensions. At rest the targets are about 1.5 million pixels and 60 FPS, or 640,000 and 30 FPS in conservation mode. Thumbnails request 24 FPS. The renderer limits outstanding GPU submissions to two, skipping new work when both slots are busy. Active pitch processing on either deck, a captured block period up to 256/48,000 s, a draw interval over 60 ms or submission pressure favors the lower budget for two seconds. These are workload hints. Display cadence and actual device deadlines need separate measurements.

Turning the viewer off, a hidden document, modal, missing slot or web service view suspends rendering. Occlusion or detaching the view stops renewal of a 350 ms capture request. The worker polls at 50 ms intervals, cancels the pending capture once and leaves output and theme locks alone while inactive. Clip the bottom for overlapping feedback. Restore the same scene and camera when visible again.

The visual worker requests one preallocated 2,048-sample mono master capture at a time. The callback writes the mono samples directly to the pending atomic buffer as it mixes each block. A release operation publishes the completed request. An acquire read precedes consumption. Request IDs reject cancelled captures. There is no final 2,048-sample copy. A compact meter read avoids allocating a transport snapshot. The worker owns its analyzer and caches the Hann window. The same analyzer runs in the [headless probe](AUDIO-TIMING.md#viewer-under-load). The worker computes a Hann-windowed FFT, smooths 24 logarithmic 40 Hz–16 kHz display bins and tracks positive spectral changes weighted toward bass with a moving threshold and a four-tick refractory period. The resulting pulse drives deformation and motion independently of transport and beatgrid detection. The worker copies RMS, peak, pulse, theme RGB and style, 64 scope values the bins and the conservation flag to a single 96-float mailbox at up to 20 Hz. Only the worker and renderer share the mailbox lock. The renderer decays stale telemetry after 350 ms. Resolution is 23.4 Hz at 48 kHz. Low bins can overlap, slow capture can miss transients and mono summation can cancel anti-phase stereo.

Terrain and City use depth-tested geometry. Anemone and Trefoil render lit parametric meshes over a procedural background. Orbit, Tunnel, Ribbons, Gateway, Scope and Aurora run as screen shaders. Palette changes derive from the saved accent and style. [Controls](CONTROLS.md#integrated-viewer) and [quality checks](QUALITY.md) cover the remaining platform work.

The [Komplete probe](QUALITY.md#physical-komplete-periods) is a separate test executable. It sends native-layout meter packets over a local pipe from its control thread to the offscreen shader harness. The installed viewer continues to use its in-process mailbox. Fixed tests open a named CPAL output, reject unexpected callback lengths and report host timestamp gaps separately from render timing.

## Camera tracking

`native/CuradoTracker.swift` is a separate process: AVFoundation at 640×480, Vision at most 15 times a second, and JSON lines on its output. `tracking.rs` supervises it and passes checked frames as `tracking:frame`. `lib/tracking.ts` steadies them into points for the XY surfaces, which use the same moves as a finger. It never touches the audio path.

Mode `all` runs both Vision requests on each frame. `Follower` adds `z`, relative to where a pinch began. `faceUnit` in `lib/xy.ts` decides where a face plays from what the hands are doing, and all of this goes through the same moves and release as a finger.

## Keyboard and pointer together

`lib/commands.ts` is the catalog of commands (`nu9ve-commands/1`, ADR-045): one stable id per action kind, with the deck, sample or beat FX unit as an argument, and `toCommand`/`toAction` to go between a command and the action the app sends. The rows live in `crates/midi/commands.json`, which the Rust preset reader shares; `mappingAction` reads a controller mapping (ADR-046), and `bindingCommand`/`bindingAction` convert a stored MIDI binding, the twins of `binding_command`/`binding_action` in `preset.rs` (ADR-055).

`keyIsForTheMix` in `lib/keyboard.ts` decides who owns a key: fields keep all of them, a control reached with Tab keeps Space, Enter and arrows, and focus left by a click claims nothing. `:focus-visible` cannot decide this, since browsers turn it on at the first key pressed, so `reachedWithTab` tracks it: Tab sets it, a pointer press clears it. Controls check the same thing in their own key handlers. `App` counts pointers down, so `matchKey` can ignore a modifier that means nothing during a drag, and blurs whatever held focus when something else is pressed.

## Pad modes of its own

`lib/pad-keys.ts` registers the visible panel for each deck while mounted. Only factory cue positions in Mix follow it. Each momentary key owns a release until keyup, blur, panel change or handler teardown. The modifier at release cannot change the original action. Pointer releases match the pointer that began the gesture. The screen and keyboard share pad values, sample intent and Trigger FX voices. See [the key map](CONTROLS.md#default-keyboard).

`setLoopCue` and a `SetCue` during a loop store a position and an end through `CueState::set_loop`, with atomics like other cues, and persist as before. `lib/trigger-fx.ts` plays a Trigger FX on the channel's touch unit (`fxTouch`, `fxTouchDepth`, `fxTouchEnd` with the kind + 1), so it borrows nothing and gives nothing back (ADR-052); several pads may be held at once, each on its own touch voice. While the grid's Click is held, the RX3 pads show Trigger FX and go back to the chosen mode on release. The last view and list (a device's too) are kept in `localStorage` (`curado.view.v1`, `lib/workspace.ts`); a device view waits for that device to appear and gives up if the person moves first. Anything lasting while held listens for the release on the window.

## Mixer keys

`lib/mixer-keys.ts` lists the targets and turns an arrow into an action from the current snapshot, with nothing kept in the interface but the aim, cleared when Option is released. These go straight to `audio_action`, since `resolveAction` would flip a switch they already set.

## Pieces and files

Schema v4 keeps tracks, loops and stems in `tracks`, with `kind`, `parent`, `clip_start`/`clip_end` and identity columns. Partial unique indexes say what each kind may not repeat. `tags` and `collections` are tables; banks are a setting. `identity.rs` computes size, fingerprint and drive; `relink.rs` reports health, heals and searches outside the database lock, and a background thread fingerprints what has none, 25 ms apart.

`stems.rs` writes the source through curado's own decode to `<store>/.job-<id>/`, runs the pinned `nu9ve-stems-worker-v1` script through `nu9ve-stems` (ADR-049) into `<job>/stems`, and on success moves FLACs to `<store>/<fingerprint>/<model>/` beside a `manifest.json`, then commits in one transaction. On macOS and Linux the worker runs under `nu9ve-jobs` in its own process group, whose watchdog (curado's executable with `--curado-job-watchdog`) ends the group if curado goes away; cancel is SIGTERM to the group, then SIGKILL. On Windows curado runs it itself with `--parent`, and it leaves when curado's process ends. At launch `tidy` removes job folders and adopts stems whose manifest the database does not know. A single stem or loop still loads as any track.

`action.rs` keeps the `nu9ve-action/1` records of long actions in memory, with the rules of the pinned `nu9ve-progress` (ADR-044): the frontend names each one with a `progress_id`, the command that launches it writes through a `Meter`, and `action_progress` reads it. One heartbeat thread refreshes running records every 4 s; a finished record stays 10 minutes. On the frontend `lib/action.ts` validates records and computes what the view shows, and `lib/action-runs.ts` polls every 750 ms while a run is on screen. `lib/action-system.ts` mirrors the runs on the Dock or taskbar and asks for attention once when one ends unseen. The stems worker sends Demucs' `tqdm` fraction in its `separating` events (ADR-039).

`notify.rs` turns an ended record into a system notification when the main window is not in front (ADR-043, `nu9ve-notifications-v1`). `Actions::on_closed` only hands the record to the notifier's thread, which applies Settings → Avisos, queues a bounded `Plan` (30 an hour, 12 h expiry, up to six attempts, one identifier per action so a retry replaces) and gives it to the platform adapter under a 15 s deadline. The queue, the plan and the macOS adapter (`UNUserNotificationCenter`, only inside an `.app`) are the pinned `nu9ve-notify` (ADR-048); curado keeps its catalog, settings, words and identifier rule. A click comes back as `notification:open` with the progress id validated by `notify::activation` and `lib/notifications.ts` opens that action. Other systems get the `Unavailable` adapter.

## Track order

`lib/sorting.ts` orders any list from the shared `sort` in the workspace, without touching what it was given. A rendered list publishes its ids in `listOrder`, so the arrows and the selector walk exactly what is on screen. With no list on screen, `browseBy` works out what it would show, without a search.

Local playlists page through 500 rows at a time. [PlaylistOrder](../src/components/PlaylistOrder.tsx) moves the selected row or saves an explicit column sort across all matches. [The projection](../src/lib/playlist.ts) puts those IDs back in the slots occupied by matching rows. Hidden tracks keep their positions. The existing `edit_library` bridge accepts `reorderPlaylist` with the playlist ID, expected sequence and proposed sequence. SQLite checks the old order and exact membership in one transaction before writing contiguous positions. A one-step undo uses the same checks. The suite page reads the same saved order. Queue revisions and prefetched audio are independent.

## Mac media transport

[The macOS adapter](../src-tauri/native/CuradoMedia.m) links into the signed player. It owns the media command targets and Now Playing dictionary on the main queue. Command blocks submit a session token and scalar arguments through a bounded channel. They acknowledge admission, with no wait for decoding. The [native worker](../src-tauri/src/media.rs) rechecks mode, output generation, deck A ticket, ID and queue revision before applying transport actions. Navigation uses a separate worker with one operation at a time. Busy or stale inputs may be dropped. Queued steps share `edit_queue`. Otherwise the worker follows local title order, excludes device-only references and rechecks the target after decoding.

A paused restore cannot claim the system session. On playback the worker reads title and artist by registered ID. Duration, rate, position and queue boundaries come from acknowledged engine state. The worker checks for changes about every 100 ms. It publishes on a new target, play or pause, rate change or position discontinuity. macOS extrapolates elapsed time between updates. Continuous gestures coalesce over 250 ms. Mix, unavailable audio, a muted panic and exit clear the session. No audio callback changes, global key hooks or new WebView permissions.

## Covers and haptics

`track_cover(id)` and `device_cover(device, track)` return raw image bytes from a worker, empty without one: the picture named in `export.pdb`, kept as `artwork:<id>` for library ids, then the file's embedded one through `decode::read_cover`. `lib/covers.ts` loads them as they come into view, two at a time, and caches shrunken JPEG data URLs, which fit the CSP. `haptic(pattern)` reaches `NSHapticFeedbackManager` on the main thread and does nothing off macOS. `lib/haptics.ts` holds what each passage feels like and the factor from pressure, for `Knob`, `Slider` and the console's own inputs.

## Prepared live stems

In Mix an optional `stemModel` on `load_track` requests a four-part set for a registered source. The worker holds the decode gate and verifies ownership, parent fingerprint, model, paths, manifest, hashes, rates, equal lengths and agreement with the source to within two stem frames. It decodes each part against the remaining PCM budget. A failure leaves the previous deck in place. The immutable bank travels with the clip through output recovery, outgoing fades and retirement. The 3 GiB budget counts capacities of all five buffers.

`set_stem_mask` takes the deck, acknowledged load ticket and optional part index. The renderer resolves toggles in order and rejects stale tickets. Bits 0–3 are drums, bass, other and vocals. A null snapshot mask means ordinary playback, 15 reads the original, and zero advances silently before effects. All parts read the same source position scaled by their rate ratio. Changes ramp to an exact endpoint over 10 ms. When pitch processing is active, the existing second voice starts the new sum at the same position and the first fades out. A load or a return to Player resets the selection. See ADR-071 and [timings](AUDIO-TIMING.md#session-7-prepared-stems).

## Connected devices and rekordbox

`devices.rs` lists mounted drives every 2 s on its own worker, without holding locks while it asks, because a dead network drive can take long to answer. `rekordbox.rs` reads `PIONEER/rekordbox/export.pdb` and `ANLZ` files with no new dependency, based on the formats documented by Deep Symmetry's Crate Digger. `exportLibrary.db` (OneLibrary) is ignored: it is encrypted, and the unencrypted export has the same library.

- **Read only:** nothing opens a device file for writing, and a contract test enforces it. Edits stay in curado's database. Writing to a USB does not exist; `rekordbox_xml.rs` writes a `rekordbox.xml` only to the file chosen in a native dialog.
- **XML import (ADR-072).** `import_rekordbox_xml` accepts no path. A native picker selects up to 32 MiB of UTF-8 XML. Parsing limits depth to 32, elements to 500,000, collection tracks to 100,000 and marks to 256 per track. DTDs and external references are unsupported. The importer never opens a URL in the XML. After confirmation, match local file URLs against registered non-device tracks and check known sizes. Under the decode gate, flush pending cues and use one SQLite transaction. Skip live metadata and existing cue sets. Only replace automatic grids when one valid 4/4 section is present and no tempo map exists. Store XML cue positions separately from USB provenance. Refresh cached cues only after commit. New playlists use TrackID order, drop repeated IDs and skip name conflicts.
- **Export:** `plan` reads the library under its lock and decides what goes in; `export` then searches for originals of edited USB tracks, renders and replaces the file atomically, outside any lock. No XML dependency: the writer escapes attributes and tests check its text, and `real_xml` writes a file from a real USB for external validators. Rules and reasons in ADR-021.
- **Untrusted input:** every read is bounds-checked, page chains are bounded, files are size-limited and tests feed truncated and corrupted data. A malformed file gives an error or less data, never a panic.
- **No paths through IPC:** the interface sends a device name, a rekordbox track id or an opaque folder entry. Native code resolves them and rejects anything outside the drive after following links, or that is not supported audio. Browsing shows only audio files and folders with audio inside, never follows links, and skips hidden and system folders.
- **Registration:** loading a device track registers it by path in `tracks` with no schema change, plus `settings["device-only:<id>"]`, which keeps it out of the library's lists. A track already in the library stays there, and importing a file on purpose clears the mark. `device-track:<id>` records what the last import brought.
- **What is imported, once per analysis file version:** BPM, grid start, first bar, key, eight hot cues with loop ends, colors and comments, and memory cues. Positions need no conversion because curado's timeline matches rekordbox's. A variable grid keeps its median tempo, since curado has one grid per track. A new export updates a track unless it was edited here: `manual` protects its grid, and cues differing from the last import are kept.
- **Pulled drives:** PCM is in RAM, so a loaded track keeps playing. Its view closes, and loading it again gives an ordinary error.

Hot cue positions and ends live in `cues:<id>` and `cue-ends:<id>`. Older three-position arrays still read. `cue-info:<id>` holds colors, comments and memory cues for the interface only, so it never reaches the callback. Keyboard defaults still cover cues 1–3; pads and MIDI Learn reach all eight.

## Audio from nüün

The main WebView can list projects, list sources for one project and request an addition by project, asset ID and revision (ADR-069). Each command runs on a worker. The Rust client tries the suite's compatible local engine and installed fallback on demand, checks `nu9ve-engine/1`, `nuun-media/1` and the advertised methods, and caps each reply at 16 MiB with a 15 s timeout. The WebView cannot supply a path, RPC method or program.

`nuun.rs` reads `sources` for editing, including disabled offline and removed entries. Adding reads the list again, checks `resolve` and `volumes`, prefers a unique online work copy over archive, and verifies one regular file under the canonical volume root. Size, SHA-256 and modification checks guard registration. The existing decoder and memory limits apply. The real-time callback and transport are unchanged.

A quick fingerprint narrows candidates. A second live path requires a full hash match. Recovery of a missing reference requires the previously saved `nuun-sha256:<id>`. The existing relink transaction updates the source and its loops together. Successful additions only reference the original file. There is no background scan, catalog write or claim on the source.

## The suite's agent

`agent.rs` owns the first-use offer of the `nu9ve` agent (nu9ve-agent-v1 §3.2, ADR-057). It finds the binary in the running bundle, runs its orders on threads away from audio and startup, and keeps one `View` that it emits as `agent:offer`. The interface has a single command, `agent_offer(step)`, with a closed list of steps; it cannot pass a path or arguments. The answer is the `agent-offer` setting. A build without the binary answers every step with an empty view.

On Windows the installed MSIX supplies `nu9ve.exe` and the publisher used in `installed/curado.json` (ADR-070). `--background` suppresses foreground activation for a suite start. The pinned surface client chooses the platform transport. Both platforms retry failed automatic checks with delays of 10, 60 and 300 seconds, recording UTC and a reason in `agent-auto.log` in the app data folder. The next write truncates logs larger than 64 KiB. The agent decides eligibility and first installation requires explicit activation.

## Newer versions

[updates.rs](../src-tauri/src/updates.rs) holds the `Checker` and `GitHubFeed` of `nu9ve-updates` (ADR-079). Launch and the window's focus call `look`, which starts `curado-updates` at most once a day. The menu and Settings call `check`, which always ends in words. The thread holds no lock while it waits for the network, one request serves everyone who asks meanwhile, and the interface is told through `app:updates` only when something it shows changed. `app_updates` carries the buttons; it takes no address, and the page it opens is a constant.

## Isolated web services

`web.rs` creates a child WebView in main via Tauri's unstable `Window::add_child`, using fixed fractos/SoundCloud URLs. React reserves its area and syncs logical bounds through ResizeObserver/resize/scroll; Rust rejects negative/nonfinite/empty/oversized rectangles. Serialized React operations and an independent native gate do not touch audio. Switching service or unmounting (library/mini) closes it. Settings/playlist dialogs only hide it temporarily while playback continues. Web audio bypasses engine/panic.

HTTPS exact-host policy includes widgets; incognito, popups/downloads denied. No script injection or PCM bridge. `app_commands.rs` registers every app command in AppManifest to generate permissions. Capability selects only **webview main**, omitting `windows` (which would grant its children permissions too). Handler additionally rejects other labels. Local CSP/core permissions unchanged, no remote grants or generic JS creation. Tray/single-instance use Window, since WebviewWindow no longer represents main while children exist. Tests cover permission selection/wiring/URLs/bounds, not real layout/focus/player compatibility. See ADR-012.

## Persistent cues, modes and themes

Clips share track `CueState`: eight positions and loop ends plus atomic revision. Saving a cue allocates nothing and performs no IO; callback updates seconds. Both decks share cues for the same track. Independent `curado-autosave` worker (50 ms) saves changed `settings["cues:<id>"]`, marks saved revision only after success, retries failures and publishes `persistenceError`. Normal shutdown flushes. Deck positions and ordinary loops use the separate [restart checkpoint](#paused-restart).

Within 15 s of EOF, prefetch worker decodes next track under `decode_gate` without holding queue/output, storing `Queue::prefetched`. `advance` uses it if ID matches. Repeat-one seeks to 0. Stopping queue releases the clip on the worker. Gap becomes roughly one tick (≤50 ms) plus callback acknowledgement, still not gapless; at most one extra clip, inside the same limit.

`load_track` waits for callback ticket acknowledgement before reporting ready, with a two-second timeout/recoverable error if output is not processing. Enqueueing PCM alone is not success; demo pads cannot appear ready under backpressure prematurely.

Queue `load_and_play` occupies one entry with one load ticket and applies before the block's first sample. Repeat-one uses one `Trigger`, not separate seek/play. Prefetch jobs carry queue revision plus ID; old successes/errors are discarded even when a new session has identical IDs. Failed prefetch is suppressed for that upcoming ID, with one final attempt on advance; failure then stops queue. Restart resets policy. Manual loads stay paused and retain acknowledgement.

SQLite persists mode. `SetMode` is one renderer command. `session.rs` allows A transport/FX, master/panic/pauses in player, blocking B/sample playback even through MIDI. The first output applies the selected mode. A replacement retains its mixer state, including the current crossfader. Versioned/validated theme preferences do not affect audio; see THEMES.

Service lock order, never callback: decode gate → mode → queue → output when needed together; annotations → DB. Do not hold service locks while emitting events. Snapshot reads each service in a separate statement to drop guards; never acquire mode while holding queue. Decode holds neither mode nor output. Autosave does not share the telemetry thread.
