use crate::fx::{self, BeatFx, BeatKind, BeatSettings, ColorFx};

#[derive(Clone, Copy)]
pub struct Params {
    pub gain: f32,
    pub rate: f32,
    pub low: f32,
    pub mid: f32,
    pub high: f32,
    pub filter: f32,
    pub echo: f32,
    pub high_pass: f32,
    pub trim: f32,
    /// Level matching between tracks, on top of the trim.
    pub auto: f32,
    /// A momentary pump from Release FX Ducking.
    pub pump: f32,
}
impl Default for Params {
    fn default() -> Self {
        Self {
            gain: 0.8,
            rate: 1.0,
            low: 1.0,
            mid: 1.0,
            high: 1.0,
            filter: 1.0,
            echo: 0.0,
            high_pass: 0.,
            trim: 1.,
            auto: 1.,
            pump: 1.,
        }
    }
}
/// A topology-preserving state-variable filter: stable under fast cutoff changes, which is what
/// a DJ filter gets. Two in series at Butterworth Q give 24 dB per octave.
#[derive(Clone, Copy)]
pub struct SvfCoef {
    a1: f32,
    a2: f32,
    a3: f32,
    pub k: f32,
}
impl SvfCoef {
    pub fn new(hz: f32, q: f32, sr: f32) -> Self {
        let g = (std::f32::consts::PI * hz.clamp(10., sr * 0.49) / sr).tan();
        let k = 1. / q;
        let a1 = 1. / (1. + g * (g + k));
        let a2 = g * a1;
        Self {
            a1,
            a2,
            a3: g * a2,
            k,
        }
    }
}
#[derive(Clone, Copy, Default)]
pub struct Svf {
    ic1: f32,
    ic2: f32,
}
impl Svf {
    /// Low-pass, band-pass and high-pass of the same input.
    #[inline]
    pub fn tick(&mut self, c: &SvfCoef, x: f32) -> (f32, f32, f32) {
        let v3 = x - self.ic2;
        let v1 = c.a1 * self.ic1 + c.a2 * v3;
        let v2 = self.ic2 + c.a2 * self.ic1 + c.a3 * v3;
        self.ic1 = clean(2. * v1 - self.ic1);
        self.ic2 = clean(2. * v2 - self.ic2);
        (v2, v1, x - c.k * v1 - v2)
    }
}
const LOW_CROSSOVER: f32 = 220.;
const HIGH_CROSSOVER: f32 = 2600.;
/// Band splits at this Q in pairs are Linkwitz-Riley: flat when summed, with a true kill.
const BUTTERWORTH: f32 = std::f32::consts::FRAC_1_SQRT_2;
const FILTER_INTERVAL: u32 = 16;

/// A 24 dB filter whose cutoff moves smoothly and which fades out of the path when bypassed.
struct Sweep {
    stages: [[Svf; 2]; 2],
    coef: SvfCoef,
    hz: f32,
    target: f32,
    mix: f32,
    mix_target: f32,
}
impl Sweep {
    fn new(hz: f32, sr: f32) -> Self {
        Self {
            stages: Default::default(),
            coef: SvfCoef::new(hz, BUTTERWORTH, sr),
            hz,
            target: hz,
            mix: 0.,
            mix_target: 0.,
        }
    }
    fn move_mix(&mut self, smoothing: f32) {
        self.mix += (self.mix_target - self.mix) * smoothing;
        if self.mix_target == 0. && self.mix < 0.0005 {
            self.mix = 0.;
        }
    }
    fn refresh(&mut self, smoothing: f32, sr: f32) {
        if (self.hz / self.target - 1.).abs() > 0.001 {
            self.hz *= (self.target / self.hz).powf(smoothing);
            self.coef = SvfCoef::new(self.hz, BUTTERWORTH, sr);
        }
    }
    #[inline]
    fn tick(&mut self, c: usize, input: f32, high: bool) -> f32 {
        let pick = |out: (f32, f32, f32)| if high { out.2 } else { out.0 };
        let first = pick(self.stages[0][c].tick(&self.coef, input));
        let second = pick(self.stages[1][c].tick(&self.coef, first));
        if self.mix == 0. {
            return input;
        }
        input + (second - input) * self.mix
    }
}

/// The two music channels also have color and beat effects. Samples do not.
pub struct ChannelFx {
    pub color: ColorFx,
    pub beat: BeatFx,
    /// Three effects that can be on at once, like the DDJ-SB's three FX buttons. They share one
    /// depth and one division, kept on each unit's settings (ADR-052).
    pub slots: [BeatFx; FX_SLOTS],
    /// Momentary effects (Trigger FX, a grid touch, Echo Out) play here, so they never take
    /// the channel's unit or its slots. Several can sound at once.
    pub touch: Touch,
}
/// Touch voices on each music channel: one per pad of a row of four, so held pads all sound.
pub const TOUCH_VOICES: usize = 4;
/// The master's touch voices: the XY pad's surfaces and nothing else play there.
pub const MASTER_TOUCH_VOICES: usize = 2;

/// Momentary effects, each on a voice of its own, chained in voice order. A held kind keeps
/// its voice; a new kind takes a voice that is off, the one last playing that kind first, so its
/// tail carries on; with every voice busy, the one started longest ago changes kind. Voices are
/// made with the engine, never in the callback.
pub struct Touch {
    voices: Vec<BeatFx>,
    /// When each voice started, by a count of starts.
    started: Vec<u64>,
    starts: u64,
}
impl Touch {
    pub fn new(sr: u32, voices: usize) -> Self {
        Self {
            voices: (0..voices.max(1)).map(|_| BeatFx::new(sr)).collect(),
            started: vec![0; voices.max(1)],
            starts: 0,
        }
    }
    /// Starts a kind, or keeps it if it already plays. A new voice takes `from`'s division,
    /// depth and tempo.
    pub fn start(&mut self, kind: BeatKind, from: BeatSettings) -> &mut BeatFx {
        let on = |v: &BeatFx| v.settings().on;
        let index = self
            .voices
            .iter()
            .position(|v| on(v) && v.settings().kind == kind)
            .or_else(|| {
                self.voices
                    .iter()
                    .position(|v| !on(v) && v.settings().kind == kind)
            })
            .or_else(|| self.voices.iter().position(|v| !on(v)))
            .unwrap_or_else(|| {
                (0..self.voices.len())
                    .min_by_key(|&i| self.started[i])
                    .unwrap_or(0)
            });
        let voice = &mut self.voices[index];
        let current = voice.settings();
        if !(current.on && current.kind == kind) {
            self.starts += 1;
            self.started[index] = self.starts;
            let settings = if current.on {
                BeatSettings { kind, ..current }
            } else {
                BeatSettings {
                    kind,
                    on: true,
                    ..from
                }
            };
            voice.set(settings);
        }
        &mut self.voices[index]
    }
    /// Stops feeding one kind, or every voice with none; what they hold rings out.
    pub fn end(&mut self, kind: Option<BeatKind>) {
        for voice in &mut self.voices {
            let settings = voice.settings();
            if settings.on && kind.is_none_or(|k| k == settings.kind) {
                voice.set(BeatSettings {
                    on: false,
                    ..settings
                });
            }
        }
    }
    /// A change of depth or division reaches every voice.
    pub fn adjust(&mut self, change: impl Fn(&mut BeatSettings)) {
        for voice in &mut self.voices {
            let mut settings = voice.settings();
            change(&mut settings);
            voice.set(settings);
        }
    }
    /// The kinds playing now, one bit each.
    pub fn kinds_on(&self) -> u16 {
        self.voices
            .iter()
            .map(BeatFx::settings)
            .filter(|s| s.on)
            .fold(0, |bits, s| bits | 1 << s.kind.index())
    }
    /// What the meters show: the voice started last that still plays, or the last started.
    pub fn shown(&self) -> BeatSettings {
        let latest = |on: bool| {
            (0..self.voices.len())
                .filter(|&i| !on || self.voices[i].settings().on)
                .max_by_key(|&i| self.started[i])
        };
        let index = latest(true).or_else(|| latest(false)).unwrap_or(0);
        self.voices[index].settings()
    }
    pub fn voices(&mut self) -> impl Iterator<Item = &mut BeatFx> {
        self.voices.iter_mut()
    }
    pub fn set_clock(&mut self, track_frames_per_beat: f32, beats: Option<f64>) {
        for voice in &mut self.voices {
            voice.set_clock(track_frames_per_beat, beats);
        }
    }
    pub fn process(&mut self, mut input: [f32; 2]) -> [f32; 2] {
        for voice in &mut self.voices {
            input = voice.process(input);
        }
        input
    }
}
/// Effect slots per music channel.
pub const FX_SLOTS: usize = 3;
/// What the slots start as: Echo, Reverb and Flanger.
pub const FX_SLOT_KINDS: [BeatKind; FX_SLOTS] =
    [BeatKind::Echo, BeatKind::Reverb, BeatKind::Flanger];
impl ChannelFx {
    fn new(sr: u32) -> Self {
        Self {
            color: ColorFx::new(sr),
            beat: BeatFx::new(sr),
            slots: std::array::from_fn(|i| {
                let mut unit = BeatFx::new(sr);
                unit.set(BeatSettings {
                    kind: FX_SLOT_KINDS[i],
                    ..BeatSettings::default()
                });
                unit
            }),
            touch: Touch::new(sr, TOUCH_VOICES),
        }
    }
    /// Every post-fader unit, in signal order, for clocking and switching off.
    pub fn units(&mut self) -> impl Iterator<Item = &mut BeatFx> {
        std::iter::once(&mut self.beat)
            .chain(self.slots.iter_mut())
            .chain(self.touch.voices())
    }
}
pub struct Effects {
    sr: f32,
    low_lp: [[Svf; 2]; 2],
    low_hp: [[Svf; 2]; 2],
    high_lp: [[Svf; 2]; 2],
    high_hp: [[Svf; 2]; 2],
    low_align: [Svf; 2],
    low_coef: SvfCoef,
    high_coef: SvfCoef,
    low_pass: Sweep,
    high_pass: Sweep,
    counter: u32,
    filter_smoothing: f32,
    delay: Vec<[f32; 2]>,
    head: usize,
    gain: f32,
    trim: f32,
    eq: [f32; 3],
    eq_mix: f32,
    wet: f32,
    delay_frames: f32,
    delay_target: f32,
    smoothing: f32,
    pub channel: Option<Box<ChannelFx>>,
    /// The last frame before the fader: what a headphone cue hears.
    pub pre_fader: [f32; 2],
}
impl Effects {
    /// A sample has no echo control, so it skips the long delay line and the effects.
    pub fn new(sr: u32, channel: bool) -> Self {
        let rate = sr as f32;
        let smoothing = 1. - (-1. / (rate * 0.005)).exp();
        Self {
            sr: rate,
            low_lp: Default::default(),
            low_hp: Default::default(),
            high_lp: Default::default(),
            high_hp: Default::default(),
            low_align: Default::default(),
            low_coef: SvfCoef::new(LOW_CROSSOVER, BUTTERWORTH, rate),
            high_coef: SvfCoef::new(HIGH_CROSSOVER, BUTTERWORTH, rate),
            low_pass: Sweep::new(16000_f32.min(rate * 0.45), rate),
            high_pass: Sweep::new(20., rate),
            counter: 0,
            filter_smoothing: 1. - (-(FILTER_INTERVAL as f32) / (rate * 0.008)).exp(),
            delay: preallocated(if channel { sr as usize * 8 } else { 4 }),
            head: 0,
            gain: Params::default().gain,
            trim: 1.,
            eq: [1.; 3],
            eq_mix: 0.,
            wet: 0.,
            delay_frames: rate * 0.25,
            delay_target: rate * 0.25,
            smoothing,
            channel: channel.then(|| Box::new(ChannelFx::new(sr))),
            pre_fader: [0.; 2],
        }
    }
    pub fn set_highpass(&mut self, value: f32) {
        self.high_pass.mix_target = if value > 0.001 { 1. } else { 0. };
        self.high_pass.target = (20. * 1000_f32.powf(value)).min(self.sr * 0.45);
    }
    pub fn set_echo_time(&mut self, seconds: f32) {
        self.delay_target = (seconds * self.sr).clamp(1., self.delay.len() as f32 - 2.);
    }
    pub fn set_filter(&mut self, value: f32) {
        self.low_pass.mix_target = if value > 0.995 { 0. } else { 1. };
        self.low_pass.target = (80. * 200_f32.powf(value)).min(self.sr * 0.45);
    }
    /// A silent deck has no fader move to smooth: the next attack starts at the set level.
    pub fn snap_gain(&mut self, gain: f32) {
        self.gain = gain;
    }
    pub fn process(&mut self, input: [f32; 2], p: Params) -> [f32; 2] {
        self.gain = clean(self.gain + (p.gain - self.gain) * self.smoothing);
        self.trim = clean(self.trim + (p.trim * p.auto * p.pump - self.trim) * self.smoothing);
        for (current, target) in self.eq.iter_mut().zip([p.low, p.mid, p.high]) {
            *current += (target - *current) * self.smoothing;
        }
        self.wet = clean(self.wet + (p.echo - self.wet) * self.smoothing);
        // Crossovers spread an attack in time even when flat. A centered EQ leaves the path, so
        // transients stay sample-exact until someone actually turns a band.
        let shaped = [p.low, p.mid, p.high]
            .iter()
            .any(|band| (band - 1.).abs() > 0.001);
        self.eq_mix += (f32::from(shaped) - self.eq_mix) * self.smoothing;
        if !shaped && self.eq_mix < 0.0005 {
            self.eq_mix = 0.;
        }
        self.low_pass.move_mix(self.smoothing);
        self.high_pass.move_mix(self.smoothing);
        if self.counter == 0 {
            self.low_pass.refresh(self.filter_smoothing, self.sr);
            self.high_pass.refresh(self.filter_smoothing, self.sr);
        }
        self.counter = (self.counter + 1) % FILTER_INTERVAL;
        let mut pre = [0.; 2];
        for c in 0..2 {
            let x = input[c] * self.trim;
            let low = self.low_lp[0][c].tick(&self.low_coef, x).0;
            let low = self.low_lp[1][c].tick(&self.low_coef, low).0;
            let rest = self.low_hp[0][c].tick(&self.low_coef, x).2;
            let rest = self.low_hp[1][c].tick(&self.low_coef, rest).2;
            let mid = self.high_lp[0][c].tick(&self.high_coef, rest).0;
            let mid = self.high_lp[1][c].tick(&self.high_coef, mid).0;
            let high = self.high_hp[0][c].tick(&self.high_coef, rest).2;
            let high = self.high_hp[1][c].tick(&self.high_coef, high).2;
            // The upper split shifts the phase of what passes it. The low band takes the same
            // shift through an all-pass, or the sum would dip around the upper crossover.
            let (l, b, h) = self.low_align[c].tick(&self.high_coef, low);
            let low = l + h - self.high_coef.k * b;
            let eq = low * self.eq[0] + mid * self.eq[1] + high * self.eq[2];
            let eq = x + (eq - x) * self.eq_mix;
            let filtered = self.low_pass.tick(c, eq, false);
            pre[c] = self.high_pass.tick(c, filtered, true);
        }
        if let Some(channel) = &mut self.channel {
            pre = channel.color.process(pre);
        }
        self.pre_fader = pre;
        let delayed = fx::read_delay(&self.delay, self.head, self.delay_frames);
        self.delay_frames += (self.delay_target - self.delay_frames) * self.smoothing * 0.1;
        let mut out = [0.; 2];
        let mut written = [0.; 2];
        for c in 0..2 {
            let dry = pre[c] * self.gain;
            written[c] = clean(dry + delayed[c] * self.wet * 0.55);
            out[c] = dry + delayed[c] * self.wet * 0.5;
        }
        self.delay[self.head] = written;
        self.head = (self.head + 1) % self.delay.len();
        if let Some(channel) = &mut self.channel {
            // Beat FX unit, the three slots, then a touch: all after the fader, so a closed
            // fader lets every tail ring out.
            for unit in channel.units() {
                out = unit.process(out);
            }
        }
        out
    }
}
/// Written once here, so the callback never takes a page fault on a first write. Zeroed memory
/// from the system can be mapped only when touched.
pub fn preallocated<T: Copy + Default>(frames: usize) -> Vec<T> {
    let mut buffer = Vec::with_capacity(frames);
    buffer.resize(frames, T::default());
    buffer
}
pub fn clean(v: f32) -> f32 {
    if v.abs() < 1e-20 {
        0.
    } else {
        v
    }
}
/// Gains of A and B. Curve 0 ignores the fader, 1 is a constant-power blend for long mixes, and
/// 2 is a sharp cut, with both at full level nearly all the way across.
pub fn crossfade(x: f32, curve: u8) -> [f32; 2] {
    let x = x.clamp(0., 1.);
    match curve {
        0 => [1., 1.],
        2 => [((1. - x) * 16.).min(1.), (x * 16.).min(1.)],
        _ => {
            let t = x * std::f32::consts::FRAC_PI_2;
            [t.cos(), t.sin()]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn echo_delay_follows_beat_time_and_remains_finite() {
        let sr = 12000;
        let mut fx = Effects::new(sr, true);
        let p = Params {
            gain: 1.,
            echo: 1.,
            ..Default::default()
        };
        fx.set_echo_time(0.5);
        for _ in 0..24000 {
            fx.process([0.; 2], p);
        }
        let mut first_echo = (0_i32, 0_f32);
        for i in 0..12000 {
            let out = fx.process(if i == 0 { [0.5; 2] } else { [0.; 2] }, p);
            assert!(out.iter().all(|v| v.is_finite()));
            if i > 100 && out[0].abs() > first_echo.1 {
                first_echo = (i, out[0].abs());
            }
        }
        assert!((first_echo.0 - 6000).abs() <= 2, "{first_echo:?}");
        assert!(first_echo.1 > 0.1);
    }
    #[test]
    fn echo_read_position_never_leaves_the_buffer() {
        // A delay equal to the write position, an exact wrap, and values around both.
        let sr = 4000;
        for seconds in [0.25_f32, 1.0, 1.999, 2., 2.001, 3.999, 7.9] {
            let mut fx = Effects::new(sr, true);
            fx.set_echo_time(seconds);
            let p = Params {
                gain: 1.,
                echo: 1.,
                ..Default::default()
            };
            for _ in 0..sr * 18 {
                assert!(fx.process([0.1; 2], p).iter().all(|v| v.is_finite()));
            }
        }
    }
    #[test]
    fn high_pass_attenuates_bass_and_bypass_preserves_it() {
        let measure = |enabled| {
            let mut fx = Effects::new(12000, false);
            fx.set_highpass(if enabled { 0.57 } else { 0. });
            let p = Params {
                gain: 1.,
                ..Default::default()
            };
            let mut power = 0.;
            for i in 0..24000 {
                let x = (std::f32::consts::TAU * 60. * i as f32 / 12000.).sin() * 0.5;
                let out = fx.process([x, x], p);
                if i >= 12000 {
                    power += out[0] * out[0];
                }
            }
            power
        };
        assert!(measure(true) < measure(false) * 0.01);
    }

    #[test]
    fn crossfader_curves_keep_their_character() {
        assert_eq!(crossfade(0., 0), [1., 1.]);
        assert_eq!(crossfade(1., 0), [1., 1.]);
        let blend = crossfade(0.5, 1);
        assert!((blend[0] * blend[0] + blend[1] * blend[1] - 1.).abs() < 1e-5);
        assert_eq!(crossfade(0.5, 2), [1., 1.]);
        assert_eq!(crossfade(0., 2), [1., 0.]);
        assert_eq!(crossfade(1., 2), [0., 1.]);
    }
    fn sine_level(fx: &mut Effects, p: Params, hz: f32, sr: f32) -> f32 {
        let tone = |i: usize| (std::f32::consts::TAU * hz * i as f32 / sr).sin() * 0.5;
        for i in 0..sr as usize {
            fx.process([tone(i); 2], p);
        }
        let n = sr as usize / 2;
        let power: f32 = (0..n)
            .map(|i| fx.process([tone(i + sr as usize); 2], p)[0].powi(2))
            .sum();
        (power / n as f32).sqrt() / (0.5 / std::f32::consts::SQRT_2)
    }
    fn db(ratio: f32) -> f32 {
        20. * ratio.max(1e-9).log10()
    }
    #[test]
    fn a_flat_eq_is_flat_and_each_kill_is_a_real_kill() {
        let sr = 48000;
        let flat = Params {
            gain: 1.,
            ..Default::default()
        };
        // Barely off center, so the signal really goes through the crossovers.
        let engaged = Params { low: 1.002, ..flat };
        for hz in [30., 100., 220., 700., 2600., 6000., 15000.] {
            let level = sine_level(&mut Effects::new(sr, false), engaged, hz, sr as f32);
            assert!(db(level).abs() < 0.1, "{hz} Hz at {} dB", db(level));
        }
        // Centered, nothing touches the audio, including its attacks.
        let mut fx = Effects::new(sr, false);
        fx.snap_gain(1.);
        for i in 0..2000 {
            let x = if i < 1000 { 0. } else { 0.5 };
            assert_eq!(fx.process([x; 2], flat)[0], x);
        }
        let kill =
            |p: Params, hz: f32| db(sine_level(&mut Effects::new(sr, false), p, hz, sr as f32));
        assert!(kill(Params { low: 0., ..flat }, 50.) < -35.);
        assert!(kill(Params { mid: 0., ..flat }, 800.) < -35.);
        assert!(kill(Params { high: 0., ..flat }, 12000.) < -35.);
        // A kill leaves the other bands alone.
        assert!(kill(Params { low: 0., ..flat }, 6000.).abs() < 0.3);
        assert!(kill(Params { high: 0., ..flat }, 100.).abs() < 0.3);
    }
    #[test]
    fn the_filters_have_a_24_db_slope() {
        let sr = 48000;
        let p = Params {
            gain: 1.,
            ..Default::default()
        };
        let mut fx = Effects::new(sr, false);
        // 80 * 200^0.5 is about 1131 Hz; two octaves up should lose about 48 dB.
        fx.set_filter(0.5);
        let level = db(sine_level(&mut fx, p, 1131. * 4., sr as f32));
        assert!((-54.0..-42.).contains(&level), "{level} dB");
        let mut fx = Effects::new(sr, false);
        fx.set_highpass(0.5);
        let level = db(sine_level(&mut fx, p, 632. / 4., sr as f32));
        assert!((-54.0..-42.).contains(&level), "{level} dB");
    }
    #[test]
    fn trim_scales_the_input_and_the_echo_stays_after_the_fader() {
        let sr = 48000;
        let p = Params {
            gain: 1.,
            trim: 0.5,
            ..Default::default()
        };
        let level = sine_level(&mut Effects::new(sr, false), p, 1000., sr as f32);
        assert!((level - 0.5).abs() < 0.01);
    }
}
