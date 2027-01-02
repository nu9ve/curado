# Audio and viewer measurements

## Komplete and live meter feed

2027-01-02 · Local [RC3](RELEASE-CANDIDATE.md) engineering tests · [Per-run reports](komplete-2027-01-02.json) · [How to repeat](QUALITY.md#physical-komplete-periods).

The default USB Komplete Audio 6 MK2 ran at 48 kHz with six channels. The release-mode Rust probe rendered six looping synthetic sources, effects, simultaneous rate commands on A and B (1× to 1.06× and 0.94×) and stem mask changes. CoreAudio received zeros throughout. The control thread sent the current spectrum, waveform, pulse and meters to the ten Metal scenes with moving geometry in memory. The loaded cases also ran two independent offline mixes. The installed app stayed closed.

### What the driver delivered

The first attempt changed the buffer in a separate process. That client read 128 while the renderer still got 1,407 callbacks of 512 frames in 15 seconds. The checker rejected the result and verified restoration. All accepted fixed runs explicitly requested the period on the named HAL stream through CPAL, as the player does. Each row uses complete device callbacks without slicing. Automatic runs used the default output. A fixed 128-frame stream ran at roughly 375 callbacks per second with a 2.667 ms budget. A separate observer could still read 512. Delivered frames, counts and timestamp progression are the evidence for the stream period. They cannot measure USB packet sizes or input-to-DAC latency.

### Results

P99 is the range of per-run percentiles. Peak includes the first callback. A gap is a nonincreasing host timestamp or a jump over 1.5 times the previous period. The automatic series overlapped other activity including the candidate build. Do not compare its percentiles directly with those of the named stream to choose a faster buffer.

| Frames | Viewer | Extra mixes | Runs | Confirmed starts | Callbacks | Over budget | Gaps |      P99 ms | Peak ms |
| ------ | ------ | ----------: | ---: | ---------------: | --------: | ----------: | ---: | ----------: | ------: |
| 128    | On     |           2 |    5 |            1,399 |    56,319 |           0 |    0 | 0.706–0.830 |   1.361 |
| 128    | Off    |           2 |    2 |              279 |    11,253 |           0 |    0 | 0.710–0.805 |   1.290 |
| 128    | On     |           0 |    1 |              139 |     5,633 |           0 |    0 |       0.806 |   1.297 |
| 128    | Off    |           0 |    1 |              139 |     5,640 |           0 |    0 |       0.921 |   1.376 |
| 256    | On     |           2 |    2 |              139 |     5,646 |           0 |    0 | 1.370–1.506 |   1.981 |
| 512    | On     |           2 |    4 |              145 |     5,627 |           0 |    0 | 4.043–4.363 |   8.999 |
| 512    | Off    |           2 |    2 |               72 |     2,817 |           0 |    0 | 3.920–4.203 |   7.321 |

The first row includes two short runs per stem rate (48 and 44.1 kHz) and 90 continuous seconds with 44.1 kHz parts. The long run confirmed 840 paired rate states in 33,767 callbacks, with P99 0.757 ms and peak 1.350 ms. All other runs lasted 15 seconds. Both target rates were observed together. The two commands can straddle a callback boundary. No run reported clipped samples. After the series, a separate CoreAudio read confirmed the original 512 frames.

The viewer received 4,749 active meter packets across the series and submitted 10,003 frames. There were 29 late visual iterations including CPU work and completion waits. The load ran offscreen with a synchronous GPU wait. It does not predict display smoothness. The previous [internal comparison](#key-lock-at-128-frames) used slices in longer callbacks, a different scheduling context. Keep automatic buffering as the default until live playback, recovery, routing, end-to-end latency and a two-hour set are verified. The short synthetic runs cannot establish audible continuity.

## Key lock at 128 frames

2027-01-02 · Development after RC2 · Apple Silicon, macOS 26.5, Rust 1.99.1. [Per-run results and executable hashes](key-lock-128-2027-01-02.json) · [Reproduction](QUALITY.md#viewer-load-on-mac) · [Handoff](ARCHITECTURE.md#real-time-key-lock).

### Paired comparison

The reference was the previous development renderer with the integrated viewer. The new build splits pre-roll on eligible tempo changes from 1× and includes the dry signal in the same-rate stem sum. Both run the full 4,096-frame window and 912-frame hop. In the [same workload](#method), the six-channel default output at 48 kHz received silence. Each 512-frame driver callback included four timed 128-frame renders. Each 15-second audio run overlapped 18 seconds of offscreen Metal work, with the shipping analysis reader active. Synthetic sources and parts were at 48 kHz. The listed order includes every initial render.

| Build  | Internal renders | Over 2.667 ms | P99 ms | Max ms | Physical P99 ms |
| ------ | ---------------: | ------------: | -----: | -----: | --------------: |
| Before |            5,628 |           122 |  3.400 |  4.154 |           4.398 |
| Staged |            5,628 |             4 |  1.982 |  3.443 |           4.364 |
| Staged |            5,640 |             2 |  1.970 |  3.786 |           4.330 |
| Before |            5,636 |           117 |  3.242 |  3.941 |           4.295 |

The internal miss rate fell from 239/11,264 (2.12%) to 6/11,268 (0.053%). The two physical P99 ranges overlap. Splitting work changes where the peaks fall within a callback. It still costs a full start plus the outgoing audio during the hold. Compiles and tests overlapped part of the series. Scheduling and exact restart counts varied. These observations do not guarantee a particular speedup.

### Signal checks

Two-tone stereo output at 220 and 330 Hz matched the full immediate processor sample for sample after the 128-frame hold at 44.1, 48 and 96 kHz for ±6% tempo. This comparison uses a fixed source mix and checks the incoming voice. The deck output changes during the handoff. At ±6% the extra dry travel differs from the new clock by 7.68 frames (0.16 ms at 48 kHz). The engine tests also cover uneven block boundaries, interruptions, same-block transport, pitch, hot cues and the allocator audit. Median kick offsets at 0.94×, 1.06× and 1.20× remained −0.736, +0.488 and +0.271 ms. Listen for phasing, transient changes and bass quality on real tracks.

### Extended viewer load

The remaining runs used the staged build. The totals below include the two staged runs above, two 128-frame controls without analysis or Metal, and a repeat during compilation. The original source stayed at 48 kHz. The device remained at 512 frames and met every 10.667 ms deadline across 11,270 callbacks with viewer load and 2,816 controls. The staged peak across those physical callbacks was 5.206 ms. There were no clipped samples.

| Internal frames | Parts    | With viewer, late / total | Control, late / total | With viewer P99 ms | With viewer max ms |
| --------------- | -------- | ------------------------: | --------------------: | -----------------: | -----------------: |
| 128             | 48 kHz   |                8 / 16,912 |             4 / 5,636 |        1.970–2.014 |              3.786 |
| 128             | 44.1 kHz |               11 / 16,900 |             4 / 5,628 |        2.091–2.169 |              3.618 |
| 256             | 48 kHz   |                 0 / 2,814 |                     — |              3.587 |              4.562 |
| 256             | 44.1 kHz |                 0 / 2,820 |                     — |              3.787 |              4.536 |

Across both builds the offscreen probe submitted 6,622 frames with 12 late iterations. The analysis worker and Metal ran independently. This leaves on-screen motion, physical 128/256, listening and long playback open. Some first renders still exceeded 2.667 ms. Keep automatic buffering as the reference.

### Additional concurrent mixes

Run two extra offline renderers alongside each audio and Metal pair. Both use the staged build with `--seconds 300 --frames 128 --stems --stem-rate 44100 --visuals --key-lock --restarts`. They run as fast as possible. Stop them after the 15-second silent device test and verify both were active throughout. The 300 seconds are a simulation limit. No extra output stream is opened.

| Build  | Internal frames | Parts    | Late / total | P99 ms | Max ms |
| ------ | --------------: | -------- | -----------: | -----: | -----: |
| Before |             128 | 48 kHz   |  113 / 5,632 |  3.231 |  4.737 |
| Staged |             128 | 48 kHz   |    0 / 5,632 |  1.989 |  2.488 |
| Staged |             128 | 44.1 kHz |    4 / 5,628 |  2.281 |  2.946 |
| Staged |             256 | 44.1 kHz |    0 / 2,822 |  3.772 |  4.507 |

These four runs add 2,640 offscreen frames with ten late iterations. The 1,408 previous and 4,226 staged 512-frame callbacks all met their deadlines. At 48 kHz the physical P99 increased from 4.530 to 4.704 ms in this single pair while the internal peak decreased. Keep these results separate from the paired series above.

### Offline under compilation load

Each build ran two 24-second simulations per setting in before → staged → staged → before order with six sources, effects, stem and rate changes, and visual capture. The desktop build overlapped the series. Counts include every block. The updated probe counts both halves of a 128-frame start in `startPeaks`, so only compare whole-run statistics across versions.

| Frames | Parts    | Blocks per build | Thread CPU late, before → staged | Elapsed late, before → staged |
| ------ | -------- | ---------------: | -------------------------------: | ----------------------------: |
| 128    | 48 kHz   |           18,000 |                           37 → 1 |                       75 → 18 |
| 128    | 44.1 kHz |           18,000 |                           63 → 0 |                       89 → 64 |
| 256    | 48 kHz   |            9,000 |                            0 → 0 |                       11 → 13 |
| 256    | 44.1 kHz |            9,000 |                            0 → 1 |                         1 → 7 |

After the curado build finished, a second series recorded 117 → 1 CPU misses and 481 → 423 elapsed misses per 36,000 blocks at 128. At 256 it recorded 0 → 2 CPU misses and 190 → 223 elapsed misses per 18,000 blocks. Other system load was uncontrolled. Both series warrant following up the 256-frame result with converted stems. At 256 the second phase still fits within the same render call. The elapsed outliers include descheduling of this offline process.

## Viewer under load

2027-01-01 · Apple Silicon · macOS 26.5 · Rust 1.99.1. [Reproduction steps](QUALITY.md#viewer-load-on-mac) and [per-run results](viewer-probe-2027-01-01.json). The development build after RC2 moves viewer interpolation to Metal, defers texture resizing and spreads visual capture writes across samples.

### Method

Each 15-second run opened the default 48 kHz Float32 output with its automatic 512-frame buffer and six channels. The device received silence. Timers covered rendering into preallocated scratch memory, including the initial silence fill for the enclosing callback. Six synthetic looping sources used filter and echo. Both decks switched key lock rates together and changed stem masks. The source and parts were at 48 kHz.

With the viewer load on, the control thread ran the shipping spectrum, onset and compact meter reader every 50 ms. A parallel 18-second process used the production geometry, texture policy and shaders with synthetic uniforms, targeting the conservation profile. It moved among four anchors every 600 ms and rotated ten scenes. The GPU stage started before the audio probe and remained active until the audio probe exited. The control condition omitted both analysis and concurrent Metal. No curado window or music library was opened.

### Automatic buffer

In the first eight runs, all 5,633 physical callbacks under viewer load and all 5,634 controls met the 10.667 ms deadline. Peak times were 5.199 and 5.766 ms respectively. The table shows the two pairs without internal slicing. The order reverses for the second pair.

| Pair | Viewer | Blocks | Confirmed dual starts | P99 ms | Max ms |
| ---- | ------ | -----: | --------------------: | -----: | -----: |
| 1    | Off    |  1,407 |                    42 |  4.306 |  4.895 |
| 1    | On     |  1,406 |                    42 |  4.221 |  4.797 |
| 2    | On     |  1,407 |                    40 |  4.395 |  5.199 |
| 2    | Off    |  1,410 |                    41 |  4.351 |  5.766 |

The four GPU runs submitted 2,457 frames and changed texture pairs 236 times. Mean GPU command time per run ranged from 0.306 to 0.318 ms, with a 1.723 ms maximum. One iteration exceeded its target interval including CPU submission and waiting. The test waits for completion and sleeps between frames. Its pacing cannot predict on-screen frame rate. Other compilation on this Mac overlapped part of the series, including the last pair. The differences between runs do not establish a causal change in audio timing.

### Small internal renders

Within the same 512-frame driver callbacks, 256-frame slices met their 5.333 ms budget in both initial runs. At 128 frames, 113 of 5,632 controls and 116 of 5,644 viewer slices took longer than 2.667 ms. Short periods remain a risk with simultaneous starts. The physical device never switched to either smaller size.

### Reversed order during compilation

Repeat both slice sizes in the opposite order during local builds and tests. The 128-frame run with analysis and Metal missed 113 of 5,644 slice budgets, compared with 112 of 5,644 without those loads. Neither 256-frame run missed. Every enclosing 512-frame callback stayed under budget.

Across all twelve runs, the combined counts below include two whole-block pairs and two pairs at each slice size. Only the first row represents driver callbacks. The two smaller sizes are sequential parts of the same callbacks and cannot be added to them. No run reported clipped samples.

| Frames       | Deadline ms | Off, misses / blocks | On, misses / blocks | Off max ms | On max ms |
| ------------ | ----------: | -------------------: | ------------------: | ---------: | --------: |
| 512 physical |      10.667 |            0 / 8,453 |           0 / 8,450 |      5.766 |     5.199 |
| 256 internal |       5.333 |            0 / 5,634 |           0 / 5,630 |      4.800 |     4.508 |
| 128 internal |       2.667 |         225 / 11,276 |        229 / 11,288 |      4.713 |     4.334 |

The six GPU runs submitted 3,716 frames, with 354 texture pairs and four late iterations. All were in-memory draws. Retain the automatic buffer as the baseline. Revisit the key-lock start path before using the 128-frame setting for a live set.

### Offline capture comparison

Two 24-second simulations per build and size alternated before → after → after → before, with `--visuals --key-lock --restarts --stems --stem-rate 44100`. Both versions requested captures. This isolates the engine-side change from concurrent Metal. At 128 frames, thread CPU P99 was 1.091–1.094 ms before and 1.101–1.118 ms after. At 256 it was 1.300–1.312 ms before and 1.305–1.307 ms after. Neither build missed a thread CPU deadline across 27,000 blocks per build. Four elapsed misses occurred in one optimized 128-frame run, including a 24.494 ms outlier. The earlier build had none. The change removes a burst of 2,048 stores at publication. These short runs show no consistent CPU speedup.

The [remaining checks](QUALITY.md#manual-local-test-plan) include actual WebKit and AppKit composition, Mini window resizing, display scaling, perceived motion, listening and physical driver periods under sustained load.

## Findings

2027-01-01 · Session 3 · Apple Silicon, release builds with Rust 1.99.1 and `signalsmith-stretch` 0.1.3. The starting point was the working tree with [output recovery](ARCHITECTURE.md#output-recovery) on top of `42eb798`. Both binaries included the same [probe](../crates/audio-engine/examples/render_probe.rs). See [how to repeat the measurements](QUALITY.md#output-recovery).

For the current 19 ms hop and comparisons at 128 and 256 frames see [small-buffer optimization](#small-buffer-optimization). The following baseline covers the earlier FFT change.

The [optimized path](DECISIONS.md#adr-063--reduce-the-cost-of-key-lock-starts--accepted-2027-01-01) reduced the median CPU cost of a block engaging key lock on both decks by 20.4%. In the live callback comparison, P99 improved in all three pairs. The first block and the worst block varied. The earlier deadline misses did not recur in either version during the paired runs. Short silent runs cannot establish a dropout rate, audible quality, physical input latency or long-session stability.

All runs used 48 kHz, six synthetic looping sources with filter and echo, and visual sample requests without a window. A and B switched from 1× to 1.06× and 0.94× with key lock. No samples clipped and no frames were limited. These timings include mixing the other sources. A group of three reports the median of the three run percentiles and the largest individual maximum. Times are milliseconds.

## Repeated starts offline

Stereo, 256 frames, 5.333 ms budget. Each 16-second simulation engaged both decks every 32 blocks and returned to 1× halfway through the cycle. For the staggered control, B changed one callback later and each pair contributed the larger of the two block times. Measurements below use scheduled thread CPU time around the render call. The three builds ran in alternating order.

| Variant                                                | Starts | P50   | P95   | P99   | Worst |
| ------------------------------------------------------ | ------ | ----- | ----- | ----- | ----- |
| Previous engine                                        | 282    | 1.876 | 1.969 | 2.754 | 2.799 |
| Accelerate FFT only                                    | 282    | 1.599 | 1.666 | 2.266 | 3.161 |
| Accelerate, initial FFT on worker and contiguous reads | 282    | 1.493 | 1.589 | 2.158 | 2.269 |
| Previous, staggered                                    | 94     | 1.094 | 1.189 | 1.858 | 1.858 |
| Optimized, staggered                                   | 94     | 0.899 | 1.003 | 1.573 | 1.573 |

No optimized block exceeded the CPU budget. Elapsed time exceeded it twice across 9,000 blocks of the simultaneous-start runs, with a maximum of 25.203 ms. Elapsed time includes descheduling. In separate 60-second simulations with a single initial engagement, elapsed P99 went from 0.954 to 0.789 ms and the maximum from 1.722 to 1.445 ms. Neither run exceeded the budget in 11,250 blocks.

## Silent device comparison

CoreAudio supplied six channels and 512 frames per block on automatic buffer, 10.667 ms budget. The callback filled the device with zeroes and rendered into preallocated scratch space. Each run lasted 15 seconds. Three pairs alternated the previous and optimized engines. Then each engine ran once with deck B changed by the control thread after the first callback.

| Variant                     | Blocks | First | P50   | P95   | P99   | Worst | Over budget |
| --------------------------- | ------ | ----- | ----- | ----- | ----- | ----- | ----------- |
| Previous                    | 4,228  | 4.457 | 2.794 | 3.704 | 4.310 | 5.068 | 0           |
| Optimized                   | 4,224  | 4.829 | 2.746 | 3.612 | 4.072 | 5.662 | 0           |
| Previous, staggered         | 1,409  | 3.291 | 2.751 | 3.712 | 4.319 | 5.003 | 0           |
| Optimized, staggered        | 1,410  | 3.340 | 2.754 | 3.585 | 3.943 | 4.813 | 0           |
| Optimized, repeated changes | 4,224  | 4.384 | 2.398 | 3.472 | 4.742 | 5.770 | 0           |

The last row is a separate series of three runs. The control thread alternated between 1× and both target rates. It observed 41 confirmed pairs per run. These commands can straddle callbacks. A separate engine test checks both commands in the same block at 44.1, 48 and 96 kHz. Peak process RSS was about 149 MiB for these short probes. Keep testing with other devices, rates, small buffers, dense cues and real music.

## Why this was investigated

The initial session 3 measurements below predate the optimization. The hardware and offline runs used different callback sizes.

## Earlier silent CoreAudio timing

[Procedure](QUALITY.md#output-recovery) on the default 48 kHz, six-channel device, 512 frames observed with the automatic buffer. Each 15-second run rendered six synthetic sources with echo, filter and visual sample capture into scratch memory. The device received only silence. The block budget was 10.667 ms. A and B changed speed together on the first measured block where indicated.

| Speeds and pitch                 | P50 ms | P95 ms | P99 ms | P99.9 ms | Worst ms | Worst index | Over budget |
| -------------------------------- | ------ | ------ | ------ | -------- | -------- | ----------- | ----------- |
| 1.06× / 0.94×, key lock          | 2.384  | 3.463  | 3.847  | 4.942    | 14.038   | Unrecorded  | 1 / 1,406   |
| Same, indexed                    | 2.428  | 3.471  | 3.957  | 4.773    | 11.084   | 0           | 1 / 1,405   |
| Both at 1×                       | 2.372  | 3.529  | 3.700  | 3.969    | 3.979    | 731         | 0 / 1,410   |
| 1.06× / 0.94×, varispeed         | 2.421  | 2.884  | 3.266  | 3.837    | 3.981    | 606         | 0 / 1,408   |
| 1.06× / 0.94×, key lock repeated | 2.326  | 3.488  | 3.849  | 4.875    | 8.471    | 0           | 0 / 1,407   |

All five runs reported zero clipped samples and zero limited frames with peak RSS around 148 MiB per process. Both indexed key-lock runs peaked at block zero. One exceeded budget there. These short tests cannot establish audible continuity or DAC latency.

## Earlier offline render timing

[Probe](../crates/audio-engine/examples/render_probe.rs) on Apple Silicon with six synthetic looping sources, echo, filter, visual sample capture and key lock. Stereo 48 kHz, 256 frames, 5.333 ms per block. The thread clock measures scheduled CPU time around the same render call. Elapsed time also includes time off CPU. These runs used a normal offline thread. Compilation was active on this machine during the initial probes. The final pair followed the app build.

| Simulated time         | Clock      | P50 ms | P95 ms | P99 ms | P99.9 ms | Worst ms | Over budget    |
| ---------------------- | ---------- | ------ | ------ | ------ | -------- | -------- | -------------- |
| 120 s                  | Elapsed    | 0.507  | 1.191  | 2.595  | 13.660   | 42.949   | 76 / 22,500    |
| 300 s                  | Elapsed    | 0.572  | 2.148  | 13.997 | 87.214   | 265.810  | 1,262 / 56,250 |
| 120 s under build load | Elapsed    | 0.807  | 8.537  | 29.208 | 63.700   | 240.726  | 1,405 / 22,500 |
| Same run               | Thread CPU | 0.675  | 1.594  | 2.235  | 3.878    | 5.481    | 1 / 22,500     |
| 120 s after build      | Elapsed    | 0.414  | 0.806  | 1.437  | 4.940    | 84.016   | 22 / 22,500    |
| Same run               | Thread CPU | 0.414  | 0.803  | 1.183  | 1.988    | 3.695    | 0 / 22,500     |

All four runs reported zero clipped samples and zero limited frames. Peak RSS was about 134 MiB for the 300-second probe and both paired runs. The elapsed outliers were much larger than the scheduled CPU cost, which itself exceeded budget once. These runs measure neither physical latency nor a two-hour live set.

## Session 5 regression check

2027-01-01 · Same six-source load, Apple Silicon, 48 kHz. Ran `target/release/examples/render_probe --visuals --key-lock --restarts` once with `--seconds 60` and once with `--silent-device` on the default Komplete Audio 6 MK2. Elapsed time per block in milliseconds. No window, physical controller traffic or audible output.

| Path                   | Frames | Blocks | Simultaneous starts |   P99 | Worst | Budget | Over budget |
| ---------------------- | -----: | -----: | ------------------: | ----: | ----: | -----: | ----------: |
| Offline stereo         |    256 | 11,250 |                 352 | 1.429 | 2.158 |  5.333 |           0 |
| CoreAudio six channels |    512 |  1,408 |                  41 | 4.622 | 5.351 | 10.667 |           0 |

Neither run reported clipped samples or limiter activity. This short regression check leaves smaller buffers, sustained load, independent headphone monitoring and physical latency open.

## Session 7 prepared stems

2027-01-01 · Apple Silicon, release build, 48 kHz stereo offline, 256 frames and a 5.333 ms deadline. The [probe](../crates/audio-engine/examples/render_probe.rs) runs two decks and four sample slots with loops and effects. With `--stems` the decks alternate between two three-part sums every 32 blocks. Each row covers three runs of `--seconds 30` for a total of 16,875 blocks. P99 is the median run percentile. Maximum is the worst block across the three runs.

| Options                         | Wall P99 (µs) | Thread CPU P99 (µs) | Wall max (µs) | Over budget |
| ------------------------------- | ------------: | ------------------: | ------------: | ----------: |
| Original playback               |        337.38 |              336.42 |        697.04 |           0 |
| `--stems`                       |        341.67 |              340.79 |        427.29 |           0 |
| `--stems --varispeed`           |        365.04 |              364.46 |       1285.25 |           0 |
| `--stems --key-lock`            |       1948.42 |             1948.62 |       2870.33 |           0 |
| `--stems --key-lock --restarts` |       1766.96 |             1767.17 |       2672.54 |           0 |

No clipped samples in these runs. For the last row the pitch voice alternates between active and bypass. In the earlier implementation, changing the sum only at the input of a running pitch voice left already processed audio audible. Three wall overruns occurred with varispeed (worst 27.806 ms, thread CPU within budget) and one with repeated pitch starts (6.867 ms wall, 6.046 ms CPU). The later runs do not establish that scheduling outliers have disappeared.

**Mute response.** `cargo test --locked -p curado-audio --lib stem_mute_latency_and_transport -- --nocapture` measures frames from command processing through the last output above −80 dBFS on a constant signal. It excludes input dispatch, device buffers and DAC. At 48 kHz direct playback took 556 frames (11.58 ms). At 1.06× with key lock, priming the spare voice and crossfading took 549 frames (11.44 ms), down from 5,966 frames (124.29 ms). These are test-signal results. Effect tails can remain audible.

**Silent device.** `target/release/examples/render_probe --silent-device --stems --key-lock --restarts` kept the default six-channel CoreAudio stream at digital silence and rendered into scratch memory for 15 seconds. At 48 kHz and 512 frames, 1,410 blocks, 42 confirmed paired starts, P99 5.204 ms, max 6.681 ms and zero deadline misses against 10.667 ms. Repeat with smaller hardware buffers and full-length material. Listening and end-to-end latency remain open.

## Candidate review

2027-01-01 · Apple Silicon, macOS 26.5, development tree for 0.3.0-rc.1. Release-mode renderer, six looping synthetic sources, echo and filter, two decks with prepared parts, key lock and visual sample reads. No window. This is the renderer used by the app, exercised through the [probe](../crates/audio-engine/examples/render_probe.rs). The app remained closed.

### Long offline run

`target/release/examples/render_probe --seconds 7200 --visuals --stems --key-lock --restarts` rendered 1,350,000 stereo blocks at 48 kHz and 256 frames in 452.54 seconds. The test overlapped compilation, other checks and packaging. It simulated two hours of **audio time** by looping a short test signal. No samples clipped or frames hit the limiter.

| Clock                | Blocks above 5.333 ms | P50 ms | P95 ms | P99 ms | Max ms | Starts above budget / 42,188 |
| -------------------- | --------------------: | -----: | -----: | -----: | -----: | ---------------------------: |
| Elapsed              |                   720 |  0.219 |  0.628 |  1.860 | 87.960 |                          439 |
| Scheduled thread CPU |                   292 |  0.219 |  0.606 |  1.845 |  8.798 |                          292 |

Every CPU overrun occurred in a block engaging both pitch voices. Elapsed time includes descheduling. The long run completed its JSON report, then macOS denied the timing wrapper's `sysctl kern.clockrate` query in the sandbox. No peak memory measurement is available for that run. The test cannot count audible dropouts or establish stability of a running player.

### Offline buffer comparison

Each [32-second run](QUALITY.md#output-recovery) engaged both decks 188 times, once every 8,192 frames. Switching masks and returning to bypass occurred midway between starts. The first sweep ran in ascending order with the long probe still active during packaging. The repeat ran in descending order after both had finished. Times are milliseconds. A count pair gives elapsed / scheduled CPU overruns.

| Frames | Blocks | Budget | First P99 | First max | First misses | Repeat P99 | Repeat max | Repeat misses |
| -----: | -----: | -----: | --------: | --------: | -----------: | ---------: | ---------: | ------------: |
|    128 | 12,000 |  2.667 |     1.795 |    10.956 |       15 / 6 |      1.552 |      2.531 |         0 / 0 |
|    256 |  6,000 |  5.333 |     2.456 |    93.596 |       13 / 0 |      1.766 |      2.664 |         0 / 0 |
|    512 |  3,000 | 10.667 |     2.781 |     5.192 |        0 / 0 |      2.117 |      3.045 |         0 / 0 |
|   1024 |  1,500 | 21.333 |     4.654 |     9.676 |        0 / 0 |      3.027 |      4.057 |         0 / 0 |

At 128 frames all six CPU misses were starts. In a separate control, delaying the second deck by one block reduced start CPU P99 from 1.976 to 1.264 ms at 128 frames and from 2.594 to 1.860 ms at 256. The player still starts both decks together. Varispeed had zero CPU misses at either size and three elapsed misses at 256 frames. Neither comparison isolates the cause of scheduling outliers.

Prioritize simultaneous starts at 128 and 256 frames under load. Check each supported size on hardware and measure input to DAC before changing transport timing. The [hardware checklist](RELEASE-CANDIDATE.md#hardware-checklist) separates the two-hour set, listening and recovery from these diagnostics.

### Memory and silent hardware

After the long run, a separate `/usr/bin/time -l` invocation with `--frames 256 --seconds 300 --visuals --stems --key-lock --restarts` measured 144,326,656 bytes peak resident memory for the probe, including its timing buffers. The 56,250 blocks took 17.33 s, with P99 1.679 ms and maximum 2.872 ms elapsed. No overruns. This measures one short-loop process. It excludes full-track memory, WebKit, GPU, imports and the installed UI.

Four 15-second `--silent-device --visuals --stems --key-lock --restarts` runs used the default Komplete Audio 6 MK2, six channels at 48 kHz, 512 frames. The first overlapped the long simulation. The other three followed the separate memory test. All 5,630 blocks and 144 confirmed paired starts stayed within 10.667 ms. Per-run P99 ranged from 4.872 to 5.045 ms, with an overall maximum of 6.868 ms. Zero clipped samples or limited frames. Output was digital silence. Smaller physical buffers, listening, cable removal, sleep and a long real-time session remain open.

## Small-buffer optimization

2027-01-01 · macOS 26.5 arm64 · Rust 1.99.1 · [ADR-074](DECISIONS.md#adr-074--reduce-simultaneous-key-lock-work-with-a-19-ms-hop--accepted-2027-01-01). Compare the RC1 engine with the RC2 engine, each built in release mode. Both use Accelerate, the same pinned Signalsmith 0.1.3 and a half-window pre-roll. RC2 changes the analysis hop from 512 to 912 frames at 48 kHz. It also mixes selected parts once before resampling instead of filtering each part separately. Three spectral updates cover a start through the first 256 frames, down from five. Both decks still start together.

### Paired offline measurements under load

Use the [probe commands](QUALITY.md#output-recovery) at 48 kHz stereo output. Each case uses six synthetic looping sources with effects and `--stems --key-lock --restarts --visuals --seconds 32`. Set `--frames`, `--source-rate` and `--stem-rate` from the table. The rate changes are simultaneous, every 8,192 frames. Visual capture reads samples without opening a window.

Run three passes in table order, alternating which version runs first on each row and reversing that order on the next pass. A separate RC1 probe rendered continuously at 256 frames during these pairs. Other work on the machine varied, including compilers, tests and silent device checks. Treat these runs as a stress test. Scheduling and core assignment were uncontrolled.

Each row covers 564 paired starts per version. CPU P50 and P99 below are the medians of the three per-run percentiles for start blocks, in milliseconds. Counts include **all** blocks. CPU time measures work scheduled on the render thread. Elapsed time includes time off CPU. A miss means the measured interval exceeded frames / 48,000. The two counts overlap.

| Frames | Source / parts kHz | Blocks per build | Start CPU P50 RC1 → RC2 | Start CPU P99 RC1 → RC2 | CPU misses RC1 → RC2 | Elapsed misses RC1 → RC2 |
| -----: | -----------------: | ---------------: | ----------------------: | ----------------------: | -------------------: | -----------------------: |
|    128 |            48 / 48 |           36,000 |           2.427 → 1.352 |           5.658 → 3.455 |             236 → 64 |              1,033 → 558 |
|    128 |        44.1 / 44.1 |           36,000 |           2.760 → 1.559 |           6.640 → 3.644 |             370 → 41 |                701 → 197 |
|    256 |            48 / 48 |           18,000 |           2.294 → 1.589 |           3.708 → 3.831 |                8 → 1 |                 57 → 285 |
|    256 |          48 / 44.1 |           18,000 |           3.409 → 1.852 |           7.743 → 4.364 |               85 → 1 |                483 → 142 |

Total CPU misses fell from 699 to 107 in 108,000 blocks per build. All 107 remaining CPU misses occurred on paired starts. Elapsed misses fell from 2,274 to 1,182 overall. The matched 256-frame case had **more** elapsed misses and a higher start CPU P99. Repeat under controlled load before attributing this to scheduling or the new processing path. No samples clipped or hit the limiter.

**Matched 256-frame repeat.** After compilation, repeat the matched case in four alternating pairs without the competing probe. Disk packaging was finishing during the first runs. Of 24,000 blocks per engine, both had zero CPU misses. Elapsed misses fell from 27 to 2. Median start CPU P50 fell from 2.018 to 1.209 ms and P99 from 4.369 to 1.870 ms. The earlier regression remains in the table because this is a different load condition.

Separate RC2 runs with 48 kHz sources and 44.1 kHz parts each simulated five minutes during compilation and tests. At 128 frames, 259 CPU and 820 elapsed misses in 112,500 blocks. At 256, one CPU and 11 elapsed misses in 56,250 blocks. These runs do not replace the two-hour hardware check.

### Silent CoreAudio and shorter renders

The Komplete Audio 6 MK2 remained on the automatic 512-frame buffer, 48 kHz, six channels. Each 15-second run wrote digital silence and rendered into separate preallocated memory. Use `--silent-device --visuals --stems --key-lock --restarts`. Run order was RC1, RC2, RC2 with 128-frame slices, RC2 with 256-frame slices, RC2, RC1.

- Whole blocks, two runs each. RC1 elapsed P99 was 4.958 and 5.163 ms. RC2 measured 3.982 and 4.123 ms. No driver-sized interval exceeded 10.667 ms across 2,819 RC1 and 2,817 RC2 blocks.
- With `--slice-frames 128`, 111 of 5,636 internal renders exceeded 2.667 ms. P99 was 3.221 ms, maximum 3.870 ms. All 1,409 enclosing callbacks stayed within 10.667 ms.
- With `--slice-frames 256`, all 2,812 renders stayed within 5.333 ms. P99 was 3.490 ms, maximum 4.333 ms. All 1,406 enclosing callbacks stayed within 10.667 ms.

Slices run back to back in the driver's time slot. They cannot reproduce driver scheduling at 128 or 256 frames. Check actual device periods, input-to-DAC latency and full-length listening before recommending either size. Start with automatic on this interface.

### Signal checks and tradeoffs

At 48 kHz, six tones from 55 Hz to 3.5 kHz at ±6% had at most 0.004 cents absolute error in the rounded results. Level in the first 10 ms stayed within 0.09 dB. Kick median onsets were −0.736, +0.488 and +0.271 ms at 0.94×, 1.06× and 1.20×. Hot cue energy in the first 5 ms was −0.074 dB relative to dry. A key-locked stem mute still reached −80 dBFS after 549 frames. The callback allocator audit passed.

Explicit transposition has a different accuracy limit. Worst absolute error across −12, +3 and +12 semitones at 1.06× fell from 73.41 to 60.53 cents at 55 Hz. It rose from 20.26 to 21.16 at 110 Hz and from 2.17 to 4.23 across the tones at 440 Hz and above. A 20 ms hop measured 22.06 at 110 Hz. An experimental shorter warm-up weakened some attacks. A separate portable FFT check on this Mac also measured 21.16 at 110 Hz and 60.60 at 55 Hz. Keep bass, attacks, stereo phase and quickly changing rates in the listening plan.
