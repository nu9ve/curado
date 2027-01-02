//! Master telemetry for the viewer and the headless load probe. Never run
//! analysis on the audio callback.
use crate::{EngineHandle, VisualMeters, VISUAL_SAMPLES};

#[derive(Default)]
pub struct VisualAnalyzer {
    spectrum: [f32; 24],
    previous: [f32; 24],
    floor: f32,
    pulse: f32,
    cooldown: u8,
}

impl VisualAnalyzer {
    // Positive spectral flux with more weight on low frequencies. A held tone
    // should settle even when loud. This is a visual envelope, never a beat clock.
    fn advance(&mut self, bins: Option<[f32; 24]>) {
        self.pulse *= 0.76;
        self.cooldown = self.cooldown.saturating_sub(1);
        let Some(bins) = bins else { return };
        let mut flux = 0.;
        for (i, level) in bins.into_iter().enumerate() {
            flux += (level - self.previous[i]).max(0.) * if i < 7 { 1. } else { 0.35 };
            self.previous[i] = level;
            let current = &mut self.spectrum[i];
            *current += (level - *current) * if level > *current { 0.78 } else { 0.24 };
        }
        if self.cooldown == 0 && flux > self.floor * 1.65 + 0.18 {
            self.pulse = (flux * 0.65).clamp(0.35, 1.);
            self.cooldown = 4;
        }
        self.floor += (flux - self.floor) * 0.13;
    }

    /// Single reader on the visual worker. No allocations or slot snapshots.
    pub fn poll(&mut self, handle: Option<&EngineHandle>) -> VisualFrame {
        let meters = if let Some(handle) = handle.filter(|h| !h.failed()) {
            self.advance(
                handle
                    .visual_samples()
                    .map(|(samples, rate)| spectrum(&samples, rate)),
            );
            Some(handle.visual_meters())
        } else {
            self.advance(Some([0.; 24]));
            None
        };
        VisualFrame {
            meters,
            pulse: self.pulse,
            spectrum: self.spectrum,
        }
    }
}
pub struct VisualFrame {
    pub meters: Option<VisualMeters>,
    pub pulse: f32,
    pub spectrum: [f32; 24],
}

/// Hann-windowed radix-2 FFT, used only by the visual worker. Log bins are
/// approximate display magnitudes; this is not calibrated audio metering.
fn spectrum(samples: &[f32; VISUAL_SAMPLES], sample_rate: u32) -> [f32; 24] {
    let n = VISUAL_SAMPLES;
    let mut real = [0.0_f32; VISUAL_SAMPLES];
    let mut imag = [0.0_f32; VISUAL_SAMPLES];
    let bits = n.trailing_zeros();
    static HANN: std::sync::OnceLock<[f32; VISUAL_SAMPLES]> = std::sync::OnceLock::new();
    let window = HANN.get_or_init(|| {
        std::array::from_fn(|i| {
            0.5 - 0.5 * (2. * std::f32::consts::PI * i as f32 / (n - 1) as f32).cos()
        })
    });
    for (i, sample) in samples.iter().enumerate() {
        let reversed = i.reverse_bits() >> (usize::BITS - bits);
        real[reversed] = sample * window[i];
    }
    let mut size = 2;
    while size <= n {
        let angle = -2. * std::f32::consts::PI / size as f32;
        let (step_i, step_r) = angle.sin_cos();
        for base in (0..n).step_by(size) {
            let (mut wr, mut wi) = (1., 0.);
            for j in 0..size / 2 {
                let a = base + j;
                let b = a + size / 2;
                let tr = wr * real[b] - wi * imag[b];
                let ti = wr * imag[b] + wi * real[b];
                real[b] = real[a] - tr;
                imag[b] = imag[a] - ti;
                real[a] += tr;
                imag[a] += ti;
                (wr, wi) = (wr * step_r - wi * step_i, wr * step_i + wi * step_r);
            }
        }
        size *= 2;
    }
    let high = 16000.0_f32.min(sample_rate as f32 * 0.5);
    std::array::from_fn(|bin| {
        let low_hz = 40. * (high / 40.).powf(bin as f32 / 24.);
        let high_hz = 40. * (high / 40.).powf((bin + 1) as f32 / 24.);
        let first = ((low_hz * n as f32 / sample_rate as f32).floor() as usize).clamp(1, n / 2 - 1);
        let last =
            ((high_hz * n as f32 / sample_rate as f32).ceil() as usize).clamp(first + 1, n / 2);
        let magnitude = (first..last)
            .map(|i| real[i].hypot(imag[i]) * 4. / n as f32)
            .fold(0., f32::max);
        (magnitude * 2.).sqrt().clamp(0., 1.)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pulse_follows_attacks_and_releases_on_sustained_audio() {
        let mut v = VisualAnalyzer::default();
        v.advance(Some([0.; 24]));
        assert_eq!(v.pulse, 0.);
        let mut bins = [0.; 24];
        bins[..3].fill(0.7);
        v.advance(Some(bins));
        assert_eq!(v.pulse, 1.);
        v.advance(Some([0.; 24]));
        v.advance(Some(bins));
        assert!(v.pulse < 0.6);
        for _ in 0..24 {
            v.advance(Some(bins));
        }
        assert!(v.pulse < 0.01);
        v.advance(Some([0.; 24]));
        v.advance(Some(bins));
        assert_eq!(v.pulse, 1.);
    }

    #[test]
    fn spectrum_tracks_bass_mid_and_treble_and_silence() {
        assert_eq!(spectrum(&[0.; VISUAL_SAMPLES], 48000), [0.; 24]);
        for frequency in [100., 1000., 8000.] {
            let samples = std::array::from_fn(|i| {
                (2. * std::f32::consts::PI * frequency * i as f32 / 48000.).sin() * 0.5
            });
            let bins = spectrum(&samples, 48000);
            let peak = bins
                .iter()
                .enumerate()
                .max_by(|a, b| a.1.total_cmp(b.1))
                .unwrap()
                .0;
            let center = 40. * (16000.0_f32 / 40.).powf((peak as f32 + 0.5) / 24.);
            assert!(
                (center / frequency).ln().abs() < 0.45,
                "{frequency} Hz mapped to {center} Hz"
            );
            assert!(bins[peak] > 0.7);
        }
    }
}
