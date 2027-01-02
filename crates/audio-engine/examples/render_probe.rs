//! Offline by default. Opt in to a short, silent CoreAudio timing run with
//! --silent-device. Neither mode measures physical latency or audible dropouts.
use curado_audio::{decode::Clip, engine, Control};
use std::{sync::Arc, time::Instant};
// Outside render, only in the offline probe. Compare time actually scheduled
// on this thread with elapsed time, which also includes descheduling.
#[cfg(target_os = "macos")]
fn thread_ns() -> u64 {
    unsafe extern "C" {
        fn clock_gettime_nsec_np(clock_id: u32) -> u64;
    }
    const CLOCK_THREAD_CPUTIME_ID: u32 = 16;
    // SAFETY: fixed Darwin clock identifier from _time.h, no pointer arguments.
    unsafe { clock_gettime_nsec_np(CLOCK_THREAD_CPUTIME_ID) }
}

fn summary(times: &mut [f64], budget: f64) -> String {
    let n = times.len();
    let overruns = times.iter().filter(|&&us| us > budget).count();
    let first = times[0];
    let worst = times
        .iter()
        .enumerate()
        .max_by(|(_, x), (_, y)| x.total_cmp(y))
        .unwrap()
        .0;
    times.sort_by(f64::total_cmp);
    format!(
        r#""overBudget":{overruns},"firstUs":{first:.2},"worstBlockIndex":{worst},"p50Us":{:.2},"p95Us":{:.2},"p99Us":{:.2},"p999Us":{:.2},"maxUs":{:.2}"#,
        times[n / 2],
        times[n * 95 / 100],
        times[n * 99 / 100],
        times[n * 999 / 1000],
        times[n - 1]
    )
}
// Keep the rate and mask changes at the same source-frame offsets for every
// buffer size offered in Settings. No device or system preference is changed.
fn offline_schedule(frames: usize) -> (usize, f64) {
    assert!(
        matches!(frames, 128 | 256 | 512 | 1024),
        "expected --frames 128, 256, 512 or 1024"
    );
    (8192 / frames, frames as f64 * 1e6 / 48000.)
}

// Include both halves of the staged start, also for a delayed B in the
// diagnostic. A final partial cycle only contributes the blocks we have.
fn start_peak(chunk: &[f64], frames: usize, stagger: bool) -> f64 {
    let blocks = 1 + usize::from(frames == 128) + usize::from(stagger);
    chunk.iter().take(blocks).copied().fold(0., f64::max)
}

fn main() {
    let device = std::env::args().any(|arg| arg == "--silent-device");
    let option = |name: &str, default: usize| {
        let mut args = std::env::args().skip(1);
        if !args.any(|arg| arg == name) {
            return default;
        }
        assert!(
            !device || matches!(name, "--source-rate" | "--stem-rate"),
            "{name} is offline only"
        );
        args.next()
            .and_then(|s| s.parse().ok())
            .unwrap_or_else(|| panic!("missing or invalid {name}"))
    };
    assert!(
        device
            || !std::env::args()
                .any(|a| matches!(a.as_str(), "--komplete-frames" | "--device-seconds")),
        "hardware options require --silent-device"
    );
    assert!(
        device || !std::env::args().any(|a| a == "--slice-frames"),
        "--slice-frames requires --silent-device"
    );
    let source_rate = option("--source-rate", 48000);
    let stem_rate = option("--stem-rate", source_rate);
    for rate in [source_rate, stem_rate] {
        assert!(
            matches!(rate, 44100 | 48000 | 96000),
            "expected 44100, 48000 or 96000 Hz"
        );
    }
    let signal = |rate: usize| {
        (0..rate)
            .map(|i| {
                let x = (i as f32 * 220. * std::f32::consts::TAU / rate as f32).sin() * 0.15;
                [x, x]
            })
            .collect::<Vec<_>>()
    };
    let (handle, mut renderer) = engine(48000);
    let mut clip = Arc::new(Clip {
        stems: None,
        loudness: None,
        beats: None,
        id: 1,
        sample_rate: source_rate as u32,
        samples: signal(source_rate),
        waveform: vec![],
        title: None,
        artist: None,
        music: Default::default(),
        cues: Arc::new(curado_audio::annotations::CueState::default()),
    });
    let live = std::env::args().any(|arg| arg == "--stems");
    assert!(
        live || !std::env::args().any(|arg| arg == "--stem-rate"),
        "--stem-rate requires --stems"
    );
    if live {
        let clip = Arc::get_mut(&mut clip).unwrap();
        let pcm = signal(stem_rate);
        let parts = std::array::from_fn(|_| pcm.iter().map(|f| f.map(|s| s * 0.25)).collect());
        clip.stems = Some(curado_audio::stems::Bank::new(clip, parts, stem_rate as u32).unwrap());
    }
    let frames = option("--frames", 256);
    let (cycle, budget) = offline_schedule(frames);
    let seconds = option("--seconds", 60);
    assert!((1..=7200).contains(&seconds));
    let mut output = vec![0.0_f32; frames * 2];
    for slot in 0..6 {
        handle.load(slot, clip.clone()).unwrap();
        handle.control(slot, Control::Play).unwrap();
        handle.control(slot, Control::Loop).unwrap();
        handle.control(slot, Control::Echo(0.6)).unwrap();
        handle.control(slot, Control::Filter(0.7)).unwrap();
        renderer.render(&mut output, 2);
    }
    if live {
        for slot in 0..2 {
            handle
                .stem_mask(slot, handle.snapshot().slots[slot].load_ticket, 7)
                .unwrap();
        }
    }
    let analysis = std::env::args().any(|arg| arg == "--visual-analysis");
    assert!(
        !analysis || device,
        "--visual-analysis requires --silent-device"
    );
    assert!(
        analysis || !std::env::args().any(|a| a == "--metal-load"),
        "--metal-load requires --visual-analysis"
    );
    let visuals = analysis || std::env::args().any(|arg| arg == "--visuals");
    let key_lock = std::env::args().any(|arg| arg == "--key-lock");
    let varispeed = std::env::args().any(|arg| arg == "--varispeed");
    assert!(!(varispeed && key_lock), "choose --varispeed or --key-lock");
    let stagger = std::env::args().any(|arg| arg == "--stagger");
    let restarts = std::env::args().any(|arg| arg == "--restarts");
    assert!(
        !(stagger || restarts) || key_lock,
        "start comparisons require --key-lock"
    );
    if varispeed {
        for slot in 0..2 {
            handle.control(slot, Control::KeyLock(false)).unwrap();
        }
    }
    if key_lock || varispeed {
        handle.control(0, Control::Rate(1.06)).unwrap();
        if !stagger {
            handle.control(1, Control::Rate(0.94)).unwrap();
        }
    }
    if device {
        assert!(
            !(restarts && stagger),
            "use --stagger and --restarts separately on a device"
        );
        #[cfg(target_os = "macos")]
        return silent_device(
            handle,
            renderer,
            [source_rate, stem_rate],
            key_lock,
            varispeed,
            stagger,
            restarts,
        );
        #[cfg(not(target_os = "macos"))]
        panic!("--silent-device requires CoreAudio");
    }
    let blocks = 48000 * seconds / frames;

    let mut timings = Vec::with_capacity(blocks);
    #[cfg(target_os = "macos")]
    let mut cpu = Vec::with_capacity(blocks);
    // Exercise a fresh engagement every 8192 frames. Only the diagnostic changes
    // command timing. The engine always processes both decks immediately.
    for block in 0..blocks {
        if live && block % cycle == cycle / 2 {
            for slot in 0..2 {
                handle
                    .stem_mask(
                        slot,
                        handle.snapshot().slots[slot].load_ticket,
                        if block % (2 * cycle) == cycle / 2 {
                            14
                        } else {
                            7
                        },
                    )
                    .unwrap();
            }
        }
        if restarts && block % cycle == cycle / 2 {
            for slot in 0..2 {
                handle.control(slot, Control::Rate(1.)).unwrap();
            }
        }
        if restarts && block > 0 && block.is_multiple_of(cycle) {
            handle.control(0, Control::Rate(1.06)).unwrap();
            if !stagger {
                handle.control(1, Control::Rate(0.94)).unwrap();
            }
        }
        if stagger && (block == 1 || (restarts && block % cycle == 1)) {
            handle.control(1, Control::Rate(0.94)).unwrap();
        }
        if visuals && (block * frames) % 2560 < frames {
            let _ = handle.visual_samples();
        }
        #[cfg(target_os = "macos")]
        let scheduled = thread_ns();
        let started = Instant::now();
        renderer.render(&mut output, 2);
        timings.push(started.elapsed().as_secs_f64() * 1_000_000.);
        #[cfg(target_os = "macos")]
        cpu.push(thread_ns().saturating_sub(scheduled) as f64 / 1000.);
    }
    let starts = |times: &[f64]| {
        if !restarts {
            return String::from("null");
        }
        let mut peaks: Vec<_> = times
            .chunks(cycle)
            .map(|chunk| start_peak(chunk, frames, stagger))
            .collect();
        format!(
            "{{\"count\":{},{}}}",
            peaks.len(),
            summary(&mut peaks, budget)
        )
    };
    let elapsed_starts = starts(&timings);
    let wall = summary(&mut timings, budget);
    #[cfg(target_os = "macos")]
    let scheduled = format!(
        "{{\"startPeaks\":{},{}}}",
        starts(&cpu),
        summary(&mut cpu, budget)
    );
    #[cfg(not(target_os = "macos"))]
    let scheduled = "null";
    let snap = handle.snapshot();
    assert!(
        snap.slots[..6].iter().all(|s| s.playing && s.looping),
        "a probe source stopped"
    );
    println!(
        concat!(
            r#"{{"kind":"offline CPU probe, not hardware latency","sampleRate":48000,"frames":{},"slots":6,"sourceRate":{},"stemRate":{},"#,
            r#""stems":{},"stagger":{},"startPeaks":{},"visualCapture":{},"keyLock":{},"varispeed":{},"simulatedSeconds":{},"blocks":{},{},"threadCpu":{},"#,
            r#""budgetUs":{:.2},"clippedSamples":{},"limitedFrames":{}}}"#
        ),
        frames,
        source_rate,
        if live { stem_rate } else { 0 },
        live,
        stagger,
        elapsed_starts,
        visuals,
        key_lock,
        varispeed,
        seconds,
        blocks,
        wall,
        scheduled,
        budget,
        snap.clipped,
        snap.limited
    );
}

// Native VisualAudio layout, sent only from the probe control thread. A single
// packet fits within PIPE_BUF and never contains PCM from the user's library.
#[cfg(any(target_os = "macos", test))]
fn visual_packet(frame: &curado_audio::visual::VisualFrame) -> [u8; 384] {
    let mut data = [0_f32; 96];
    if let Some(m) = &frame.meters {
        data[..7].copy_from_slice(&[m.rms, m.peak, frame.pulse, 0.84, 0.38, 0.33, 2.]);
        data[7..71].copy_from_slice(&m.waveform);
        data[71..95].copy_from_slice(&frame.spectrum);
        data[95] = f32::from(m.conserve);
    }
    let mut bytes = [0; 384];
    for (out, value) in bytes.as_chunks_mut::<4>().0.iter_mut().zip(data) {
        out.copy_from_slice(&value.to_ne_bytes());
    }
    bytes
}

#[cfg(target_os = "macos")]
fn start_metal() -> std::process::Child {
    use std::io::{BufRead, BufReader};
    use std::process::{Command, Stdio};
    let mut child = Command::new("target/curado-visual-tests")
        .arg("--feed")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("run bun run visuals:mac:check first");
    let mut lines = BufReader::new(child.stdout.as_mut().unwrap()).lines();
    assert!(lines.next().unwrap().unwrap().ends_with("checks passed"));
    assert_eq!(lines.next().unwrap().unwrap(), "GPU load ready");
    child
}

/// Keep the driver's buffer at digital silence from entry to exit. Render into
/// separate, preallocated storage and move only timing samples to the reader.
#[cfg(target_os = "macos")]
fn silent_device(
    handle: curado_audio::EngineHandle,
    mut renderer: curado_audio::Renderer,
    [source_rate, stem_rate]: [usize; 2],
    key_lock: bool,
    varispeed: bool,
    stagger: bool,
    restarts: bool,
) {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use crossbeam_queue::ArrayQueue;
    use std::time::Duration;
    if cfg!(debug_assertions) {
        eprintln!("Use --release for device timing");
        std::process::exit(2);
    }
    let host = cpal::default_host();
    let default = host.default_output_device().expect("no output");
    // Match the app's named HAL stream. A frame-size change in a separate
    // process does not guarantee the buffer used by this audio unit.
    let mut args = std::env::args();
    let fixed = args.any(|a| a == "--komplete-frames").then(|| {
        let frames = args
            .next()
            .expect("missing hardware period")
            .parse::<u32>()
            .unwrap();
        assert!(matches!(frames, 128 | 256));
        assert!(!std::env::args().any(|a| a == "--slice-frames"));
        frames
    });
    let device = if fixed.is_some() {
        let name = "Komplete Audio 6 MK2";
        assert_eq!(default.name().unwrap(), name);
        let mut devices = host
            .output_devices()
            .unwrap()
            .filter(|d| d.name().is_ok_and(|n| n == name));
        let device = devices.next().expect("missing Komplete");
        assert!(devices.next().is_none(), "ambiguous Komplete");
        device
    } else {
        default
    };
    let supported = device.default_output_config().unwrap();
    assert_eq!(
        supported.sample_rate().0,
        48000,
        "requires a 48 kHz default output"
    );
    assert_eq!(supported.sample_format(), cpal::SampleFormat::F32);
    let mut config: cpal::StreamConfig = supported.into();
    if let Some(n) = fixed {
        config.buffer_size = cpal::BufferSize::Fixed(n);
    }
    let channels = config.channels as usize;
    // Internal slices are allowed only with automatic buffering.
    let mut args = std::env::args();
    let slice = args.any(|a| a == "--slice-frames").then(|| {
        let n: usize = args
            .next()
            .expect("missing slice size")
            .parse()
            .expect("invalid slice size");
        assert!(matches!(n, 128 | 256), "expected --slice-frames 128 or 256");
        n
    });
    let mut args = std::env::args();
    // At most 45,000 samples in the 65,536-entry queue at 128 frames.
    let seconds = if args.any(|a| a == "--device-seconds") {
        let n = args.next().unwrap().parse::<u64>().unwrap();
        assert!(fixed.is_some() && (15..=120).contains(&n));
        n
    } else {
        15
    };
    let mut metal = std::env::args()
        .any(|a| a == "--metal-load")
        .then(start_metal);
    let mut scratch = vec![0_f32; 4096 * channels];
    let measurements = Arc::new(ArrayQueue::new(65536));
    let writer = measurements.clone();
    let error = handle.clone();
    let mut previous = None;
    let stream = device
        .build_output_stream(
            &config,
            move |data: &mut [f32], info| {
                let start = Instant::now();
                let stamp = info.timestamp().callback;
                let delta = previous
                    .replace(stamp)
                    .map(|prev| stamp.duration_since(&prev).unwrap_or_default());
                data.fill(0.);
                if let Some(block) = scratch.get_mut(..data.len()) {
                    if let Some(frames) = slice {
                        if block.is_empty() || !block.len().is_multiple_of(frames * channels) {
                            let _ = writer.push((0, Duration::ZERO, false, None));
                            return;
                        }
                        for part in block.chunks_exact_mut(frames * channels) {
                            let begin = Instant::now();
                            renderer.render(part, channels);
                            let _ = writer.push((frames, begin.elapsed(), true, None));
                        }
                    } else {
                        renderer.render(block, channels);
                    }
                    let _ = writer.push((block.len() / channels, start.elapsed(), false, delta));
                } else {
                    let _ = writer.push((0, Duration::ZERO, false, None));
                }
            },
            move |_| error.fail(),
            None,
        )
        .unwrap();
    let snapshot = handle.snapshot();
    let live = snapshot.slots[0].stem_mask.is_some();
    let before = handle.callbacks();
    let mut pending = stagger;
    let mut changed = before;
    let mut pitched = true;
    let mut confirmed_starts = 0;
    let analysis = std::env::args().any(|arg| arg == "--visual-analysis");
    let visuals = analysis || std::env::args().any(|arg| arg == "--visuals");
    let mut analyzer = curado_audio::visual::VisualAnalyzer::default();
    let mut pulses = 0;
    stream.play().unwrap();
    let begin = Instant::now();
    while begin.elapsed() < Duration::from_secs(seconds) && !handle.failed() {
        if pending && handle.callbacks() > before {
            handle.control(1, Control::Rate(0.94)).unwrap();
            pending = false;
        }
        // Drive repeated changes from the control thread. Count only confirmed
        // pairs, since commands can straddle callbacks on a real device.
        if restarts && handle.callbacks() - changed >= 16 {
            if let Some(block) = handle.complete_block() {
                let target = if pitched { [1.06, 0.94] } else { [1., 1.] };
                if block.slots[0].rate == target[0] && block.slots[1].rate == target[1] {
                    confirmed_starts += usize::from(pitched);
                    if live {
                        for slot in 0..2 {
                            handle
                                .stem_mask(
                                    slot,
                                    block.slots[slot].load_ticket,
                                    if pitched { 14 } else { 7 },
                                )
                                .unwrap();
                        }
                    }
                    pitched = !pitched;
                    changed = block.callbacks;
                    handle
                        .control(0, Control::Rate(if pitched { 1.06 } else { 1. }))
                        .unwrap();
                    handle
                        .control(1, Control::Rate(if pitched { 0.94 } else { 1. }))
                        .unwrap();
                }
            }
        }
        if analysis {
            let frame = std::hint::black_box(analyzer.poll(Some(&handle)));
            pulses += usize::from(frame.pulse > 0.5);
            if let Some(gpu) = &mut metal {
                use std::io::Write;
                gpu.stdin
                    .as_mut()
                    .unwrap()
                    .write_all(&visual_packet(&frame))
                    .unwrap();
            }
        } else if visuals {
            let _ = handle.visual_samples();
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    drop(stream);
    if let Some(gpu) = metal {
        let result = gpu.wait_with_output().unwrap();
        assert!(result.status.success(), "Metal feed failed");
        print!("{}", String::from_utf8(result.stdout).unwrap());
    }
    if analysis {
        eprintln!("Viewer analysis enabled, {pulses} pulse readings");
    }
    assert!(!handle.failed() && !pending, "driver error or missed start");
    assert!(
        !restarts || confirmed_starts >= 2,
        "repeated starts were not confirmed"
    );
    assert!(
        !measurements.is_empty() && !measurements.is_full(),
        "missing or truncated series"
    );
    let mut groups = std::collections::BTreeMap::<(bool, usize), Vec<f64>>::new();
    let mut gaps = 0;
    let mut previous_frames = 0;
    let mut max_delta = 0_f64;
    while let Some((frames, duration, sliced, delta)) = measurements.pop() {
        if !sliced {
            if let Some(dt) = delta {
                let us = dt.as_secs_f64() * 1e6;
                max_delta = max_delta.max(us);
                let period = previous_frames as f64 * 1e6 / 48000.;
                gaps += usize::from(us == 0. || us > 1.5 * period);
            }
            previous_frames = frames;
        }
        assert_ne!(frames, 0, "oversized block or incomplete slices");
        groups
            .entry((sliced, frames))
            .or_default()
            .push(duration.as_secs_f64() * 1e6);
    }
    let snap = handle.snapshot();
    for ((sliced, frames), mut times) in groups {
        let cadence = if sliced {
            String::new()
        } else {
            format!(r#""streamGaps":{gaps},"maxStreamIntervalUs":{max_delta:.2},"#)
        };
        if let Some(n) = fixed {
            assert_eq!(
                frames, n as usize,
                "driver did not deliver the requested period"
            );
        }
        let budget = frames as f64 * 1e6 / 48000.;
        let stats = summary(&mut times, budget);
        println!(
            concat!(
                r#"{{"kind":"silent CoreAudio render",{}"sliceFrames":{},"isSlice":{},"sampleRate":48000,"channels":{},"frames":{},"slots":6,"sourceRate":{},"stemRate":{},"#,
                r#""stems":{},"visualCapture":{},"visualAnalysis":{},"keyLock":{},"varispeed":{},"stagger":{},"restarts":{},"confirmedStarts":{},"blocks":{},{},"budgetUs":{:.2},"clippedSamples":{},"limitedFrames":{}}}"#
            ),
            cadence,
            slice.unwrap_or(0),
            sliced,
            channels,
            frames,
            source_rate,
            if live { stem_rate } else { 0 },
            live,
            visuals,
            analysis,
            key_lock,
            varispeed,
            stagger,
            restarts,
            confirmed_starts,
            times.len(),
            stats,
            budget,
            snap.clipped,
            snap.limited
        );
    }
}

#[test]
fn metal_packet_matches_native_audio_layout() {
    let frame = curado_audio::visual::VisualFrame {
        meters: Some(curado_audio::VisualMeters {
            rms: 0.5,
            peak: 0.9,
            waveform: [0.7; 64],
            conserve: true,
        }),
        pulse: 0.25,
        spectrum: [0.3; 24],
    };
    let data = visual_packet(&frame);
    let values = data
        .as_chunks::<4>()
        .0
        .iter()
        .map(|x| f32::from_ne_bytes(*x))
        .collect::<Vec<_>>();
    assert_eq!(&values[..3], &[0.5, 0.9, 0.25]);
    assert_eq!(&values[7..71], &[0.7; 64]);
    assert_eq!(&values[71..95], &[0.3; 24]);
    assert_eq!(values[95], 1.);
}

#[test]
fn peaks_include_the_second_stage_and_only_the_start() {
    let times = [1., 2., 3., 4.];
    assert_eq!(start_peak(&times, 128, false), 2.);
    assert_eq!(start_peak(&times, 128, true), 3.);
    assert_eq!(start_peak(&times, 256, false), 1.);
    assert_eq!(start_peak(&times, 256, true), 2.);
    assert_eq!(start_peak(&times[..1], 128, true), 1.);
}

#[test]
fn buffer_comparisons_keep_the_start_spacing_and_adjust_the_deadline() {
    for frames in [128, 256, 512, 1024] {
        let (cycle, budget) = offline_schedule(frames);
        assert_eq!(cycle * frames, 8192);
        assert_eq!(budget, frames as f64 / 48000. * 1e6);
        assert_eq!(
            (0..48000 / frames)
                .filter(|b| (b * frames) % 2560 < frames)
                .count(),
            19
        );
    }
}

#[test]
#[should_panic(expected = "expected --frames")]
fn unsupported_buffers_are_rejected_before_rendering() {
    offline_schedule(0);
}
