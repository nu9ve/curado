pub use crate::recovery::Recovery;
use crate::{decode::Clip, recovery::Load};
use crate::{engine, EngineHandle, LoadStart, Renderer};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use serde::Serialize;
use std::{
    sync::{
        atomic::{AtomicUsize, Ordering},
        mpsc, Arc,
    },
    time::{Duration, Instant},
};

const OPEN_TIMEOUT: Duration = Duration::from_secs(5);
const STALL: Duration = Duration::from_secs(2);
const STOP_TIMEOUT: Duration = Duration::from_millis(500);
// A blocked driver can outlive a timeout. Bound the number of owners even then.
static OWNERS: AtomicUsize = AtomicUsize::new(0);
struct Permit;
impl Permit {
    fn acquire() -> Result<Self, String> {
        OWNERS
            .try_update(Ordering::AcqRel, Ordering::Acquire, |n| {
                (n < 2).then_some(n + 1)
            })
            .map(|_| Self)
            .map_err(|_| "Otra salida de audio sigue ocupada. Vuelve a intentar.".into())
    }
}
impl Drop for Permit {
    fn drop(&mut self) {
        OWNERS.fetch_sub(1, Ordering::Release);
    }
}
// Unlike uptime, Darwin's raw monotonic clock includes sleep. Read it once per
// block so the very first callback after a long suspension is already silent.
#[cfg(target_os = "macos")]
fn block_time() -> Duration {
    unsafe extern "C" {
        fn clock_gettime_nsec_np(clock_id: u32) -> u64;
    }
    const CLOCK_MONOTONIC_RAW: u32 = 4;
    // SAFETY: Darwin _time.h declares this fixed clock ID. No pointers or mutable state.
    Duration::from_nanos(unsafe { clock_gettime_nsec_np(CLOCK_MONOTONIC_RAW) })
}

#[derive(Default)]
struct Gap(Option<Duration>);
impl Gap {
    fn render<T: cpal::Sample + cpal::FromSample<f32>>(
        &mut self,
        now: Duration,
        renderer: &mut Renderer,
        data: &mut [T],
        channels: usize,
    ) {
        if self.observe(now) {
            renderer.shared.stream_error.store(true, Ordering::Relaxed);
        }
        renderer.render(data, channels);
    }
    fn observe(&mut self, now: Duration) -> bool {
        self.0
            .replace(now)
            .is_some_and(|last| now.saturating_sub(last) >= STALL)
    }
}

struct Worker {
    stop: mpsc::Sender<()>,
    finished: mpsc::Receiver<()>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputInfo {
    pub device: String,
    pub sample_rate: u32,
    pub channels: u16,
    pub buffer_frames: Option<u32>,
    pub backend: String,
}
pub struct Output {
    pub handle: EngineHandle,
    pub info: OutputInfo,
    worker: Option<Worker>,
    loads: Vec<Load>,
}
impl Output {
    /// Drive the same restoration path from an offline probe without an audio device.
    pub fn offline(
        sample_rate: u32,
        previous: Option<Recovery>,
    ) -> Result<(Self, Renderer), String> {
        let (handle, mut renderer) = engine(sample_rate);
        let loads = match previous {
            Some(source) => source.restore(&mut renderer)?,
            None => Vec::new(),
        };
        Ok((
            Self {
                handle,
                info: OutputInfo {
                    device: "Offline".into(),
                    sample_rate,
                    channels: 2,
                    buffer_frames: None,
                    backend: "Offline".into(),
                },
                worker: None,
                loads,
            },
            renderer,
        ))
    }

    pub fn recovery(&self) -> Recovery {
        Recovery {
            handle: self.handle.clone(),
            loads: self.loads.clone(),
        }
    }

    /// Keep the previous acknowledged PCM until the new ticket is visible.
    /// Only control and telemetry workers touch these references.
    pub fn load(&mut self, slot: usize, clip: Arc<Clip>, play: bool) -> Result<u64, String> {
        self.load_with(
            slot,
            clip,
            if play {
                LoadStart::Play
            } else {
                LoadStart::Paused
            },
        )
    }

    pub fn load_with(
        &mut self,
        slot: usize,
        clip: Arc<Clip>,
        start: LoadStart,
    ) -> Result<u64, String> {
        self.collect();
        let ticket = self.handle.queue_load(slot, clip.clone(), start)?;
        self.loads.push(Load { slot, ticket, clip });
        Ok(ticket)
    }

    pub fn collect(&mut self) {
        self.handle.collect();
        self.loads.retain(|l| {
            self.handle.0.meters[l.slot]
                .load_ticket
                .load(Ordering::Acquire)
                <= l.ticket
        });
    }

    /// Only wait outside app locks. A wedged driver must not block the next command.
    pub fn close(self) -> bool {
        self.close_with_timeout(STOP_TIMEOUT)
    }
    fn close_with_timeout(mut self, timeout: Duration) -> bool {
        self.handle.fail();
        let Some(worker) = self.worker.take() else {
            return true;
        };
        drop(worker.stop);
        matches!(worker.finished.recv_timeout(timeout), Ok(()))
    }
}
impl Drop for Output {
    fn drop(&mut self) {
        self.handle.fail();
        self.worker.take();
    }
}

pub fn devices() -> Result<Vec<String>, String> {
    cpal::default_host()
        .output_devices()
        .map_err(|e| e.to_string())?
        .map(|d| d.name().map_err(|e| e.to_string()))
        .collect()
}
pub fn start(device_name: Option<String>, frames: Option<u32>) -> Result<Output, String> {
    start_from(device_name, frames, None)
}
pub fn start_from(
    device_name: Option<String>,
    frames: Option<u32>,
    previous: Option<Recovery>,
) -> Result<Output, String> {
    if frames.is_some_and(|f| !(64..=4096).contains(&f)) {
        return Err("Buffer inválido".into());
    }
    let permit = Permit::acquire()?;
    let (finished_tx, finished) = mpsc::channel();
    let (ready_tx, ready_rx) = mpsc::sync_channel(1);
    let (stop_tx, stop_rx) = mpsc::channel();
    std::thread::Builder::new()
        .name("curado-device".into())
        .spawn(move || {
            let create = || -> Result<(_, _), String> {
                let host = cpal::default_host();
                // CoreAudio's DefaultOutput can follow a route change straight to the speakers.
                // Resolve it once and use a device-specific stream with disconnect notification.
                #[cfg(target_os = "macos")]
                let device_name = match device_name {
                    None => Some(
                        host.default_output_device()
                            .ok_or("No hay dispositivo de salida de audio")?
                            .name()
                            .map_err(|e| e.to_string())?,
                    ),
                    name => name,
                };
                let device = if let Some(name) = device_name {
                    let mut matches = host
                        .output_devices()
                        .map_err(|e| e.to_string())?
                        .filter(|d| d.name().ok().as_ref() == Some(&name));
                    let device = matches.next().ok_or("Dispositivo no disponible")?;
                    if matches.next().is_some() {
                        return Err(
                            "Hay varias salidas con ese nombre. Elige una salida única.".into()
                        );
                    }
                    device
                } else {
                    host.default_output_device()
                        .ok_or("No hay dispositivo de salida de audio")?
                };
                let supported = device.default_output_config().map_err(|e| e.to_string())?;
                if let (Some(n),cpal::SupportedBufferSize::Range{min,max})=(frames,supported.buffer_size()) {
                    if n<*min || n>*max {
                        return Err(format!("Esta salida acepta buffers de {min} a {max} frames. Prueba el automático."));
                    }
                }
                let format = supported.sample_format();
                let mut config: cpal::StreamConfig = supported.into();
                if let Some(f) = frames {
                    config.buffer_size = cpal::BufferSize::Fixed(f);
                }
                let (mut output, renderer) = Output::offline(config.sample_rate.0, previous)?;
                let handle = &output.handle;
                output.info = OutputInfo {
                    device: device.name().map_err(|e| e.to_string())?,
                    sample_rate: config.sample_rate.0,
                    channels: config.channels,
                    buffer_frames: frames,
                    backend: format!("{:?}", host.id()),
                };
                let stream = match format {
                    cpal::SampleFormat::F32 => {
                        stream::<f32>(&device, &config, renderer, handle.clone())
                    }
                    cpal::SampleFormat::F64 => {
                        stream::<f64>(&device, &config, renderer, handle.clone())
                    }
                    cpal::SampleFormat::I16 => {
                        stream::<i16>(&device, &config, renderer, handle.clone())
                    }
                    cpal::SampleFormat::I32 => {
                        stream::<i32>(&device, &config, renderer, handle.clone())
                    }
                    cpal::SampleFormat::U16 => {
                        stream::<u16>(&device, &config, renderer, handle.clone())
                    }
                    other => return Err(format!("Formato de salida no soportado: {other}")),
                }
                .map_err(|e| e.to_string())?;
                stream.play().map_err(|e| e.to_string())?;
                Ok((output, stream))
            };
            match create() {
                Ok((output, stream)) => {
                    let handle = output.handle.clone();
                    if ready_tx.send(Ok(output)).is_ok() {
                        let mut last = handle.callbacks();
                        let mut since = Instant::now();
                        while let Err(mpsc::RecvTimeoutError::Timeout) =
                            stop_rx.recv_timeout(Duration::from_millis(200))
                        {
                            if handle.failed() {
                                break;
                            }
                            let now = handle.callbacks();
                            if now != last {
                                last = now;
                                since = Instant::now();
                            } else if since.elapsed() >= STALL {
                                handle.fail();
                                break;
                            }
                        }
                    }
                    drop(stream);
                }
                Err(error) => {
                    let _ = ready_tx.send(Err(error));
                }
            }
            drop(permit);
            let _ = finished_tx.send(());
        })
        .map_err(|e| e.to_string())?;
    let mut output = ready_rx
        .recv_timeout(OPEN_TIMEOUT)
        .map_err(|_| "La salida de audio no respondió")??;
    output.worker = Some(Worker {
        stop: stop_tx,
        finished,
    });
    // play() returning does not prove the driver is delivering audio blocks.
    let started = Instant::now();
    while output.handle.callbacks() == 0 && !output.handle.failed() && started.elapsed() < STALL {
        std::thread::sleep(Duration::from_millis(2));
    }
    if output.handle.failed() || output.handle.callbacks() == 0 {
        return Err("La salida de audio no confirmó el primer bloque".into());
    }
    Ok(output)
}

fn stream<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    mut renderer: Renderer,
    handle: EngineHandle,
) -> Result<cpal::Stream, cpal::BuildStreamError>
where
    T: cpal::SizedSample + cpal::FromSample<f32>,
{
    let channels = config.channels as usize;
    let mut gap = Gap::default();
    #[cfg(not(target_os = "macos"))]
    let start = Instant::now();
    device.build_output_stream(
        config,
        move |data: &mut [T], _| {
            #[cfg(target_os = "macos")]
            let now = block_time();
            #[cfg(not(target_os = "macos"))]
            let now = start.elapsed();
            gap.render(now, &mut renderer, data, channels);
        },
        move |_| handle.fail(),
        None,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wake_gap_latches_silence_before_the_first_new_sample() {
        let (handle, mut renderer) = engine(48000);
        let mut gap = Gap::default();
        let mut data = [0_u16; 256];
        gap.render(Duration::ZERO, &mut renderer, &mut data, 2);
        gap.render(
            STALL - Duration::from_millis(1),
            &mut renderer,
            &mut data,
            2,
        );
        assert_eq!(handle.callbacks(), 2);
        handle.control(0, crate::Control::Master(1.)).unwrap();
        for now in [STALL * 2, STALL * 2 + Duration::from_millis(1)] {
            data.fill(123);
            gap.render(now, &mut renderer, &mut data, 2);
            assert!(data.iter().all(|v| *v == 32768));
            assert!(handle.failed());
            assert_eq!(handle.callbacks(), 2);
            assert!(handle.control(0, crate::Control::Play).is_err());
        }
    }
    #[test]
    fn closing_disarms_audio_even_when_driver_teardown_is_stuck() {
        let (mut output, _renderer) = Output::offline(48000, None).unwrap();
        let handle = output.handle.clone();
        let (stop, signal) = mpsc::channel();
        let (_stuck, finished) = mpsc::channel();
        output.worker = Some(Worker { stop, finished });
        assert!(!output.close_with_timeout(Duration::from_millis(1)));
        assert!(handle.failed());
        assert_eq!(signal.try_recv(), Err(mpsc::TryRecvError::Disconnected));
    }
    #[cfg(target_os = "macos")]
    #[test]
    #[ignore = "opens silent CoreAudio streams on the default device, automatic buffer only"]
    fn silent_coreaudio_reconnect() {
        let first = start(None, None).unwrap();
        eprintln!(
            "{} {} Hz {} ch",
            first.info.backend, first.info.sample_rate, first.info.channels
        );
        assert!(first.handle.callbacks() > 0);
        assert!(start_from(
            Some("curado-test-missing-output".into()),
            None,
            Some(first.recovery())
        )
        .is_err());
        let before = first.handle.callbacks();
        let start_time = Instant::now();
        while first.handle.callbacks() == before && start_time.elapsed() < STALL {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(first.handle.callbacks() > before && !first.handle.failed());
        let second = start_from(
            Some(first.info.device.clone()),
            None,
            Some(first.recovery()),
        )
        .unwrap();
        assert!(first.close());
        assert!(!second.handle.failed());
        second.handle.fail();
        let source = second.recovery();
        assert!(second.close());
        let third = start_from(None, None, Some(source)).unwrap();
        assert!(third.handle.snapshot().slots.iter().all(|s| !s.playing));
        assert!(third.close());
    }
}
