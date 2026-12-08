//! Sound Color FX and Beat FX. Every buffer exists before the first callback; `process` never
//! allocates and its work per frame is fixed. Effects that ring on (delay, reverb, dub echo)
//! keep their tails when they stop being fed.
use crate::dsp::{clean, preallocated, Svf, SvfCoef};

const BUTTERWORTH: f32 = std::f32::consts::FRAC_1_SQRT_2;
const COEF_INTERVAL: u32 = 16;
const MAX_ECHO_SECONDS: f32 = 8.;
/// Fade around the seam of a repeated slice.
const ROLL_SEAM_SECONDS: f32 = 0.002;

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
fn sweep(from: f32, to: f32, t: f32) -> f32 {
    from * (to / from).powf(t)
}

struct Comb {
    buffer: Vec<f32>,
    head: usize,
    store: f32,
}
impl Comb {
    fn new(frames: usize) -> Self {
        Self {
            buffer: preallocated(frames.max(1)),
            head: 0,
            store: 0.,
        }
    }
    #[inline]
    fn tick(&mut self, input: f32, room: f32, damp: f32) -> f32 {
        let out = self.buffer[self.head];
        self.store = clean(out * (1. - damp) + self.store * damp);
        self.buffer[self.head] = clean(input + self.store * room);
        self.head = (self.head + 1) % self.buffer.len();
        out
    }
}
struct Allpass {
    buffer: Vec<f32>,
    head: usize,
}
impl Allpass {
    fn new(frames: usize) -> Self {
        Self {
            buffer: preallocated(frames.max(1)),
            head: 0,
        }
    }
    #[inline]
    fn tick(&mut self, input: f32) -> f32 {
        let stored = self.buffer[self.head];
        self.buffer[self.head] = clean(input + stored * 0.5);
        self.head = (self.head + 1) % self.buffer.len();
        stored - input
    }
}
/// Schroeder-Moorer reverb with the delay lengths published with Freeverb, scaled to the rate.
struct Reverb {
    combs: [Vec<Comb>; 2],
    allpasses: [Vec<Allpass>; 2],
}
impl Reverb {
    fn new(sr: u32) -> Self {
        let scale = sr as f32 / 44100.;
        let frames = |tuning: usize, spread: usize| ((tuning + spread) as f32 * scale) as usize;
        let side = |spread: usize| -> (Vec<Comb>, Vec<Allpass>) {
            (
                [1116, 1188, 1277, 1356, 1422, 1491, 1557, 1617]
                    .map(|tuning| Comb::new(frames(tuning, spread)))
                    .into(),
                [556, 441, 341, 225]
                    .map(|tuning| Allpass::new(frames(tuning, spread)))
                    .into(),
            )
        };
        let (left_combs, left_passes) = side(0);
        let (right_combs, right_passes) = side(23);
        Self {
            combs: [left_combs, right_combs],
            allpasses: [left_passes, right_passes],
        }
    }
    /// Size is fixed, so this bounded clear can run on a selection in the callback.
    fn clear(&mut self) {
        for comb in self.combs.iter_mut().flatten() {
            comb.buffer.fill(0.);
            comb.store = 0.;
        }
        for pass in self.allpasses.iter_mut().flatten() {
            pass.buffer.fill(0.);
        }
    }
    fn tick(&mut self, input: [f32; 2], room: f32, damp: f32) -> [f32; 2] {
        let fed = (input[0] + input[1]) * 0.015;
        let mut out = [0.; 2];
        for (c, value) in out.iter_mut().enumerate() {
            let mut sum = 0.;
            for comb in &mut self.combs[c] {
                sum += comb.tick(fed, room, damp);
            }
            for pass in &mut self.allpasses[c] {
                sum = pass.tick(sum);
            }
            *value = sum * 3.;
        }
        out
    }
}

/// Reads a stereo delay line behind `head`, between two frames.
#[inline]
pub fn read_delay(buffer: &[[f32; 2]], head: usize, frames: f32) -> [f32; 2] {
    let len = buffer.len();
    let at = (head as f32 - frames).rem_euclid(len as f32);
    // A tiny negative position rounds up to exactly the buffer length in f32.
    let index = at as usize % len;
    let next = (index + 1) % len;
    let frac = at.fract();
    [
        buffer[index][0] + (buffer[next][0] - buffer[index][0]) * frac,
        buffer[index][1] + (buffer[next][1] - buffer[index][1]) * frac,
    ]
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum ColorKind {
    #[default]
    Off,
    Space,
    DubEcho,
    Sweep,
    Noise,
    Crush,
    Filter,
}
impl ColorKind {
    pub const COUNT: u8 = 7;
    pub fn from_index(index: u8) -> Self {
        match index {
            1 => Self::Space,
            2 => Self::DubEcho,
            3 => Self::Sweep,
            4 => Self::Noise,
            5 => Self::Crush,
            6 => Self::Filter,
            _ => Self::Off,
        }
    }
    pub fn index(self) -> u8 {
        self as u8
    }
}
/// One channel's color effect. The knob is bipolar and does nothing at its center.
pub struct ColorFx {
    sr: f32,
    kind: ColorKind,
    next: ColorKind,
    switch: f32,
    amount: f32,
    amount_target: f32,
    param: f32,
    param_target: f32,
    smoothing: f32,
    frames_per_beat: f32,
    counter: u32,
    /// Which side of center the knob was last on: a tail keeps its color back at center.
    low_side: bool,
    coef: SvfCoef,
    coef_second: SvfCoef,
    filters: [[Svf; 2]; 2],
    rng: u32,
    hold: [f32; 2],
    hold_left: u32,
    envelope: f32,
    gate: f32,
    delay: Vec<[f32; 2]>,
    head: usize,
    delay_frames: f32,
    reverb: Reverb,
}
impl ColorFx {
    pub fn new(sr: u32) -> Self {
        let rate = sr as f32;
        Self {
            sr: rate,
            kind: ColorKind::Off,
            next: ColorKind::Off,
            switch: 1.,
            amount: 0.,
            amount_target: 0.,
            param: 0.5,
            param_target: 0.5,
            smoothing: 1. - (-1. / (rate * 0.005)).exp(),
            frames_per_beat: rate * 0.5,
            counter: 0,
            low_side: true,
            coef: SvfCoef::new(1000., BUTTERWORTH, rate),
            coef_second: SvfCoef::new(1000., BUTTERWORTH, rate),
            filters: Default::default(),
            rng: 0x9E37_79B9,
            hold: [0.; 2],
            hold_left: 0,
            envelope: 0.,
            gate: 1.,
            delay: preallocated((rate * 4.) as usize),
            head: 0,
            delay_frames: rate * 0.25,
            reverb: Reverb::new(sr),
        }
    }
    pub fn set_kind(&mut self, kind: ColorKind) {
        self.next = kind;
    }
    pub fn set_amount(&mut self, amount: f32) {
        self.amount_target = amount;
    }
    pub fn set_param(&mut self, param: f32) {
        self.param_target = param;
    }
    pub fn set_tempo(&mut self, frames_per_beat: f32) {
        self.frames_per_beat = frames_per_beat;
    }
    pub fn selected(&self) -> ColorKind {
        self.next
    }
    pub fn knob(&self) -> f32 {
        self.amount_target
    }
    pub fn parameter(&self) -> f32 {
        self.param_target
    }
    fn noise(&mut self) -> f32 {
        // xorshift: no allocation, no lock, and no need for anything better in an effect.
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        self.rng as f32 / u32::MAX as f32 * 2. - 1.
    }
    fn refresh(&mut self) {
        let depth = self.amount.abs();
        let q = 0.7 + self.param * 5.;
        let cut = |from: f32, to: f32| sweep(from, to, depth);
        let (first, second) = match self.kind {
            ColorKind::Filter if self.low_side => {
                let hz = cut(18000., 60.);
                (
                    SvfCoef::new(hz, q, self.sr),
                    SvfCoef::new(hz, BUTTERWORTH, self.sr),
                )
            }
            ColorKind::Filter => {
                let hz = cut(30., 10000.);
                (
                    SvfCoef::new(hz, q, self.sr),
                    SvfCoef::new(hz, BUTTERWORTH, self.sr),
                )
            }
            ColorKind::Sweep if self.low_side => {
                let hz = cut(18000., 800.);
                (
                    SvfCoef::new(hz, BUTTERWORTH, self.sr),
                    SvfCoef::new(hz, BUTTERWORTH, self.sr),
                )
            }
            ColorKind::Sweep => {
                let hz = cut(300., 6000.);
                let narrow = 1. + 6. * depth;
                (
                    SvfCoef::new(hz, narrow, self.sr),
                    SvfCoef::new(hz, narrow, self.sr),
                )
            }
            ColorKind::Crush | ColorKind::Noise if self.low_side => {
                let hz = cut(18000., 1000.);
                (
                    SvfCoef::new(hz, BUTTERWORTH, self.sr),
                    SvfCoef::new(hz, BUTTERWORTH, self.sr),
                )
            }
            ColorKind::Crush | ColorKind::Noise => {
                let hz = cut(40., 6000.);
                (
                    SvfCoef::new(hz, BUTTERWORTH, self.sr),
                    SvfCoef::new(hz, BUTTERWORTH, self.sr),
                )
            }
            _ if self.low_side => {
                let hz = cut(9000., 700.);
                (
                    SvfCoef::new(hz, BUTTERWORTH, self.sr),
                    SvfCoef::new(hz, BUTTERWORTH, self.sr),
                )
            }
            _ => {
                let hz = cut(80., 2500.);
                (
                    SvfCoef::new(hz, BUTTERWORTH, self.sr),
                    SvfCoef::new(hz, BUTTERWORTH, self.sr),
                )
            }
        };
        self.coef = first;
        self.coef_second = second;
    }
    #[inline]
    fn filtered(&mut self, c: usize, input: f32) -> f32 {
        // The narrowing side of Sweep is a band-pass, scaled so its peak stays at unity.
        let band = self.kind == ColorKind::Sweep && !self.low_side;
        let (coef, second) = (self.coef, self.coef_second);
        let pick = |(low, mid, high): (f32, f32, f32), k: f32| {
            if band {
                mid * k
            } else if self.low_side {
                low
            } else {
                high
            }
        };
        let first = pick(self.filters[0][c].tick(&coef, input), coef.k);
        pick(self.filters[1][c].tick(&second, first), second.k)
    }
    pub fn process(&mut self, input: [f32; 2]) -> [f32; 2] {
        if self.kind != self.next {
            self.switch -= self.switch * self.smoothing;
            if self.switch < 0.001 {
                self.kind = self.next;
                self.filters = Default::default();
                if self.kind == ColorKind::Space {
                    self.reverb.clear();
                }
            }
        } else {
            self.switch += (1. - self.switch) * self.smoothing;
        }
        self.amount += (self.amount_target - self.amount) * self.smoothing;
        self.param += (self.param_target - self.param) * self.smoothing;
        let depth = self.amount.abs();
        if depth > 0.02 {
            self.low_side = self.amount < 0.;
        }
        // A short ramp past center instead of a jump where the effect begins.
        let engage = ((depth - 0.01) / 0.04).clamp(0., 1.) * self.switch;
        if self.counter == 0 {
            self.refresh();
        }
        self.counter = (self.counter + 1) % COEF_INTERVAL;
        // The dub echo's line always runs, so a tail decays even once the effect is left.
        let delay_target = (self.frames_per_beat * 0.75).clamp(1., self.delay.len() as f32 - 2.);
        self.delay_frames += (delay_target - self.delay_frames) * self.smoothing * 0.1;
        let delayed = read_delay(&self.delay, self.head, self.delay_frames);
        let dub = self.kind == ColorKind::DubEcho;
        let feedback = if dub { 0.45 + 0.45 * self.param } else { 0. };
        let mut out = input;
        let mut written = [0.; 2];
        for c in 0..2 {
            let wet = if dub {
                self.filtered(c, delayed[c])
            } else {
                delayed[c]
            };
            let send = if dub { input[c] * depth } else { 0. };
            let fed = send + wet * feedback;
            // Keeps a long feedback from running away, unlike a clamp, without a hard edge.
            written[c] = clean(fed / (1. + 0.25 * fed.abs()));
            if dub {
                out[c] = input[c] + wet * self.switch;
            }
        }
        self.delay[self.head] = written;
        self.head = (self.head + 1) % self.delay.len();
        match self.kind {
            ColorKind::Off | ColorKind::DubEcho => {}
            ColorKind::Space => {
                let room = 0.7 + 0.28 * self.param;
                let wet = self.reverb.tick(input.map(|v| v * depth), room, 0.3);
                for c in 0..2 {
                    out[c] = input[c] + self.filtered(c, wet[c]) * self.switch;
                }
            }
            ColorKind::Filter => {
                for c in 0..2 {
                    let wet = self.filtered(c, input[c]);
                    out[c] = mix(input[c], wet, engage);
                }
            }
            ColorKind::Sweep => {
                if self.low_side {
                    // Everything under a threshold that rises with the knob is cut.
                    let level = input[0].abs().max(input[1].abs());
                    let attack = 1. - (-1. / (self.sr * 0.001)).exp();
                    let release = 1. - (-1. / (self.sr * 0.05)).exp();
                    let rate = if level > self.envelope {
                        attack
                    } else {
                        release
                    };
                    self.envelope = clean(self.envelope + (level - self.envelope) * rate);
                    let open = self.envelope > depth * depth * 0.5;
                    self.gate += (f32::from(open) - self.gate) * attack;
                    for c in 0..2 {
                        let wet = self.filtered(c, input[c]) * self.gate;
                        out[c] = mix(input[c], wet, engage);
                    }
                } else {
                    for c in 0..2 {
                        let wet = self.filtered(c, input[c]);
                        out[c] = mix(input[c], wet, engage);
                    }
                }
            }
            ColorKind::Noise => {
                let level = depth * (0.04 + 0.2 * self.param);
                let noise = [self.noise(), self.noise()];
                for c in 0..2 {
                    let wet = self.filtered(c, noise[c]) * level;
                    out[c] = input[c] + wet * engage;
                }
            }
            ColorKind::Crush => {
                if self.hold_left == 0 {
                    self.hold = input;
                    self.hold_left = (depth * depth * 24. * (0.5 + self.param)) as u32;
                } else {
                    self.hold_left -= 1;
                }
                let levels = 2_f32.powf(15. - 12. * depth);
                for c in 0..2 {
                    let crushed = (self.hold[c] * levels).round() / levels;
                    let wet = self.filtered(c, crushed);
                    out[c] = mix(input[c], wet, engage);
                }
            }
        }
        out
    }
}

/// Divisions a Beat FX unit steps through. On Pitch the same steps choose an interval, so one
/// control serves both, and the interface shows semitones there.
pub const BEAT_DIVISIONS: [f64; 11] = [0.0625, 0.125, 0.25, 0.5, 0.75, 1., 2., 4., 8., 16., 32.];
pub const PITCH_STEPS: [f32; 11] = [-12., -7., -5., -3., -2., -1., 1., 2., 5., 7., 12.];
fn pitch_ratio(beats: f32) -> f32 {
    let index = BEAT_DIVISIONS
        .iter()
        .position(|division| *division as f32 == beats)
        .unwrap_or(6);
    2_f32.powf(PITCH_STEPS[index] / 12.)
}
const GRAIN_SECONDS: f32 = 0.06;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum BeatKind {
    Delay,
    #[default]
    Echo,
    PingPong,
    Reverb,
    Flanger,
    Phaser,
    Filter,
    Trans,
    Roll,
    SlipRoll,
    Pitch,
    Spiral,
    Helix,
    VinylBrake,
    /// A slice struck again on each division, with air between hits and a fresh slice now and then.
    Stutter,
    /// The last moments cut up and played back out of order, some of them backward.
    Recycler,
}
impl BeatKind {
    pub const COUNT: u8 = 16;
    pub fn from_index(index: u8) -> Self {
        match index {
            0 => Self::Delay,
            2 => Self::PingPong,
            3 => Self::Reverb,
            4 => Self::Flanger,
            5 => Self::Phaser,
            6 => Self::Filter,
            7 => Self::Trans,
            8 => Self::Roll,
            9 => Self::SlipRoll,
            10 => Self::Pitch,
            11 => Self::Spiral,
            12 => Self::Helix,
            13 => Self::VinylBrake,
            14 => Self::Stutter,
            15 => Self::Recycler,
            _ => Self::Echo,
        }
    }
    pub fn index(self) -> u8 {
        self as u8
    }
    fn delays(self) -> bool {
        matches!(
            self,
            Self::Delay | Self::Echo | Self::PingPong | Self::Spiral | Self::Helix
        )
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BeatSettings {
    pub kind: BeatKind,
    pub on: bool,
    pub beats: f32,
    pub depth: f32,
    /// A tapped tempo. Zero follows the track.
    pub bpm: f32,
}
impl Default for BeatSettings {
    fn default() -> Self {
        Self {
            kind: BeatKind::Echo,
            on: false,
            beats: 1.,
            depth: 0.5,
            bpm: 0.,
        }
    }
}
/// A Stutter strikes this many hits per division, each the length of one hit, and takes a new
/// slice at each division, so it follows the track instead of freezing it. Hitting faster than the
/// division is what keeps it apart from Trans, which only opens and closes the track.
const STUTTER_HITS: i64 = 4;
/// Part of each division a Stutter hit sounds.
const STUTTER_OPEN: f32 = 0.7;
/// How far back a Recycler reaches, in slices.
const RECYCLER_SLICES: usize = 16;
/// A Recycler's slice is this part of the division, short enough to be heard as cut up.
const RECYCLER_SLICE: f32 = 0.5;
/// One Beat FX unit. A channel and the master each own one, so they can differ.
pub struct BeatFx {
    sr: f32,
    settings: BeatSettings,
    kind: BeatKind,
    switch: f32,
    smoothing: f32,
    frames_per_beat: f32,
    phase: f64,
    send: f32,
    wet: f32,
    amount: f32,
    counter: u32,
    delay: Vec<[f32; 2]>,
    head: usize,
    delay_frames: f32,
    damping: [Svf; 2],
    damping_coef: SvfCoef,
    reverb: Reverb,
    flanger: Vec<[f32; 2]>,
    flanger_head: usize,
    flanger_frames: f32,
    stages: [[f32; 6]; 2],
    phaser_feedback: [f32; 2],
    phaser_a: f32,
    filter: [Svf; 2],
    filter_coef: SvfCoef,
    gate: f32,
    gate_rate: f32,
    /// Held audio for Roll, Slip Roll, Stutter, Vinyl Brake and Recycler, which never sound
    /// together on one unit.
    roll: Vec<[f32; 2]>,
    rolling: bool,
    roll_filled: usize,
    roll_length: usize,
    roll_read: usize,
    roll_seam: f32,
    /// A Slip Roll takes a new slice when its division changes.
    roll_beats: f32,
    stutter_index: i64,
    recycle_head: usize,
    recycle_filled: usize,
    recycle_index: i64,
    recycle_start: usize,
    recycle_length: usize,
    recycle_read: usize,
    recycle_backward: bool,
    recycle_slow: bool,
    recycle_playing: bool,
    noise: u32,
    grains: Vec<[f32; 2]>,
    grain_head: usize,
    grain_phase: f32,
    grain_frames: f32,
    pitch: f32,
    diffusers: [[Allpass; 2]; 2],
    helix_left: u32,
    was_on: bool,
    /// Vinyl Brake: how fast its read head still moves, and how far it has fallen behind.
    brake_speed: f32,
    brake_lag: f32,
    brake_head: usize,
    /// The largest value last written to the echo line.
    fed: f32,
    /// Frames in a row the unit was off and changed nothing. After a whole echo line of them it
    /// holds nothing that could still sound, and it sleeps until a setting wakes it.
    quiet: usize,
    sleeping: bool,
}
/// Below this a unit's effect on the audio counts as none: about −140 dBFS.
const SILENT: f32 = 1e-7;
impl BeatFx {
    pub fn new(sr: u32) -> Self {
        let rate = sr as f32;
        let frames = (rate * MAX_ECHO_SECONDS) as usize;
        Self {
            sr: rate,
            settings: BeatSettings::default(),
            kind: BeatKind::default(),
            switch: 1.,
            smoothing: 1. - (-1. / (rate * 0.005)).exp(),
            frames_per_beat: rate * 0.5,
            phase: 0.,
            send: 0.,
            wet: 0.5,
            amount: 0.,
            counter: 0,
            delay: preallocated(frames),
            head: 0,
            delay_frames: rate * 0.5,
            damping: Default::default(),
            damping_coef: SvfCoef::new(5000., BUTTERWORTH, rate),
            reverb: Reverb::new(sr),
            flanger: preallocated((rate * 0.02) as usize + 2),
            flanger_head: 0,
            flanger_frames: rate * 0.003,
            stages: [[0.; 6]; 2],
            phaser_feedback: [0.; 2],
            phaser_a: 0.,
            filter: Default::default(),
            filter_coef: SvfCoef::new(1000., 1.5, rate),
            gate: 1.,
            gate_rate: 1. - (-1. / (rate * 0.002)).exp(),
            roll: preallocated(frames),
            rolling: false,
            roll_filled: 0,
            roll_length: 1,
            roll_read: 0,
            roll_seam: (rate * ROLL_SEAM_SECONDS).max(1.),
            roll_beats: 0.,
            stutter_index: i64::MIN,
            recycle_head: 0,
            recycle_filled: 0,
            recycle_index: i64::MIN,
            recycle_start: 0,
            recycle_length: 1,
            recycle_read: 0,
            recycle_backward: false,
            recycle_slow: false,
            recycle_playing: false,
            noise: 0x9e37_79b9,
            grains: preallocated((rate * GRAIN_SECONDS * 2.) as usize + 4),
            grain_head: 0,
            grain_phase: 0.,
            grain_frames: rate * GRAIN_SECONDS,
            pitch: 1.,
            diffusers: std::array::from_fn(|c| {
                [
                    Allpass::new(((347 + c * 23) as f32 * rate / 44100.) as usize),
                    Allpass::new(((113 + c * 11) as f32 * rate / 44100.) as usize),
                ]
            }),
            helix_left: 0,
            was_on: false,
            brake_speed: 1.,
            brake_lag: 0.,
            brake_head: 0,
            fed: 0.,
            quiet: 0,
            sleeping: false,
        }
    }
    pub fn settings(&self) -> BeatSettings {
        self.settings
    }
    pub fn set(&mut self, settings: BeatSettings) {
        self.settings = settings;
    }
    /// Called per block with the deck's tempo and, on a grid, its position in beats. That keeps
    /// gates and sweeps on the music; without a grid they run freely at the stand-in tempo.
    pub fn set_clock(&mut self, track_frames_per_beat: f32, beats: Option<f64>) {
        self.frames_per_beat = if self.settings.bpm > 0. {
            60. / self.settings.bpm * self.sr
        } else {
            track_frames_per_beat
        };
        if let Some(beats) = beats {
            self.phase = beats;
        }
    }
    fn lfo(&self) -> f32 {
        let cycle = (self.phase / self.settings.beats as f64).rem_euclid(1.) as f32;
        0.5 - 0.5 * (std::f32::consts::TAU * cycle).cos()
    }
    fn refresh(&mut self) {
        let lfo = self.lfo();
        match self.kind {
            BeatKind::Filter => {
                self.filter_coef = SvfCoef::new(sweep(250., 12000., lfo), 1.5, self.sr);
            }
            BeatKind::Phaser => {
                let t = (std::f32::consts::PI * sweep(200., 3000., lfo) / self.sr).tan();
                self.phaser_a = (t - 1.) / (t + 1.);
            }
            BeatKind::Pitch => self.pitch = pitch_ratio(self.settings.beats),
            _ => {}
        }
    }
    /// Whether the unit is asleep: off, silent for a whole echo line, and costing nothing.
    pub fn idle(&self) -> bool {
        self.sleeping
    }
    pub fn process(&mut self, input: [f32; 2]) -> [f32; 2] {
        // Recycler and Vinyl Brake keep recording while off, so they never sleep.
        let rests = !self.settings.on
            && self.settings.kind == self.kind
            && !matches!(self.kind, BeatKind::Recycler | BeatKind::VinylBrake);
        if self.sleeping && rests {
            return input;
        }
        if self.sleeping {
            self.wake();
        }
        let out = self.run(input);
        let still = rests
            && self.send < 1e-6
            && self.amount < 1e-6
            && self.fed < SILENT
            && (out[0] - input[0]).abs() < SILENT
            && (out[1] - input[1]).abs() < SILENT;
        self.quiet = if still { self.quiet + 1 } else { 0 };
        if self.quiet >= self.delay.len() {
            self.sleeping = true;
            self.quiet = 0;
        }
        out
    }
    /// What the short buffers held is seconds old after a sleep: clear it rather than play it.
    /// Bounded: about 7,000 frames at 48 kHz, once per wake.
    fn wake(&mut self) {
        self.sleeping = false;
        self.flanger.fill([0.; 2]);
        self.grains.fill([0.; 2]);
        self.stages = [[0.; 6]; 2];
        self.phaser_feedback = [0.; 2];
        self.filter = Default::default();
        self.damping = Default::default();
        self.send = 0.;
        self.amount = 0.;
    }
    fn run(&mut self, input: [f32; 2]) -> [f32; 2] {
        let target = self.settings.kind;
        if self.kind != target {
            self.switch -= self.switch * self.smoothing;
            if self.switch < 0.001 {
                self.kind = target;
                self.rolling = false;
                self.roll_filled = 0;
                self.recycle_filled = 0;
                self.recycle_playing = false;
                self.brake_speed = 1.;
                self.brake_lag = 0.;
                if self.kind == BeatKind::Reverb {
                    self.reverb.clear();
                }
            }
        } else {
            self.switch += (1. - self.switch) * self.smoothing;
        }
        let on = self.settings.on && self.kind == target;
        if on && !self.was_on && self.kind == BeatKind::Helix {
            // Helix feeds on one cycle, then keeps turning what it took.
            self.helix_left = (self.settings.beats * self.frames_per_beat) as u32;
        }
        if on && !self.was_on && self.kind == BeatKind::VinylBrake {
            self.brake_speed = 1.;
            self.brake_lag = 0.;
        }
        self.was_on = on;
        let depth = self.settings.depth;
        self.send += (f32::from(on) - self.send) * self.smoothing;
        self.wet += (depth - self.wet) * self.smoothing;
        let inline_target = if on { depth } else { 0. };
        self.amount += (inline_target - self.amount) * self.smoothing;
        self.phase += 1. / self.frames_per_beat.max(1.) as f64;
        if self.counter == 0 {
            self.refresh();
        }
        self.counter = (self.counter + 1) % COEF_INTERVAL;
        let cycle = self.settings.beats * self.frames_per_beat;
        // The echo line always runs, so a tail decays even once another effect is selected.
        let target_frames = cycle.clamp(1., self.delay.len() as f32 - 2.);
        self.delay_frames += (target_frames - self.delay_frames) * self.smoothing * 0.1;
        let delayed = read_delay(&self.delay, self.head, self.delay_frames);
        let feedback = match self.kind {
            BeatKind::Delay => 0.25,
            BeatKind::Echo => 0.62,
            BeatKind::PingPong => 0.6,
            BeatKind::Spiral => 0.78,
            BeatKind::Helix if on => 0.96,
            BeatKind::Helix => 0.7,
            _ => 0.,
        };
        let send = match self.kind {
            BeatKind::Helix => {
                let feeding = self.helix_left > 0;
                self.helix_left = self.helix_left.saturating_sub(1);
                if feeding {
                    self.send
                } else {
                    0.
                }
            }
            kind if kind.delays() => self.send,
            _ => 0.,
        };
        let mut written = [0.; 2];
        if self.kind == BeatKind::PingPong {
            let fed = (input[0] + input[1]) * 0.5 * send;
            written[0] = clean(fed + delayed[1] * feedback);
            written[1] = clean(delayed[0] * feedback);
        } else {
            for (c, value) in written.iter_mut().enumerate() {
                let (mut damped, _, _) = self.damping[c].tick(&self.damping_coef, delayed[c]);
                if self.kind == BeatKind::Spiral {
                    // Each repeat smears further, so it dissolves instead of just fading.
                    for diffuser in &mut self.diffusers[c] {
                        damped = diffuser.tick(damped);
                    }
                }
                let fed = input[c] * send + damped * feedback;
                // Long feedback on a short division would otherwise pile up well past full scale.
                *value = clean(if matches!(self.kind, BeatKind::Spiral | BeatKind::Helix) {
                    fed / (1. + 0.35 * fed.abs())
                } else {
                    fed
                });
            }
        }
        self.delay[self.head] = written;
        self.fed = written[0].abs().max(written[1].abs());
        self.head = (self.head + 1) % self.delay.len();
        let inline = self.amount * self.switch;
        match self.kind {
            BeatKind::Delay | BeatKind::Echo | BeatKind::PingPong | BeatKind::Spiral => {
                let wet = self.wet * self.switch;
                [input[0] + delayed[0] * wet, input[1] + delayed[1] * wet]
            }
            BeatKind::VinylBrake => {
                // The audio keeps being written while a slowing head falls behind it.
                let len = self.roll.len();
                self.roll[self.brake_head] = input;
                let read = read_delay(&self.roll, self.brake_head, self.brake_lag);
                self.brake_head = (self.brake_head + 1) % len;
                if on {
                    self.brake_speed = (self.brake_speed - 1. / cycle.max(1.)).max(0.);
                    self.brake_lag = (self.brake_lag + 1. - self.brake_speed).min(len as f32 - 2.);
                }
                let level = (self.brake_speed * 8.).min(1.);
                [
                    mix(input[0], read[0] * level, inline),
                    mix(input[1], read[1] * level, inline),
                ]
            }
            BeatKind::Helix => {
                let wet = self.wet * self.switch;
                let turn = self.lfo();
                [
                    input[0] + delayed[0] * wet * (1. - 0.7 * turn),
                    input[1] + delayed[1] * wet * (0.3 + 0.7 * turn),
                ]
            }
            BeatKind::Pitch => {
                // Two read heads half a grain apart, each silent when it wraps.
                let window = self.grain_frames;
                self.grain_phase = (self.grain_phase + (1. - self.pitch) / window).rem_euclid(1.);
                let other = (self.grain_phase + 0.5).rem_euclid(1.);
                let near = read_delay(
                    &self.grains,
                    self.grain_head,
                    self.grain_phase * window + 1.,
                );
                let far = read_delay(
                    &self.grains,
                    self.grain_head % self.grains.len(),
                    other * window + 1.,
                );
                let shape = (std::f32::consts::PI * self.grain_phase).sin().powi(2);
                self.grains[self.grain_head] = input;
                self.grain_head = (self.grain_head + 1) % self.grains.len();
                [
                    mix(input[0], near[0] * shape + far[0] * (1. - shape), inline),
                    mix(input[1], near[1] * shape + far[1] * (1. - shape), inline),
                ]
            }
            BeatKind::Reverb => {
                // Longer divisions make a longer tail, which is what TIME means here.
                let room = (0.72 + 0.06 * self.settings.beats.log2().clamp(-2., 4.)).min(0.97);
                let tail = self
                    .reverb
                    .tick(input.map(|value| value * self.send), room, 0.25);
                let wet = self.wet * self.switch;
                [input[0] + tail[0] * wet, input[1] + tail[1] * wet]
            }
            BeatKind::Flanger => {
                let target = self.sr * (0.0008 + 0.006 * self.lfo());
                self.flanger_frames += (target - self.flanger_frames) * self.smoothing;
                let read = read_delay(&self.flanger, self.flanger_head, self.flanger_frames);
                let mut out = input;
                let mut written = [0.; 2];
                for c in 0..2 {
                    written[c] = clean(input[c] + read[c] * 0.55);
                    let wet = (input[c] + read[c]) * 0.6;
                    out[c] = mix(input[c], wet, inline);
                }
                self.flanger[self.flanger_head] = written;
                self.flanger_head = (self.flanger_head + 1) % self.flanger.len();
                out
            }
            BeatKind::Phaser => {
                let a = self.phaser_a;
                let mut out = input;
                for c in 0..2 {
                    let mut x = input[c] + self.phaser_feedback[c] * 0.45;
                    for stage in &mut self.stages[c] {
                        let y = a * x + *stage;
                        *stage = clean(x - a * y);
                        x = y;
                    }
                    self.phaser_feedback[c] = clean(x);
                    let wet = (input[c] + x) * 0.6;
                    out[c] = mix(input[c], wet, inline);
                }
                out
            }
            BeatKind::Filter => {
                let mut out = input;
                for c in 0..2 {
                    let (low, _, _) = self.filter[c].tick(&self.filter_coef, input[c]);
                    out[c] = mix(input[c], low, inline);
                }
                out
            }
            BeatKind::Trans => {
                let cycle = (self.phase / self.settings.beats as f64).rem_euclid(1.);
                let open = if cycle < 0.5 { 1. } else { 0. };
                self.gate += (open - self.gate) * self.gate_rate;
                let wet = self.gate * inline + (1. - inline);
                [input[0] * wet, input[1] * wet]
            }
            BeatKind::Stutter => {
                let hits = STUTTER_HITS as f32;
                let cycle = cycle / hits;
                let length = (cycle as usize).clamp(2, self.roll.len());
                let index =
                    (self.phase * STUTTER_HITS as f64 / self.settings.beats as f64).floor() as i64;
                if !on {
                    self.rolling = false;
                } else if !self.rolling || index != self.stutter_index {
                    if !self.rolling || index.rem_euclid(STUTTER_HITS) == 0 {
                        self.roll_filled = 0;
                        self.roll_length = length;
                    }
                    self.rolling = true;
                    self.stutter_index = index;
                    self.roll_read = 0;
                }
                if self.rolling && self.roll_filled < self.roll_length {
                    self.roll[self.roll_filled] = input;
                    self.roll_filled += 1;
                }
                let mut held = [0.; 2];
                if self.rolling && self.roll_read < self.roll_filled {
                    let open = cycle * STUTTER_OPEN - self.roll_read as f32;
                    let seam = (open / self.roll_seam)
                        .min((self.roll_read as f32 + 1.) / self.roll_seam)
                        .clamp(0., 1.);
                    let sample = self.roll[self.roll_read];
                    held = [sample[0] * seam, sample[1] * seam];
                }
                if self.rolling {
                    self.roll_read += 1;
                }
                [
                    mix(input[0], held[0], inline),
                    mix(input[1], held[1], inline),
                ]
            }
            BeatKind::Recycler => {
                // Recording starts when it is chosen, so there is history once it comes on. It
                // records into the roll line: a unit plays one kind at a time, and a change of
                // kind empties both.
                let size = self.roll.len();
                self.roll[self.recycle_head] = input;
                self.recycle_head = (self.recycle_head + 1) % size;
                self.recycle_filled = (self.recycle_filled + 1).min(size);
                let length = ((cycle * RECYCLER_SLICE) as usize).clamp(2, size / 2);
                let index =
                    (self.phase / (self.settings.beats * RECYCLER_SLICE) as f64).floor() as i64;
                if !on {
                    self.recycle_playing = false;
                    self.recycle_index = i64::MIN;
                } else if index != self.recycle_index {
                    self.recycle_index = index;
                    self.noise ^= self.noise << 13;
                    self.noise ^= self.noise >> 17;
                    self.noise ^= self.noise << 5;
                    // Leaves one slice of room, so what plays is not overwritten while it does.
                    let room =
                        (self.recycle_filled.saturating_sub(length) / length).min(RECYCLER_SLICES);
                    self.recycle_playing = room > 0;
                    if room > 0 {
                        let back = 1 + self.noise as usize % room;
                        self.recycle_start = (self.recycle_head + size - back * length) % size;
                        self.recycle_length = length;
                        self.recycle_read = 0;
                        // About three in eight backward, and one in four at half speed, so the
                        // pieces come back changed and not only reordered.
                        self.recycle_backward = (self.noise >> 8) & 7 < 3;
                        self.recycle_slow = (self.noise >> 24) & 3 == 0;
                    }
                }
                let mut held = input;
                if self.recycle_playing && self.recycle_read < self.recycle_length {
                    let read = self.recycle_read;
                    // At half speed the slice plays its first half over its whole length.
                    let (source, span) = if self.recycle_slow {
                        (read / 2, self.recycle_length.div_ceil(2))
                    } else {
                        (read, self.recycle_length)
                    };
                    let offset = if self.recycle_backward {
                        span - 1 - source.min(span - 1)
                    } else {
                        source
                    };
                    let sample = self.roll[(self.recycle_start + offset) % size];
                    let seam = ((read as f32 + 1.) / self.roll_seam)
                        .min((self.recycle_length - read) as f32 / self.roll_seam)
                        .min(1.);
                    held = [
                        mix(input[0], sample[0], seam),
                        mix(input[1], sample[1], seam),
                    ];
                    self.recycle_read += 1;
                }
                [
                    mix(input[0], held[0], inline),
                    mix(input[1], held[1], inline),
                ]
            }
            BeatKind::Roll | BeatKind::SlipRoll => {
                let length = (cycle as usize).clamp(2, self.roll.len());
                let new_slice =
                    self.kind == BeatKind::SlipRoll && self.roll_beats != self.settings.beats;
                self.roll_beats = self.settings.beats;
                if !on {
                    self.rolling = false;
                } else if !self.rolling || new_slice {
                    self.rolling = true;
                    self.roll_filled = 0;
                    self.roll_read = 0;
                    self.roll_length = length;
                }
                if self.rolling {
                    // A shorter division takes effect at once, within what is already held.
                    if length <= self.roll_filled {
                        self.roll_length = length;
                        if self.roll_read >= length {
                            self.roll_read = 0;
                        }
                    }
                    if self.roll_filled < self.roll_length {
                        self.roll[self.roll_filled] = input;
                        self.roll_filled += 1;
                    }
                }
                let held = self.roll[self.roll_read.min(self.roll.len() - 1)];
                let from_end = (self.roll_length - self.roll_read.min(self.roll_length)) as f32;
                let repeating = self.roll_filled >= self.roll_length;
                let seam = if repeating {
                    (from_end / self.roll_seam)
                        .min((self.roll_read as f32 + 1.) / self.roll_seam)
                        .min(1.)
                } else {
                    1.
                };
                if self.rolling {
                    self.roll_read += 1;
                    if self.roll_read >= self.roll_length {
                        self.roll_read = 0;
                    }
                }
                [
                    mix(input[0], held[0] * seam, inline),
                    mix(input[1], held[1] * seam, inline),
                ]
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SR: u32 = 48000;
    const ALL_COLOR: [ColorKind; 6] = [
        ColorKind::Space,
        ColorKind::DubEcho,
        ColorKind::Sweep,
        ColorKind::Noise,
        ColorKind::Crush,
        ColorKind::Filter,
    ];
    const ALL_BEAT: [BeatKind; 16] = [
        BeatKind::Delay,
        BeatKind::Echo,
        BeatKind::PingPong,
        BeatKind::Reverb,
        BeatKind::Flanger,
        BeatKind::Phaser,
        BeatKind::Filter,
        BeatKind::Trans,
        BeatKind::Roll,
        BeatKind::SlipRoll,
        BeatKind::Pitch,
        BeatKind::Spiral,
        BeatKind::Helix,
        BeatKind::VinylBrake,
        BeatKind::Stutter,
        BeatKind::Recycler,
    ];
    fn sine(i: usize, hz: f32) -> f32 {
        (std::f32::consts::TAU * hz * i as f32 / SR as f32).sin() * 0.5
    }
    /// Lets the 5 ms parameter smoothing and any effect switch settle.
    const SETTLE: usize = SR as usize / 5;

    fn unit(kind: BeatKind, beats: f32) -> BeatFx {
        let mut fx = BeatFx::new(SR);
        fx.set(BeatSettings {
            kind,
            on: true,
            beats,
            depth: 1.,
            bpm: 0.,
        });
        fx
    }
    fn power(values: impl Iterator<Item = f32>) -> f32 {
        let (sum, n) = values.fold((0., 0), |(s, n), v| (s + v * v, n + 1));
        (sum / n.max(1) as f32).sqrt()
    }

    #[test]
    fn a_stutter_strikes_the_same_slice_with_air_between_and_then_takes_a_new_one() {
        const HIT: usize = 6000; // A quarter of a beat at 120.
                                 // One beat: four hits of a quarter beat each.
        let mut fx = unit(BeatKind::Stutter, 1.);
        let quiet_from = HIT * 41;
        let run = HIT * 49;
        let mut out = vec![0.; run];
        for (i, frame) in out.iter_mut().enumerate() {
            let amplitude = if i < quiet_from { 1. } else { 0.2 };
            *frame = fx.process([sine(i, 500.) * amplitude; 2])[0];
        }
        let hit = |k: usize, n: usize| out[k * HIT + n];
        // Hits 37 and 38 repeat the slice taken at 36, 40 takes a new one.
        for n in (500..3500).step_by(7) {
            assert!((hit(37, n) - hit(38, n)).abs() < 0.05, "{n}");
        }
        let peak = |k: usize, from: usize, to: usize| {
            (from..to).map(|n| hit(k, n).abs()).fold(0., f32::max)
        };
        assert!(peak(37, 500, 3500) > 0.4);
        assert!(peak(37, 4600, 5900) < 1e-3, "air after each hit");
        // The input already dropped at 41, and the kept slice has not noticed.
        assert!(peak(42, 500, 3500) > 0.4);
        // 44 listens again.
        assert!(peak(45, 500, 3500) < 0.15);
    }

    #[test]
    fn a_recycler_plays_earlier_slices_out_of_order_and_some_backward() {
        const SLICE: usize = 6000;
        const SCALE: f32 = 1. / (1 << 22) as f32;
        // Half a beat: slices of a quarter beat.
        let mut fx = unit(BeatKind::Recycler, 0.5);
        let total = SLICE * 300;
        let (mut origins, mut forward, mut backward, mut slow) = (Vec::new(), 0, 0, 0);
        let mut mark = 0.;
        for i in 0..total {
            let out = fx.process([i as f32 * SCALE; 2])[0];
            let at = i % SLICE;
            if i > SLICE * 40 && (1000..5000).contains(&at) {
                let source = out / SCALE;
                assert!(
                    source < i as f32 - 0.,
                    "only what has already been heard: {i}"
                );
                assert!(
                    source > i as f32 - (SLICE * 18) as f32,
                    "from recent history: {i}"
                );
                if at == 1000 {
                    origins.push((i as f32 - source) as usize / SLICE);
                }
                // Over two frames a slice moves two samples, or one at half speed.
                if at == 1000 {
                    mark = source;
                }
                if at == 1002 {
                    let moved = source - mark;
                    match moved {
                        m if m > 1.5 => forward += 1,
                        m if m < -1.5 => backward += 1,
                        _ => slow += 1,
                    }
                }
            }
        }
        origins.sort_unstable();
        origins.dedup();
        assert!(origins.len() > 5, "{origins:?}");
        assert!(forward > backward && backward > 20, "{forward} {backward}");
        assert!(slow > 10, "some slices at half speed: {slow}");
    }

    #[test]
    fn a_recycler_changes_slice_without_a_jump() {
        let mut fx = unit(BeatKind::Recycler, 0.25);
        let mut previous = 0.;
        let mut largest: f32 = 0.;
        for i in 0..SR as usize * 6 {
            let out = fx.process([sine(i, 80.); 2])[0];
            if i > SR as usize * 2 {
                largest = largest.max((out - previous).abs());
            }
            previous = out;
        }
        assert!(largest < 0.12, "{largest}");
    }

    #[test]
    fn indexes_round_trip_and_stay_in_range() {
        for i in 0..ColorKind::COUNT {
            assert_eq!(ColorKind::from_index(i).index(), i);
        }
        for i in 0..BeatKind::COUNT {
            assert_eq!(BeatKind::from_index(i).index(), i);
        }
    }

    #[test]
    fn a_color_effect_at_center_leaves_the_audio_alone() {
        for kind in ALL_COLOR {
            let mut fx = ColorFx::new(SR);
            fx.set_kind(kind);
            for i in 0..SETTLE {
                fx.process([sine(i, 440.); 2]);
            }
            for i in SETTLE..SETTLE + 2000 {
                let input = sine(i, 440.);
                let out = fx.process([input; 2]);
                assert!((out[0] - input).abs() < 1e-5, "{kind:?}");
            }
        }
    }

    #[test]
    fn every_effect_stays_finite_and_bounded_at_its_extremes() {
        for kind in ALL_COLOR {
            for amount in [-1., 1.] {
                for param in [0., 1.] {
                    let mut fx = ColorFx::new(SR);
                    fx.set_kind(kind);
                    fx.set_amount(amount);
                    fx.set_param(param);
                    for i in 0..SR as usize * 6 {
                        let out = fx.process([sine(i, 80. + i as f32 * 0.01); 2]);
                        assert!(
                            out.iter().all(|v| v.is_finite() && v.abs() < 8.),
                            "{kind:?} {amount} {param}: {out:?}"
                        );
                    }
                }
            }
        }
        for kind in ALL_BEAT {
            for beats in [0.0625, 1., 16.] {
                let mut fx = unit(kind, beats);
                for i in 0..SR as usize * 6 {
                    let out = fx.process([sine(i, 80. + i as f32 * 0.01); 2]);
                    assert!(
                        out.iter().all(|v| v.is_finite() && v.abs() < 8.),
                        "{kind:?} {beats}: {out:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_color_filter_cuts_the_side_it_is_turned_to() {
        let measure = |amount: f32, hz: f32| {
            let mut fx = ColorFx::new(SR);
            fx.set_kind(ColorKind::Filter);
            fx.set_param(0.);
            fx.set_amount(amount);
            for i in 0..SETTLE {
                fx.process([sine(i, hz); 2]);
            }
            power((SETTLE..SETTLE + 9600).map(|i| fx.process([sine(i, hz); 2])[0]))
        };
        assert!(measure(-0.8, 8000.) < measure(-0.8, 60.) * 0.01);
        assert!(measure(0.8, 60.) < measure(0.8, 8000.) * 0.01);
    }

    #[test]
    fn the_noise_effect_adds_noise_only_off_center() {
        let mut fx = ColorFx::new(SR);
        fx.set_kind(ColorKind::Noise);
        fx.set_amount(0.9);
        fx.set_param(1.);
        for _ in 0..SETTLE {
            fx.process([0.; 2]);
        }
        assert!(power((0..9600).map(|_| fx.process([0.; 2])[0])) > 0.005);
    }

    #[test]
    fn dub_echo_and_space_ring_on_after_the_knob_returns() {
        for kind in [ColorKind::DubEcho, ColorKind::Space] {
            let mut fx = ColorFx::new(SR);
            fx.set_kind(kind);
            fx.set_tempo(SR as f32 / 4.);
            for _ in 0..SETTLE {
                fx.process([0.; 2]);
            }
            fx.set_amount(1.);
            for i in 0..SR as usize {
                fx.process([sine(i, 300.); 2]);
            }
            fx.set_amount(0.);
            for _ in 0..SETTLE / 2 {
                fx.process([0.; 2]);
            }
            let tail = power((0..SR as usize / 2).map(|_| fx.process([0.; 2])[0]));
            assert!(tail > 0.003, "{kind:?} left {tail}");
        }
    }

    #[test]
    fn beat_time_follows_the_tempo_and_division() {
        let mut fx = unit(BeatKind::Delay, 0.5);
        fx.set_clock(SR as f32 / 2., Some(0.));
        for _ in 0..SR as usize * 2 {
            fx.process([0.; 2]);
        }
        let mut loudest = (0, 0_f32);
        for i in 0..SR as usize / 2 {
            let out = fx.process(if i == 0 { [0.8; 2] } else { [0.; 2] });
            if i > 50 && out[0].abs() > loudest.1 {
                loudest = (i, out[0].abs());
            }
        }
        // Half a beat at 120 BPM is 250 ms; the damping filter adds a few samples.
        assert!((loudest.0 as i32 - 12000).abs() < 12, "{loudest:?}");
        // A tapped tempo replaces the track's.
        let mut tapped = BeatFx::new(SR);
        tapped.set(BeatSettings {
            bpm: 60.,
            ..Default::default()
        });
        tapped.set_clock(SR as f32 / 2., Some(0.));
        assert_eq!(tapped.frames_per_beat, SR as f32);
    }

    #[test]
    fn a_delay_tail_outlives_the_switch_and_an_inline_effect_does_not() {
        let tail = |kind: BeatKind| {
            let mut fx = unit(kind, 0.25);
            fx.set_clock(SR as f32 / 2., Some(0.));
            for i in 0..SR as usize {
                fx.process([sine(i, 300.); 2]);
            }
            let mut settings = fx.settings();
            settings.on = false;
            fx.set(settings);
            for _ in 0..SETTLE / 4 {
                fx.process([0.; 2]);
            }
            power((0..SR as usize / 2).map(|_| fx.process([0.; 2])[0]))
        };
        assert!(tail(BeatKind::Echo) > 0.01);
        assert!(tail(BeatKind::Reverb) > 0.003);
        assert!(tail(BeatKind::Spiral) > 0.003);
        assert!(tail(BeatKind::Helix) > 0.003);
        for kind in [
            BeatKind::Trans,
            BeatKind::Filter,
            BeatKind::Phaser,
            BeatKind::Roll,
            BeatKind::SlipRoll,
            BeatKind::Pitch,
            BeatKind::VinylBrake,
        ] {
            assert!(tail(kind) < 0.002, "{kind:?}");
        }
    }

    #[test]
    fn an_effect_that_is_off_passes_audio_exactly() {
        for kind in ALL_BEAT {
            let mut fx = BeatFx::new(SR);
            fx.set(BeatSettings {
                kind,
                on: false,
                depth: 1.,
                beats: 1.,
                bpm: 0.,
            });
            for i in 0..SETTLE {
                fx.process([sine(i, 500.); 2]);
            }
            for i in SETTLE..SETTLE + 2000 {
                let input = sine(i, 500.);
                let out = fx.process([input; 2]);
                assert!((out[0] - input).abs() < 1e-4, "{kind:?} {}", out[0] - input);
            }
        }
    }

    #[test]
    fn trans_gates_on_the_division() {
        let mut fx = unit(BeatKind::Trans, 1.);
        let beat = SR as usize / 2;
        fx.set_clock(beat as f32, Some(0.));
        for _ in 0..SETTLE {
            fx.process([0.; 2]);
        }
        fx.set_clock(beat as f32, Some(0.));
        let mut open = 0.;
        for i in 0..beat / 2 {
            let out = fx.process([0.5; 2]);
            if i > beat / 4 {
                open = out[0];
            }
        }
        assert!(open > 0.49, "{open}");
        let mut closed = 1.;
        for i in 0..beat / 2 {
            let out = fx.process([0.5; 2]);
            if i > beat / 4 {
                closed = out[0];
            }
        }
        assert!(closed < 0.01, "{closed}");
    }

    #[test]
    fn roll_repeats_a_slice_and_never_runs_past_its_buffer() {
        let mut fx = unit(BeatKind::Roll, 0.25);
        fx.set_clock(4800., Some(0.));
        // 1200 frames per repeat. The input is a ramp, so a repeat is easy to recognize.
        let mut outputs = Vec::new();
        for _ in 0..SETTLE {
            fx.process([0.; 2]);
        }
        let mut settings = fx.settings();
        settings.on = false;
        fx.set(settings);
        for _ in 0..SETTLE {
            fx.process([0.; 2]);
        }
        settings.on = true;
        fx.set(settings);
        for i in 0..6000 {
            outputs.push(fx.process([(i as f32 / 6000.) * 0.5 + 0.1; 2])[0]);
        }
        // Well after the first slice the output matches one held earlier, not the live ramp.
        let live = (4000. / 6000.) * 0.5 + 0.1;
        assert!((outputs[4000] - live).abs() > 0.1, "{}", outputs[4000]);
        assert!((outputs[3100] - outputs[3100 + 1200]).abs() < 0.005);
        let mut fx = unit(BeatKind::Roll, 16.);
        fx.set_clock(SR as f32, Some(0.));
        for i in 0..SR as usize * 20 {
            assert!(fx.process([sine(i, 100.); 2])[0].is_finite());
        }
    }

    #[test]
    fn slip_roll_takes_a_new_slice_when_the_division_changes_and_roll_does_not() {
        let held_after_change = |kind: BeatKind| {
            let mut fx = unit(kind, 0.25);
            fx.set_clock(4800., Some(0.));
            let ramp = |i: usize| (i as f32 / 40000.).min(1.) * 0.6 + 0.1;
            let mut settings = fx.settings();
            settings.on = false;
            fx.set(settings);
            for i in 0..SETTLE {
                fx.process([ramp(i); 2]);
            }
            settings.on = true;
            fx.set(settings);
            for i in SETTLE..SETTLE + 6000 {
                fx.process([ramp(i); 2]);
            }
            settings.beats = 0.125;
            fx.set(settings);
            let at = SETTLE + 6000;
            let mut last = 0.;
            for i in at..at + 300 {
                last = fx.process([ramp(i); 2])[0];
            }
            (last - ramp(at + 300)).abs()
        };
        // Close to the live ramp when it just took a slice, far when it still repeats the old.
        assert!(held_after_change(BeatKind::SlipRoll) < 0.01);
        assert!(held_after_change(BeatKind::Roll) > 0.02);
    }

    fn tone_level(output: &[f32], hz: f32) -> f32 {
        let (mut re, mut im) = (0., 0.);
        for (i, v) in output.iter().enumerate() {
            let t = std::f32::consts::TAU * hz * i as f32 / SR as f32;
            re += v * t.cos();
            im += v * t.sin();
        }
        (re * re + im * im).sqrt() / output.len() as f32
    }

    #[test]
    fn pitch_moves_a_tone_by_the_chosen_interval() {
        for (beats, semitones) in [(32_f32, 12_f32), (0.0625, -12.), (8., 5.)] {
            let mut fx = unit(BeatKind::Pitch, beats);
            for i in 0..SETTLE {
                fx.process([sine(i, 440.); 2]);
            }
            let output: Vec<f32> = (SETTLE..SETTLE + SR as usize)
                .map(|i| fx.process([sine(i, 440.); 2])[0])
                .collect();
            let moved = tone_level(&output, 440. * 2_f32.powf(semitones / 12.));
            let original = tone_level(&output, 440.);
            assert!(
                moved > original * 4.,
                "{semitones}: {moved} against {original}"
            );
        }
    }

    #[test]
    fn vinyl_brake_slows_to_silence_over_its_division() {
        let mut fx = unit(BeatKind::VinylBrake, 1.);
        fx.set_clock(SR as f32 / 2., Some(0.));
        let mut settings = fx.settings();
        settings.on = false;
        fx.set(settings);
        for i in 0..SETTLE {
            fx.process([sine(i, 440.); 2]);
        }
        settings.on = true;
        fx.set(settings);
        let early: Vec<f32> = (0..SR as usize / 8)
            .map(|i| fx.process([sine(i, 440.); 2])[0])
            .collect();
        assert!(power(early.iter().copied()) > 0.1, "it starts audible");
        for i in 0..SR as usize / 2 {
            fx.process([sine(i, 440.); 2]);
        }
        let late = power((0..4800).map(|i| fx.process([sine(i, 440.); 2])[0]));
        assert!(late < 1e-3, "{late}");
        settings.on = false;
        fx.set(settings);
        for i in 0..SETTLE {
            fx.process([sine(i, 440.); 2]);
        }
        let back = power((0..4800).map(|i| fx.process([sine(i, 440.); 2])[0]));
        assert!(back > 0.3, "off returns the audio: {back}");
    }

    #[test]
    fn helix_keeps_what_it_took_without_taking_more() {
        let mut fx = unit(BeatKind::Helix, 0.25);
        fx.set_clock(SR as f32 / 2., Some(0.));
        for _ in 0..SETTLE {
            fx.process([0.; 2]);
        }
        let mut settings = fx.settings();
        settings.on = false;
        fx.set(settings);
        for _ in 0..SETTLE {
            fx.process([0.; 2]);
        }
        settings.on = true;
        fx.set(settings);
        // A tone for the cycle it takes, then silence going in.
        for i in 0..SR as usize / 8 {
            fx.process([sine(i, 300.); 2]);
        }
        for _ in 0..SR as usize {
            fx.process([0.; 2]);
        }
        let held = power((0..SR as usize / 4).map(|_| {
            let out = fx.process([0.; 2]);
            out[0] + out[1]
        }));
        assert!(held > 0.02, "it keeps turning: {held}");
    }

    #[test]
    fn an_idle_unit_sleeps_only_once_its_tail_is_gone_and_wakes_to_play() {
        let line = (SR as f32 * MAX_ECHO_SECONDS) as usize;
        let mut fx = unit(BeatKind::Echo, 0.5);
        for i in 0..4800 {
            fx.process([sine(i, 440.), sine(i, 440.)]);
        }
        fx.set(BeatSettings {
            on: false,
            ..fx.settings()
        });
        // The repeats go on after it is turned off, and it stays awake while they do.
        let mut tail = 0_f32;
        let mut slept_at = None;
        for i in 0..line * 8 {
            let out = fx.process([0., 0.]);
            if i < line {
                tail = tail.max(out[0].abs());
            }
            if fx.idle() {
                slept_at = Some(i);
                break;
            }
        }
        assert!(tail > 0.01, "the echo rang on: {tail}");
        let slept_at = slept_at.expect("it falls asleep");
        assert!(
            slept_at >= line,
            "not before a whole line of silence: {slept_at}"
        );
        // Asleep it gives the input back exactly.
        for i in 0..4800 {
            let x = [sine(i, 220.), -sine(i, 330.)];
            assert_eq!(fx.process(x), x);
        }
        assert!(fx.idle());
        // Turned on, it works at once.
        fx.set(BeatSettings {
            kind: BeatKind::Trans,
            on: true,
            beats: 0.25,
            ..fx.settings()
        });
        let gated = (0..48000)
            .map(|i| fx.process([sine(i, 220.), sine(i, 220.)])[0])
            .filter(|v| v.abs() < 1e-3)
            .count();
        assert!(!fx.idle() && gated > 12000, "{gated}");
    }

    #[test]
    fn kinds_sharing_the_held_line_never_hear_each_other() {
        // Recycler and Roll keep their audio in one line; a new kind must not play the old one.
        let mut fx = unit(BeatKind::Recycler, 0.25);
        for i in 0..48000 {
            fx.process([sine(i, 330.), sine(i, 330.)]);
        }
        fx.set(BeatSettings {
            kind: BeatKind::Roll,
            ..fx.settings()
        });
        let after: Vec<f32> = (0..48000).map(|_| fx.process([0., 0.])[0]).collect();
        let late = &after[4800..];
        assert!(
            late.iter().all(|v| v.abs() < 1e-6),
            "{}",
            power(late.iter().copied())
        );
    }

    #[test]
    fn changing_effect_does_not_jump() {
        let mut fx = unit(BeatKind::Echo, 1.);
        let mut last = 0_f32;
        let mut largest = 0_f32;
        for i in 0..SR as usize {
            if i == SR as usize / 2 {
                let mut settings = fx.settings();
                settings.kind = BeatKind::Filter;
                fx.set(settings);
            }
            let out = fx.process([sine(i, 100.); 2])[0];
            if i > SETTLE {
                largest = largest.max((out - last).abs());
            }
            last = out;
        }
        assert!(largest < 0.1, "{largest}");
    }
}
