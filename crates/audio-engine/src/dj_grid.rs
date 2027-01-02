//! Offline 4/4 interpretation of the suite's estimate. Never called by the renderer.
use crate::music::{self, MusicAnalysis};

pub fn analyze(samples: &[[f32; 2]], sample_rate: u32) -> MusicAnalysis {
    refine(samples, sample_rate, music::analyze(samples, sample_rate))
}

/// Keep the shared key, first sound, confidence and no-tempo decision. Bound the extra
/// pass to ten minutes and skip short excerpts without enough bars to compare.
pub fn refine(samples: &[[f32; 2]], sample_rate: u32, base: MusicAnalysis) -> MusicAnalysis {
    if base.manual
        || base.imported
        || !base.valid()
        || base.bpm.is_none_or(|b| !(70.0..=180.).contains(&b))
        || !(8000..=192000).contains(&sample_rate)
        || samples.len() < sample_rate as usize * 16
    {
        return base;
    }
    let (tick, energy) = features(
        &samples[..samples.len().min(600 * sample_rate as usize)],
        sample_rate,
    );
    interpret(tick, energy, base)
}

type Bands = [f32; 3];
// Five-millisecond stereo energy in bass, residual and first difference. Keep
// channels separate until squaring so antiphase transients still register.
fn features(samples: &[[f32; 2]], sample_rate: u32) -> (f64, Vec<Bands>) {
    let hop = (sample_rate as usize / 200).max(1);
    let mut bass = [0f32; 2];
    let mut prev = [0f32; 2];
    let alpha = 1. - (-std::f32::consts::TAU * 160. / sample_rate as f32).exp();
    let energy = samples
        .chunks(hop)
        .map(|frames| {
            let mut power = [0f32; 3];
            for frame in frames {
                for c in 0..2 {
                    bass[c] += alpha * (frame[c] - bass[c]);
                    power[0] += bass[c] * bass[c];
                    power[1] += (frame[c] - bass[c]).powi(2);
                    power[2] += (frame[c] - prev[c]).powi(2);
                }
                prev = *frame;
            }
            for value in &mut bass {
                if value.abs() < 1e-18 {
                    *value = 0.;
                }
            }
            power.map(f32::sqrt)
        })
        .collect();
    (hop as f64 / sample_rate as f64, energy)
}

// Compare attacks to the previous 10–15 ms. Equalize the bands and limit isolated
// peaks so a single loud hit cannot determine the grid for an entire track.
fn attacks(energy: &[Bands]) -> Vec<Bands> {
    let mut sum = [0.; 3];
    let mut flux = Vec::with_capacity(energy.len());
    for (i, frame) in energy.iter().enumerate() {
        let mut rise = [0.; 3];
        for k in 0..3 {
            let earlier = if i < 3 {
                0.
            } else {
                (energy[i - 2][k] + energy[i - 3][k]) * 0.5
            };
            rise[k] = (frame[k] - earlier).max(0.);
            sum[k] += rise[k];
        }
        flux.push(rise);
    }
    let scale = sum.map(|v| energy.len() as f32 / v.max(1e-8));
    for frame in &mut flux {
        for k in 0..3 {
            frame[k] = (frame[k] * scale[k]).min(20.);
        }
    }
    flux
}

fn tempo(flux: &[Bands], tick: f64, bpm: f64) -> f64 {
    // A steady subdivision alone is ambiguous. Check whether the same timbres
    // return over two, four and eight beats, including triplet alternatives.
    let mut mean = [0.; 3];
    for f in flux {
        for k in 0..3 {
            mean[k] += f[k];
        }
    }
    let mean = mean.map(|x| x / flux.len() as f32);
    let centered: Vec<Bands> = flux
        .iter()
        .map(|f| std::array::from_fn(|k| f[k] - mean[k]))
        .collect();
    let correlation = |lag: usize| {
        let mut sum = 0.;
        for (a, b) in centered.iter().zip(&centered[lag..]) {
            sum += a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        }
        sum / (flux.len() - lag) as f32
    };
    let var = correlation(0);
    if var < 1e-6 {
        return bpm;
    }
    let at = |beats: f64| correlation((beats * 60. / (bpm * tick)).round() as usize) / var;
    let score = |ratio: f64| {
        [0.5, 1., 2., 4., 8.]
            .map(|k| at(k / ratio))
            .iter()
            .sum::<f32>()
            / 5.
    };
    // Require a margin in normalized correlation before moving off the base grid.
    let mut winner = bpm;
    let support = score(1.);
    let mut best = support + 0.085;
    for ratio in [1.5, 4. / 3., 0.75, 2. / 3.] {
        let candidate = (bpm * ratio * 100.).round() / 100.;
        if (70.0..=180.).contains(&candidate) {
            // When both octaves explain the same triplet error, prefer the one
            // with evidence for the shorter subdivision.
            let strength = score(ratio)
                - if candidate <= 90. && at(0.25 / ratio) > 0.2 {
                    0.15
                } else {
                    0.
                };
            // A syncopated break can have no matching timbres on consecutive
            // eighths. An exact four-beat cycle with alternating halves resolves
            // the alias when the initial grid has no periodic support.
            if support < 0.05
                && at(4. / ratio) > 0.85
                && at(4. / ratio) > at(2. / ratio) + 0.3
                && at(1. / ratio) > 0.1
            {
                return candidate;
            }
            if strength > best && at(0.5 / ratio) > 0.1 {
                winner = candidate;
                best = strength;
            }
        }
    }
    if winner != bpm {
        return winner;
    }
    // A stronger eighth-note pulse than sixteenths can support double time.
    // A big jump at four beats instead suggests alternating accents at half time.
    if bpm < 90.
        && at(0.5) > at(0.25) + 0.06
        && at(0.5) > 0.2
        && (at(0.5) > at(1.) || at(4.) < at(2.) + 0.075 && at(8.) < at(2.) + 0.1)
    {
        return bpm * 2.;
    }
    if bpm >= 140.
        && at(4.) > at(2.) + 0.18
        && ((at(4.) > at(1.) + 0.24 && at(1.) < 0.25) || at(0.5) < 0.05)
    {
        return bpm / 2.;
    }
    bpm
}

fn distance(x: f64, y: f64, p: f64) -> f64 {
    ((x - y + p / 2.).rem_euclid(p) - p / 2.).abs()
}

fn phase(flux: &[Bands], tick: f64, period: f64, base: MusicAnalysis, changed: bool) -> f64 {
    let n = (period / tick).round() as usize;
    let mut profile = vec![0.; n];
    for (i, f) in flux.iter().enumerate() {
        let slot = (i as f64 * tick / period * n as f64).round() as usize % n;
        profile[slot] += f[0] + f[1] + 0.4 * f[2];
    }
    // Smooth across the wrap. A rise spanning several bins peaks about one tick
    // after its attack. Retain core's full-rate timing on the same pulse.
    let time = |i: usize| (i as f64 * period / n as f64 - tick).rem_euclid(period);
    let score = |i: usize| {
        let mut strength = 0.;
        for j in 0usize..7 {
            strength += (4 - j.abs_diff(3)) as f32 * profile[(i + n + j - 3) % n];
        }
        if distance(time(i), base.first_sound, period) < 0.025 {
            strength *= 1.8;
        }
        if !changed && distance(time(i), base.beat_offset, period) < 0.025 {
            strength *= 1.25;
        }
        strength
    };
    let mut winner = (0, 0.);
    for i in 0..n {
        let strength = score(i);
        if strength > winner.1 {
            winner = (i, strength);
        }
    }
    let offset = time(winner.0);
    if !changed
        && (distance(offset, base.beat_offset, period) < 0.03
            || distance(offset, base.first_sound, period) > 0.025)
    {
        base.beat_offset
    } else {
        offset
    }
}

fn bar(
    energy: &[Bands],
    tick: f64,
    period: f64,
    offset: f64,
    base: MusicAnalysis,
    changed: bool,
) -> usize {
    let slot = |time: f64| (((time - offset) / period).round() as i64).rem_euclid(4) as usize;
    let first = slot(base.first_sound);
    let original = slot(base.downbeat);
    // An attack at time zero can fall just before the first representable grid line.
    // Use signed beat numbers so it votes for the preceding beat in that case.
    let aligned = distance(base.first_sound, offset, period) < 0.03;
    let mut beats = Vec::new();
    let mut start = 0;
    for i in 0.. {
        let end = ((offset + i as f64 * period) / tick).round() as usize;
        if end >= energy.len() {
            break;
        }
        let mut level = [0.; 3];
        for frame in &energy[start..end] {
            for k in 0..3 {
                level[k] += frame[k];
            }
        }
        beats.push(level);
        start = end;
    }
    let mut totals = [0.; 3];
    for beat in &beats {
        for k in 0..3 {
            totals[k] += beat[k];
        }
    }
    // Detect a repeated bass accent on the beat itself. An isolated accent
    // produces equal energy differences on both its leading and trailing edges.
    let mut accents = [0.; 4];
    let mut counts = [0; 4];
    for (i, level) in beats.iter().skip(1).enumerate() {
        accents[i % 4] += level[0];
        counts[i % 4] += 1;
    }
    for (v, n) in accents.iter_mut().zip(counts) {
        *v /= n as f32;
    }
    let average = accents.iter().sum::<f32>() / 4.;
    // A clearly accented opening that recurs every bar also disambiguates
    // short clips, where a single outro could dominate all section votes.
    if aligned && accents[first] > 1.25 * average && accents.iter().all(|v| *v <= accents[first]) {
        return first;
    }
    let mut changes = [0.; 4];
    // Compare the energy on either side of each boundary, accumulating evidence
    // at the same place in successive four-bar phrases.
    for span in [1, 4, 8] {
        let mut votes = [0.; 16];
        for i in span + 1..beats.len() - span {
            for k in 0..3 {
                let delta: f32 = (0..span)
                    .map(|j| beats[i + 1 + j][k] - beats[i - j][k])
                    .sum();
                votes[i % 16] += (delta / totals[k].max(1e-8)).powi(2);
            }
        }
        let mean = votes.iter().sum::<f32>() / 16.;
        for (i, value) in changes.iter_mut().enumerate() {
            *value += votes[i..].iter().step_by(4).copied().fold(0., f32::max) / mean.max(1e-9);
        }
    }
    let total = changes.iter().sum::<f32>().max(1e-9);
    for (i, value) in changes.iter_mut().enumerate() {
        *value *= 4. / total;
        if average > 0. {
            *value += ((accents[i] / average - 1.) * 2.).clamp(-0.5, 1.5);
        }
        if i == original && !changed {
            *value += 0.55;
        }
        if i == first {
            *value += if aligned { 0.8 } else { 0.15 };
        }
    }
    (0..4)
        .max_by(|a, b| changes[*a].total_cmp(&changes[*b]))
        .unwrap()
}

fn interpret(tick: f64, energy: Vec<Bands>, mut base: MusicAnalysis) -> MusicAnalysis {
    let bpm = base.bpm.unwrap();
    let flux = attacks(&energy);
    if flux.iter().all(|f| *f == [0.; 3]) {
        return base;
    }
    let next = tempo(&flux, tick, bpm);
    let period = 60. / next;
    let changed = next != bpm;
    if !changed && base.bpm_confidence < 0.2 {
        return base;
    }
    let offset = phase(&flux, tick, period, base, changed);
    let downbeat = bar(&energy, tick, period, offset, base, changed);
    base.bpm = Some(next);
    base.beat_offset = offset;
    base.downbeat = offset + downbeat as f64 * period;
    base
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(bpm: f64) -> MusicAnalysis {
        MusicAnalysis {
            version: music::ANALYSIS_VERSION,
            bpm: Some(bpm),
            bpm_confidence: 0.75,
            key: Some(music::MusicalKey {
                tonic: 2,
                minor: true,
            }),
            ..Default::default()
        }
    }

    // Impulses with an accent on the first beat. Opposite channels cancel in mono.
    fn pulses(rate: u32, start: f64) -> Vec<[f32; 2]> {
        let mut samples = vec![[0.; 2]; rate as usize * 20];
        for n in 0..36 {
            let pos = ((start + n as f64 * 0.5) * rate as f64).round() as usize;
            let peak = if n % 4 == 0 { 1. } else { 0.45 };
            samples[pos] = [peak, -peak];
        }
        samples
    }

    #[test]
    fn recovers_pulse_after_silence_and_offbeat_estimate() {
        for rate in [8000, 44100, 48000] {
            let first_sound = 1.375;
            let base = MusicAnalysis {
                beat_offset: 0.125,
                downbeat: 0.125,
                first_sound,
                ..grid(120.)
            };
            let result = refine(&pulses(rate, first_sound), rate, base);
            assert_eq!(result.bpm, base.bpm);
            assert_eq!(result.key, base.key);
            assert_eq!(result.first_sound, first_sound);
            assert!(
                distance(result.beat_offset, first_sound, 0.5) < 0.01,
                "{result:?}"
            );
            assert!(
                distance(result.downbeat, first_sound, 2.) < 0.01,
                "{result:?}"
            );
        }
    }

    #[test]
    fn first_attack_can_be_one_beat_before_the_wrapped_offset() {
        let base = MusicAnalysis {
            beat_offset: 0.499,
            downbeat: 0.499,
            ..grid(120.)
        };
        let result = refine(&pulses(16000, 0.), 16000, base);
        assert_eq!(result.beat_offset, base.beat_offset);
        assert!(distance(result.downbeat, 0., 2.) < 0.002, "{result:?}");
    }

    #[test]
    fn four_beat_break_resolves_a_triplet_alias() {
        // 150 BPM, 80 ticks per beat. The second low hit anticipates the backbeat.
        let pattern = [
            (0, 0),
            (40, 2),
            (80, 1),
            (120, 2),
            (200, 0),
            (240, 1),
            (280, 2),
        ];
        let mut flux = vec![[0.; 3]; 320 * 20];
        for bar in flux.as_chunks_mut::<320>().0 {
            for (i, k) in pattern {
                bar[i][k] = 1.;
            }
        }
        assert_eq!(tempo(&flux, 0.005, 112.5), 150.);
    }

    #[test]
    fn alternating_kick_and_snare_can_outvote_eighth_notes() {
        let mut flux = vec![[0.; 3]; 320 * 20];
        for bar in flux.as_chunks_mut::<320>().0 {
            bar[0][0] = 1.;
            bar[160][1] = 1.;
            for beat in bar.iter_mut().step_by(80) {
                beat[2] = 0.4;
            }
        }
        assert_eq!(tempo(&flux, 0.005, 150.), 75.);
    }

    #[test]
    fn protected_unknown_and_short_inputs_keep_their_metadata() {
        let samples = pulses(8000, 0.);
        let base = MusicAnalysis {
            beat_offset: 0.25,
            ..grid(120.)
        };
        for original in [
            MusicAnalysis {
                manual: true,
                ..base
            },
            MusicAnalysis {
                imported: true,
                ..base
            },
            MusicAnalysis { bpm: None, ..base },
            MusicAnalysis {
                bpm_confidence: 0.05,
                ..base
            },
        ] {
            assert_eq!(refine(&samples, 8000, original), original);
        }
        assert_eq!(refine(&samples[..8000], 8000, base), base);
        assert_eq!(refine(&samples, 0, base), base);
        assert_eq!(refine(&vec![[0.; 2]; 160000], 8000, base), base);
    }
}
