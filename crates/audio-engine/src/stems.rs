//! Prepared parts share the source clock, pitch voice, FX and reclamation of their deck.
use crate::{decode::Clip, resample};

pub const ALL: u8 = 15;
pub const PARTS: [&str; 4] = ["drums", "bass", "other", "vocals"];

#[derive(Debug)]
pub struct Bank {
    parts: [Vec<[f32; 2]>; 4],
    ratio: f64,
}
impl Bank {
    pub fn new(source: &Clip, parts: [Vec<[f32; 2]>; 4], rate: u32) -> Result<Box<Self>, String> {
        let frames = parts[0].len();
        if rate == 0
            || source.sample_rate == 0
            || frames == 0
            || (frames as f64 - source.duration() * rate as f64).abs() > 2.
            || parts.iter().any(|p| p.len() != frames)
        {
            return Err("Los cuatro stems deben estar alineados con la pista.".into());
        }
        Ok(Box::new(Self {
            parts,
            ratio: rate as f64 / source.sample_rate as f64,
        }))
    }
    pub fn bytes(&self) -> usize {
        self.parts
            .iter()
            .map(|p| p.capacity() * std::mem::size_of::<[f32; 2]>())
            .sum()
    }
}

const DRY: [f32; 5] = [1., 0., 0., 0., 0.];

#[derive(Clone, Copy)]
pub(crate) struct Mix {
    pub mask: u8,
    levels: [f32; 5],
    target: [f32; 5],
    remaining: u32,
}
impl Default for Mix {
    fn default() -> Self {
        Self {
            mask: ALL,
            levels: DRY,
            target: DRY,
            remaining: 0,
        }
    }
}
impl Mix {
    pub fn select(&mut self, mask: u8, rate: u32) {
        if self.mask == mask {
            return;
        }
        self.mask = mask;
        self.target = if mask == ALL {
            DRY
        } else {
            let mut target = [0.; 5];
            for (i, part) in target[1..].iter_mut().enumerate() {
                *part = f32::from(mask & (1 << i) != 0);
            }
            target
        };
        self.remaining = (rate / 100).max(1);
    }
    pub fn tick(&mut self) {
        if self.remaining == 0 {
            return;
        }
        if self.remaining == 1 {
            self.levels = self.target;
        } else {
            let step = 1. / self.remaining as f32;
            for (value, target) in self.levels.iter_mut().zip(self.target) {
                *value += (target - *value) * step;
            }
        }
        self.remaining -= 1;
    }
    pub fn source(self, clip: &Clip) -> Source<'_> {
        Source {
            clip,
            levels: self.levels,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Source<'a> {
    clip: &'a Clip,
    pub(super) levels: [f32; 5],
}
impl Source<'_> {
    /// Pitch reads sequential PCM at a fixed source/output ratio. On a settled
    /// mask, mix the taps once in source space before applying the linear sinc.
    /// Keep history offsets relative to the read head to avoid accumulating drift.
    pub fn pitch_input(self, head: f64, offset: isize, step: f64, out: &mut [[f32; 2]]) {
        const SPAN: usize = 128;
        // A dry-to-parts fade can share the same filter if both sources
        // use the same clock. Keep the scalar path for different clocks.
        let bank = self
            .clip
            .stems
            .as_ref()
            .filter(|bank| self.levels[0] == 0. || (self.levels[0] != 1. && bank.ratio == 1.));
        for (i, span) in out.chunks_mut(SPAN).enumerate() {
            let base = offset + (i * SPAN) as isize;
            let position = |n: usize| head + (base + n as isize) as f64 * step;
            let first = position(0);
            if self.levels[0] == 1.
                && step == 1.
                && resample::read_unity(&self.clip.samples, first, span)
            {
                continue;
            }
            if let Some(bank) = bank {
                let speed = step * bank.ratio;
                let start = first * bank.ratio;
                // One guard on each side for interpolation. At most 2x downsampling
                // fits this stack buffer; use the usual reader for edges and higher rates.
                let guard = resample::TAPS / 2;
                if speed <= 2. && start >= guard as f64 {
                    let from = start as usize - guard;
                    let end = (position(span.len() - 1) * bank.ratio) as usize + guard + 1;
                    let mut scratch = [[0.; 2]; SPAN * 2 + resample::TAPS];
                    if end <= bank.parts[0].len()
                        && (self.levels[0] == 0. || end <= self.clip.samples.len())
                        && end - from <= scratch.len()
                    {
                        let mix = &mut scratch[..end - from];
                        if self.levels[0] != 0. {
                            for (dst, sample) in mix.iter_mut().zip(&self.clip.samples[from..end]) {
                                *dst = sample.map(|x| x * self.levels[0]);
                            }
                        }
                        for (pcm, &level) in bank.parts.iter().zip(&self.levels[1..]) {
                            if level == 0. {
                                continue;
                            }
                            for (dst, sample) in mix.iter_mut().zip(&pcm[from..end]) {
                                dst[0] += level * sample[0];
                                dst[1] += level * sample[1];
                            }
                        }
                        if step == 1.
                            && bank.ratio == 1.
                            && resample::read_unity(mix, start - from as f64, span)
                        {
                            continue;
                        }
                        for (n, frame) in span.iter_mut().enumerate() {
                            *frame =
                                resample::read(mix, position(n) * bank.ratio - from as f64, speed);
                        }
                        continue;
                    }
                }
            }
            for (n, frame) in span.iter_mut().enumerate() {
                let pos = position(n);
                *frame = if pos < 0. {
                    [0.; 2]
                } else {
                    self.read(pos, step)
                };
            }
        }
    }

    #[inline]
    pub fn read(self, position: f64, speed: f64) -> [f32; 2] {
        if self.levels[0] == 1. {
            return resample::read(&self.clip.samples, position, speed);
        }
        let Some(bank) = &self.clip.stems else {
            return resample::read(&self.clip.samples, position, speed);
        };
        let mut sum = [0.; 2];
        if self.levels[0] != 0. {
            sum = resample::read(&self.clip.samples, position, speed).map(|s| s * self.levels[0]);
        }
        for (pcm, &level) in bank.parts.iter().zip(&self.levels[1..]) {
            if level != 0. {
                let frame = resample::read(pcm, position * bank.ratio, speed * bank.ratio);
                sum[0] += level * frame[0];
                sum[1] += level * frame[1];
            }
        }
        sum
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{engine, Control};
    use std::sync::Arc;

    fn source(rate: u32) -> Clip {
        let mut clip = Clip {
            id: 11,
            samples: vec![[0.3; 2]; 48000],
            sample_rate: 48000,
            cues: Default::default(),
            waveform: vec![],
            title: None,
            artist: None,
            loudness: None,
            beats: None,
            music: Default::default(),
            stems: None,
        };
        let parts = std::array::from_fn(|i| {
            let mut pcm = vec![[0.01 * (1 << i) as f32; 2]; rate as usize];
            pcm[rate as usize / 2] = [0.2; 2];
            pcm
        });
        clip.stems = Some(Bank::new(&clip, parts, rate).unwrap());
        clip
    }

    #[test]
    fn pitch_spans_track_scalar_audio_across_rates_masks_and_edges() {
        resample::prepare();
        for rate in [44100, 48000, 96000] {
            let mut clip = source(rate);
            let parts = &mut clip.stems.as_mut().unwrap().parts;
            for (j, pcm) in parts.iter_mut().enumerate() {
                for (i, sample) in pcm.iter_mut().enumerate() {
                    let phase = (i * (j + 1)) as f32;
                    *sample = [(phase * 0.093).sin() * 0.2, (phase * 0.211).cos() * 0.2];
                }
            }
            for mask in [0, 1, 7, 10, 14, ALL] {
                let mut mix = Mix::default();
                mix.select(mask, 48000);
                for tick in 1..=480 {
                    mix.tick();
                    if tick != 173 && tick != 480 {
                        continue;
                    }
                    let src = mix.source(&clip);
                    for output_rate in [44100, 48000, 96000] {
                        let step = 48000. / output_rate as f64;
                        for (head, offset) in
                            [(80.25, -384), (3000., 0), (9000.127, -512), (47800.75, 0)]
                        {
                            let mut buffer = [[f32::NAN; 2]; 513];
                            src.pitch_input(head, offset, step, &mut buffer);
                            for (n, actual) in buffer.iter().enumerate() {
                                let pos = head + (offset + n as isize) as f64 * step;
                                let expected = if pos < 0. {
                                    [0.; 2]
                                } else {
                                    src.read(pos, step)
                                };
                                for (got, want) in actual.iter().zip(expected) {
                                    assert!((got-want).abs() < 0.000001,
                                        "{rate} → {output_rate}, mask {mask}, frame {pos}: {got} vs {want}");
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn every_combination_uses_one_clock_and_returns_to_exact_dry() {
        for rate in [44100, 48000] {
            let clip = source(rate);
            let mut mix = Mix::default();
            for mask in 0..=ALL {
                let mut previous = mix.source(&clip).read(2000., 1.)[0];
                mix.select(mask, 48000);
                for _ in 0..480 {
                    mix.tick();
                    let level = mix.source(&clip).read(2000., 1.)[0];
                    assert!((level - previous).abs() < 0.001);
                    previous = level;
                }
                if mask == ALL {
                    assert_eq!(mix.source(&clip).read(24000., 1.), clip.samples[24000]);
                } else {
                    assert!((previous - 0.01 * mask as f32).abs() < 0.0001);
                    // The sinc filter changes impulse height at 44.1 → 48 kHz.
                    if mask != 0 {
                        let level = |pos: i32| mix.source(&clip).read(pos as f64, 1.)[0];
                        assert_eq!(
                            (23990..=24010).max_by(|a, b| level(*a).total_cmp(&level(*b))),
                            Some(24000)
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn stem_mute_latency_and_transport() {
        for pitched in [false, true] {
            let (h, mut r) = engine(48000);
            let ticket = h.load_and_play(0, Arc::new(source(48000))).unwrap();
            if pitched {
                h.control(0, Control::Rate(1.06)).unwrap();
            }
            r.render(&mut vec![0_f32; 24000], 2);
            let before = h.snapshot().slots[0].position;
            h.stem_mask(0, ticket, 0).unwrap();
            let mut data = vec![0_f32; 24000];
            r.render(&mut data, 2);
            let last = data
                .as_chunks::<2>()
                .0
                .iter()
                .rposition(|v| v[0].abs() > 0.0001)
                .unwrap();
            println!(
                "mute to -80 dBFS at 48 kHz, key lock active {pitched}: {} frames",
                last + 1
            );
            assert!(last < 960);
            let after = h.snapshot();
            let played = after.slots[0].position - before;
            assert!((played - 0.25 * f64::from(after.slots[0].rate)).abs() < 0.0001);
            h.stem_mask(0, ticket, ALL).unwrap();
            r.render(&mut data, 2);
            assert!(data.last().unwrap().abs() > 0.01);
        }
    }

    #[test]
    fn deck_masks_follow_load_tickets_not_other_decks_or_the_player() {
        let (h, mut r) = engine(48000);
        let clip = Arc::new(source(48000));
        let a = h.load_and_play(0, clip.clone()).unwrap();
        let b = h.load_and_play(1, clip.clone()).unwrap();
        let render = |r: &mut crate::Renderer| r.render(&mut [0_f32; 1024], 2);
        render(&mut r);
        assert!(h.stem_mask(2, a, 1).is_err());
        assert!(h.stem_mask(0, a, 16).is_err());
        h.stem_mask(0, a, 8).unwrap();
        h.stem_mask(1, b, 0).unwrap();
        for slot in 0..2 {
            h.control(slot, Control::Seek(0.45)).unwrap();
        }
        render(&mut r);
        let snap = h.snapshot();
        assert_eq!(snap.slots[0].stem_mask, Some(8));
        assert_eq!(snap.slots[1].stem_mask, Some(0));
        assert_eq!(snap.slots[0].position, snap.slots[1].position);
        assert_eq!(r.decks[1].frame(48000), [0.; 2]);
        assert!((r.decks[0].frame(48000)[0] - 0.08 * 0.8).abs() < 0.0001);
        h.load(0, clip).unwrap();
        h.stem_mask(0, a, 2).unwrap();
        render(&mut r);
        assert_eq!(h.snapshot().slots[0].stem_mask, Some(ALL));
        assert!(h.stem_mask(0, a, 2).is_err());
        h.control(0, Control::SetMode(false)).unwrap();
        render(&mut r);
        assert_eq!(h.snapshot().slots[1].stem_mask, Some(ALL));
    }
}
