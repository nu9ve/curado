//! The Launchpad Pro as a grid of pages, driven by curado itself next to the chosen MIDI input.
//! `curado-midi::grid` says what each pad does; this opens the ports, follows what else is
//! connected, sends actions and draws the lights from the engine's state. See docs/MIDI.md.

use crate::midi::PresetInit;
use crate::suite;
use crate::suite::{Link, Route};
use crate::{session, AppState};
use crossbeam_queue::ArrayQueue;
use curado_audio::{Action, Snapshot};
use curado_midi::grid::{self, GridMapping, GridPreset, Layer, Mods, Show};
use curado_midi::message::{Kind, Message};
use curado_midi::preset::PresetAction;
use curado_midi::{ActionState, Color, Light, LightBoard};
use midir::{Ignore, MidiInput, MidiInputConnection, MidiOutput, MidiOutputConnection};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::atomic::{
    AtomicBool,
    Ordering::{Acquire, Relaxed},
};
use std::sync::atomic::{AtomicU8, Ordering::Release};
use std::sync::{Arc, Mutex};

/// How often curado looks for the grid, or notices it gone.
const SCAN_MS: u64 = 2000;
/// Lights follow the engine at 25 frames a second, and at once after a press.
const PAINT_MS: u64 = 40;
/// How long the ports stay open after the last blackout when curado quits.
const SHUTDOWN_DRAIN: std::time::Duration = std::time::Duration::from_millis(80);
/// The interface's copy of the grid's state is refreshed as often as the lights.
pub const STATUS_MS: u64 = PAINT_MS;

#[derive(Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GridPageInfo {
    pub id: String,
    pub title: String,
    pub color: &'static str,
}

/// What one control of the shown page does, for the interface's legend and its dots.
#[derive(Clone, Serialize, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub struct GridPad {
    pub control: String,
    /// On a 10 × 10 frame: row 0 is the top row of buttons, 9 the bottom; column 0 the left
    /// buttons, 9 the right (Scene) ones; pads are rows and columns 1–8.
    pub row: u8,
    pub col: u8,
    pub color: &'static str,
    pub idle: Option<&'static str>,
    pub kind: String,
    pub slot: usize,
    pub value: f64,
    pub position: Option<f64>,
    pub shift: Option<GridLayer>,
    pub delete: Option<GridLayer>,
    pub click: Option<GridLayer>,
}

#[derive(Clone, Serialize, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub struct GridLayer {
    pub kind: String,
    pub slot: usize,
    pub value: f64,
    pub color: Option<&'static str>,
    /// A relative move, as a part of the travel, instead of setting the position.
    pub step: Option<f64>,
    /// The move goes toward the pad's position.
    pub toward: bool,
}

/// Where a control sits on the 10 × 10 frame of a Launchpad Pro.
fn place(control: &str) -> Option<(u8, u8)> {
    let (side, rest) = control.split_once('-')?;
    let mut numbers = rest.split('-').map(|n| n.parse::<u8>().ok());
    let first = numbers.next()??;
    Some(match side {
        "pad" => (first, numbers.next()??),
        "top" => (0, first),
        "bottom" => (9, first),
        "left" => (first, 0),
        "right" => (first, 9),
        _ => return None,
    })
}

/// The shown page's controls, the grid's own buttons included.
pub fn pads(preset: &GridPreset, page: Option<usize>, provided: &BTreeSet<String>) -> Vec<GridPad> {
    let layer = |layer: &Option<Layer>| {
        layer.as_ref().map(|l| GridLayer {
            kind: l.action.kind.clone(),
            slot: l.action.slot,
            value: l.action.value,
            color: l.color.map(Color::name),
            step: l.step.map(|s| s.by),
            toward: l.step.is_some_and(|s| s.toward),
        })
    };
    let mut out: Vec<GridPad> = preset
        .layer(page, provided)
        .filter_map(|m| {
            let (row, col) = place(&m.control)?;
            Some(GridPad {
                control: m.control.clone(),
                row,
                col,
                color: m.color.name(),
                idle: m.idle.map(Color::name),
                kind: m.action.kind.clone(),
                slot: m.action.slot,
                value: m.action.value,
                position: m.position,
                shift: layer(&m.shift),
                delete: layer(&m.delete),
                click: layer(&m.click),
            })
        })
        .collect();
    out.sort_by_key(|p| (p.row, p.col));
    out
}

/// What the interface shows of the grid.
#[derive(Clone, Serialize, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GridStatus {
    pub enabled: bool,
    pub port: Option<String>,
    /// The name of the grid curado knows, connected or not.
    pub name: Option<String>,
    pub page: Option<String>,
    pub pages: Vec<GridPageInfo>,
    /// A mixer is connected, so the grid leaves the mix to it.
    pub mixer: bool,
    pub error: Option<String>,
    /// The shown page's controls; empty while the grid is off.
    pub pads: Vec<GridPad>,
    pub shift: Option<String>,
    pub delete: Option<String>,
    pub click: Option<String>,
    /// The modifiers held on the device now, so the screen can show their layer.
    pub shift_held: bool,
    pub delete_held: bool,
    pub click_held: bool,
    /// Pads held down now, sorted.
    pub held_pads: Vec<String>,
    pub page_controls: Vec<String>,
    /// Who draws the Launchpad: curado itself, the nu9ve agent, or nobody for now.
    pub owner: Owner,
    /// The agent's version, while it has the Launchpad open for curado.
    pub agent: Option<String>,
    /// The person's grid file in use; none means curado's own.
    pub source: Option<String>,
    /// Where the person's grid file goes, next to the agent's maps.
    pub map_folder: Option<String>,
}

#[derive(Clone, Copy)]
struct Raw {
    status: u8,
    number: u8,
    value: u8,
}

/// What a deck shows on the grid, taken from the engine's snapshot.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DeckView {
    pub loaded: bool,
    pub playing: bool,
    pub cues: [bool; 8],
    pub looping: bool,
    pub loop_beats: f64,
    pub sync: bool,
    pub key_lock: bool,
    pub slip: bool,
    pub reverse: bool,
    pub cue: bool,
    pub quantize: bool,
    pub semitones: i8,
    pub color_fx: u8,
    pub gain: f32,
    pub trim: f32,
    pub low: f32,
    pub mid: f32,
    pub high: f32,
    pub color: f32,
    pub echo: f32,
}

/// A sample pad: loaded, and sounding now.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SampleView {
    pub loaded: bool,
    pub playing: bool,
}

/// What the library page shows, worked out by the interface, which owns the list, its
/// selection and the playlists. It arrives with `midi_grid_library`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LibraryView {
    /// The first 32 playlists: 0 none, 1 there, 2 the one shown.
    pub playlists: [u8; 32],
    /// The 32 tracks of the map: 0 none, 1 not analysed, 2 fits the master deck, 3 near,
    /// 4 clashes; 8 more when it is the selected one.
    pub tracks: [u8; 32],
    /// The map shows only tracks that fit.
    pub compatible: bool,
    /// The list's sort: 0 its own order, 1 BPM, 2 key.
    pub sort: u8,
}

/// Kinds the interface carries out: they move through what it lists.
pub const LIBRARY_KINDS: [&str; 10] = [
    "listMove",
    "listLoad",
    "bankMove",
    "playlistMove",
    "playlistPick",
    "listPick",
    "listTop",
    "listCompatible",
    "listSort",
    "listLoadSync",
];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct View {
    pub decks: [DeckView; 2],
    /// Slots 2–9: sample pads 1–8.
    pub samples: [SampleView; 8],
    pub master_deck: usize,
    pub crossfader: f32,
    pub master: f32,
    pub sampler: f32,
    pub cue_level: f32,
    pub cue_mix: f32,
    pub cue_master: bool,
    pub auto_gain: bool,
    /// Units A, B and master.
    pub beat_fx: [bool; 3],
    pub beat_kind: [u8; 3],
    pub beat_beats: [f32; 3],
    pub beat_depth: [f32; 3],
    /// The kinds the touch voices play, one bit per kind: A, B and master.
    pub touch: [u16; 3],
    /// curado is in mix mode, not player.
    pub mix: bool,
    pub library: LibraryView,
}

impl View {
    pub fn from_snapshot(s: &Snapshot, mix: bool) -> Self {
        let deck = |i: usize| {
            s.slots
                .get(i)
                .map(|d| DeckView {
                    loaded: d.duration > 0.,
                    playing: d.playing,
                    cues: std::array::from_fn(|c| d.cues.get(c).is_some_and(|&t| t > 0.)),
                    looping: d.looping,
                    loop_beats: d.loop_beats,
                    sync: d.sync,
                    key_lock: d.tuning.key_lock,
                    slip: d.slip,
                    reverse: d.reverse,
                    cue: d.cue,
                    quantize: d.quantize,
                    semitones: d.tuning.semitones,
                    color_fx: d.color_fx,
                    gain: d.gain,
                    trim: d.trim,
                    low: d.low,
                    mid: d.mid,
                    high: d.high,
                    color: d.color,
                    echo: d.echo,
                })
                .unwrap_or_default()
        };
        let unit = |u: usize| s.beat_fx.get(u);
        Self {
            decks: [deck(0), deck(1)],
            samples: std::array::from_fn(|i| {
                s.slots
                    .get(i + 2)
                    .map(|d| SampleView {
                        loaded: d.duration > 0.,
                        playing: d.playing,
                    })
                    .unwrap_or_default()
            }),
            master_deck: s.master_deck,
            crossfader: s.crossfader,
            master: s.master,
            sampler: s.sampler,
            cue_level: s.cue_level,
            cue_mix: s.cue_mix,
            cue_master: s.cue_master,
            auto_gain: s.auto_gain,
            beat_fx: std::array::from_fn(|u| unit(u).is_some_and(|f| f.on)),
            beat_kind: std::array::from_fn(|u| unit(u).map_or(0, |f| f.kind)),
            beat_beats: std::array::from_fn(|u| unit(u).map_or(0., |f| f.beats)),
            beat_depth: std::array::from_fn(|u| unit(u).map_or(0., |f| f.depth)),
            library: LibraryView::default(),
            touch: std::array::from_fn(|u| s.touch_kinds.get(u).copied().unwrap_or(0)),
            mix,
        }
    }

    /// Where a continuous control is, as 0–1 of its travel: the inverse of `midi::continuous`.
    pub fn travel(&self, kind: &str, slot: usize) -> Option<f32> {
        let deck = self.decks.get(slot);
        Some(match kind {
            "gain" => deck?.gain / 1.5,
            "trim" => deck?.trim / 2.,
            "low" => deck?.low / 2.,
            "mid" => deck?.mid / 2.,
            "high" => deck?.high / 2.,
            "color" => (deck?.color + 1.) / 2.,
            "echo" => deck?.echo,
            "crossfader" => self.crossfader,
            "master" => self.master,
            "sampler" => self.sampler / 1.5,
            "cueLevel" => self.cue_level,
            "cueMix" => self.cue_mix,
            "beatFxDepth" => *self.beat_depth.get(slot)?,
            _ => return None,
        })
    }
}

/// Which of eight pads a fader position falls on: the pad lit for it.
fn position_pad(x: f32) -> usize {
    (x.clamp(0., 1.) * 7.).round() as usize
}

/// Controls whose centre is their rest: unity gain, no filter, the crossfader in the middle.
fn centred(kind: &str) -> bool {
    matches!(
        kind,
        "low" | "mid" | "high" | "trim" | "color" | "crossfader"
    )
}

/// The state a pad shows: lit bright when what it does is on or held, dim when it is ready,
/// dark when there is nothing there (an empty sample pad).
pub fn state_of(m: &GridMapping, view: &View, held: bool) -> ActionState {
    if held {
        return ActionState::Active;
    }
    let a = &m.action;
    let deck = view.decks.get(a.slot);
    let on = |f: fn(&DeckView) -> bool| deck.is_some_and(f);
    let unit = a.slot.min(2);
    if let (Some(p), Some(now)) = (m.position, view.travel(&a.kind, a.slot)) {
        let lit = match m.show {
            Show::Bar => p as f32 <= now + 1e-3,
            Show::Point => position_pad(now) == position_pad(p as f32),
            Show::Away => position_pad(now) != position_pad(0.5),
        };
        return if lit {
            ActionState::Active
        } else {
            ActionState::Available
        };
    }
    let active = match a.kind.as_str() {
        "cue" => deck.is_some_and(|d| d.cues.get(a.value as usize).copied().unwrap_or(false)),
        "toggle" | "play" => on(|d| d.playing),
        "sync" => on(|d| d.sync),
        "keyLock" => on(|d| d.key_lock),
        "slip" => on(|d| d.slip),
        "reverse" => on(|d| d.reverse),
        "channelCue" => on(|d| d.cue),
        "quantize" => on(|d| d.quantize),
        "masterDeck" => view.master_deck == a.slot && on(|d| d.loaded),
        "loop" | "loopIn" | "loopOut" => on(|d| d.looping),
        "loopBeats" | "toggleLoopBeats" => {
            deck.is_some_and(|d| d.looping && (d.loop_beats - a.value).abs() < 1e-6)
        }
        "transpose" => deck.is_some_and(|d| f64::from(d.semitones) == a.value),
        "colorFx" => deck.is_some_and(|d| f64::from(d.color_fx) == a.value),
        "beatFxOn" => view.beat_fx[unit],
        grid::BEAT_TOUCH | "fxTouch" => {
            a.value >= 0. && a.value < 16. && view.touch[unit] & (1 << a.value as u16) != 0
        }
        "beatFx" => f64::from(view.beat_kind[unit]) == a.value,
        "beatFxBeats" => (f64::from(view.beat_beats[unit]) - a.value).abs() < 1e-6,
        "masterCue" => view.cue_master,
        "autoGain" => view.auto_gain,
        grid::MODE => view.mix == (a.value == 1.),
        "trigger" => {
            let Some(sample) = a.slot.checked_sub(2).and_then(|i| view.samples.get(i)) else {
                return ActionState::Off;
            };
            if !sample.loaded {
                return ActionState::Off;
            }
            sample.playing
        }
        _ => false,
    };
    if active {
        ActionState::Active
    } else {
        ActionState::Available
    }
}

/// A library pad's state, and its color when the list decides it: a playlist is there or not
/// and lit when shown; a track of the map takes the color of how it fits the master deck.
fn library_light(
    action: &PresetAction,
    library: &LibraryView,
    held: bool,
) -> Option<(ActionState, Option<Color>)> {
    let at = |list: &[u8; 32]| {
        (action.value >= 0.)
            .then(|| list.get(action.value as usize).copied())
            .flatten()
            .unwrap_or(0)
    };
    let lit = |on: bool| {
        if on || held {
            ActionState::Active
        } else {
            ActionState::Available
        }
    };
    Some(match action.kind.as_str() {
        "playlistPick" => match at(&library.playlists) {
            0 => (ActionState::Off, None),
            mark => (lit(mark == 2), None),
        },
        "listPick" => {
            let mark = at(&library.tracks);
            let color = match mark & 7 {
                0 => return Some((ActionState::Off, None)),
                2 => Color::Green,
                3 => Color::Yellow,
                4 => Color::Red,
                _ => Color::White,
            };
            (lit(mark & 8 != 0), Some(color))
        }
        "listCompatible" => (lit(library.compatible), None),
        "listSort" => (lit(f64::from(library.sort) == action.value + 1.), None),
        _ => return None,
    })
}

/// Every light of the grid for a page and what is connected.
pub fn lights(
    preset: &GridPreset,
    page: Option<usize>,
    provided: &BTreeSet<String>,
    view: &View,
    held: &HashMap<String, PresetAction>,
    mods: Mods,
) -> BTreeMap<String, Light> {
    let mut out = BTreeMap::new();
    for m in preset.layer(page, provided) {
        let held = held.contains_key(&m.control);
        // Under a modifier, a layer that does something else lights for what it does; a layer
        // that steps the same control keeps the control's state.
        let layered = m.layer(mods).is_some_and(|l| l.step.is_none());
        let state = if layered {
            let mut other = m.clone();
            other.action = m.pressed(mods).clone();
            other.position = None;
            state_of(&other, view, held)
        } else {
            state_of(m, view, held)
        };
        let color = match (m.color_with(mods), state) {
            (Some(layer), _) => layer,
            (None, ActionState::Available) => m.idle.unwrap_or(m.color),
            (None, _) => m.color,
        };
        let action = if layered { m.pressed(mods) } else { &m.action };
        let light = match library_light(action, &view.library, held) {
            Some((state, Some(color))) => Light::for_state(state, color),
            Some((state, None)) => Light::for_state(state, color),
            None => Light::for_state(state, color),
        };
        out.insert(m.control.clone(), light);
    }
    let modifier = |held: bool, color| {
        Light::for_state(
            if held {
                ActionState::Active
            } else {
                ActionState::Available
            },
            color,
        )
    };
    out.insert(preset.shift.clone(), modifier(mods.shift, Color::White));
    out.insert(preset.delete.clone(), modifier(mods.delete, Color::Red));
    if let Some(click) = &preset.click {
        out.insert(click.clone(), modifier(mods.click, Color::Blue));
    }
    for (button, index) in preset
        .page_controls
        .iter()
        .zip(preset.visible_pages(provided))
    {
        let p = &preset.pages[index];
        let state = if Some(index) == page {
            ActionState::Active
        } else {
            ActionState::Available
        };
        out.insert(button.clone(), Light::for_state(state, p.color));
    }
    out
}

/// The engine value a pad that sets a position sends. On a centred control, a pad that rests
/// (a kill at 0, a filter pad that shows `away`) goes to its position from the centre and back
/// to the centre from anywhere else; any other pad pressed where the control already is returns
/// it to the centre.
pub fn position_value(kind: &str, position: f64, show: Show, now: Option<f32>) -> f64 {
    if !centred(kind) {
        return position;
    }
    let rests = show == Show::Away || (show == Show::Point && position == 0.);
    let at = |p: f32| now.is_some_and(|now| position_pad(now) == position_pad(p));
    if rests {
        let at_centre = now.is_none() || at(0.5);
        return if at_centre { position } else { 0.5 };
    }
    if at(position as f32) {
        0.5
    } else {
        position
    }
}

/// Where a relative move takes a control: a part of its travel from where it is, toward the
/// pad's position when the step says so.
pub fn stepped(step: grid::Step, position: f64, now: Option<f32>) -> f64 {
    let now = now.map_or(0.5, f64::from);
    let by = if step.toward {
        let toward = position - now;
        if toward.abs() < 1e-6 {
            return now;
        }
        step.by.abs().min(toward.abs()) * toward.signum()
    } else {
        step.by
    };
    (now + by).clamp(0., 1.)
}

/// Who draws the grid now (nu9ve-surface-v1 §7.1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Owner {
    /// The grid is off in curado's settings.
    #[default]
    Off,
    /// No agent: curado opens the Launchpad itself.
    Direct,
    /// The nu9ve agent owns the Launchpad and sends curado its actions.
    Agent,
    /// The agent went away; for up to 2 s nobody draws, then direct mode.
    Waiting,
}

const DIRECT: u8 = 0;
const AGENT: u8 = 1;
const WAITING: u8 = 2;

/// The device's own ports, open only in direct mode. Shared with the agent client's callback,
/// which lets go of them before it connects (§7.1, taking the device over).
#[derive(Default)]
struct Ports {
    input: Option<MidiInputConnection<()>>,
    output: Option<MidiOutputConnection>,
    board: Option<LightBoard>,
    port: Option<String>,
}

impl Ports {
    /// Everything curado lit goes dark; nothing is left for a later blackout.
    fn blackout(&mut self) {
        if let (Some(board), Some(output)) = (&mut self.board, &mut self.output) {
            for message in board.blackout() {
                let _ = output.send(&message);
            }
        }
        self.board = None;
    }

    fn close(&mut self) {
        self.blackout();
        self.input = None;
        self.output = None;
        self.port = None;
    }
}

/// The connection to the nu9ve agent (`nu9ve-surface/1`).
struct Surface {
    client: nu9ve_surface::Client,
    actions: Arc<ArrayQueue<nu9ve_surface::Action>>,
    mode: Arc<AtomicU8>,
}

/// `controllers/<profile|_>` of nu9ve-surface-v1 §6: `NU9VE_CONTROLLERS_DIR` (absolute only),
/// else next to the agent's folder. curado does not run with a profile of the person yet, so `_`.
pub fn controllers_dir() -> Option<PathBuf> {
    let root = match std::env::var_os("NU9VE_CONTROLLERS_DIR") {
        Some(over) => Some(PathBuf::from(over)).filter(|p| p.is_absolute())?,
        None => nu9ve_surface::agent_folder()?.parent()?.join("controllers"),
    };
    Some(root.join(PROFILE_FOLDER))
}

/// The profile folder: `_` until curado adopts nu9ve-profile-v1.
const PROFILE_FOLDER: &str = "_";
/// A grid file larger than this is not read.
const MAX_SOURCE: u64 = 1024 * 1024;

pub struct Grid {
    preset: Option<GridPreset>,
    /// The person's `curado.grid.json` in use, when it reads; else the bundled grid.
    source: Option<PathBuf>,
    source_stamp: Option<std::time::SystemTime>,
    controllers: Option<PathBuf>,
    queue: Arc<ArrayQueue<Raw>>,
    overflow: Arc<AtomicBool>,
    pub(crate) lost_input: bool,
    ports: Arc<Mutex<Ports>>,
    enabled: bool,
    page: Option<usize>,
    provided: BTreeSet<String>,
    mods: Mods,
    held: HashMap<String, PresetAction>,
    /// Held pads whose action also ends when this modifier is let go (`"hold": "both"`).
    held_with: HashMap<String, Mods>,
    /// What the library page shows, from the interface.
    pub library: LibraryView,
    next_scan: u64,
    next_paint: u64,
    error: Option<String>,
    /// The preset's `init` that holds with what is connected, sent to each new engine.
    init: Vec<PresetInit>,
    surface: Option<Surface>,
    /// The map file last written, and what it routes.
    written: Option<String>,
    routed: Vec<grid::Routed>,
    map_dirty: bool,
    owner_seen: Owner,
    /// Whether the suite page of `controllers/suite.json` sends curado actions (§12.3), and the file's
    /// stamp when last read.
    suite_sends: bool,
    suite_stamp: Option<Option<std::time::SystemTime>>,
    /// How curado is connected to the agent now.
    link: Link,
    /// Suite page actions read from the agent, for the MIDI thread to carry out off this one.
    suite_commands: Vec<suite::Playlist>,
    /// The port curado's own MIDI has open and the controls it reads there: kept from the class
    /// layers in the map the agent reads (ADR-054).
    claimed: Option<curado_midi::DeviceMap>,
    /// What the agent sent from devices other than the grid: the class layers, for `midi.rs`.
    pub class_actions: std::collections::VecDeque<ClassAction>,
}

/// An action the agent routed from a device curado maps by class (controller-map §7).
#[derive(Clone, Debug, PartialEq)]
pub struct ClassAction {
    pub device: String,
    pub control: String,
    pub action: String,
    pub argument: Option<curado_midi::MapArgument>,
    pub value: Option<f64>,
    pub delta: Option<i64>,
}

/// At most this many class actions wait for `midi.rs` between two ticks.
const MAX_CLASS_ACTIONS: usize = 256;

impl Grid {
    pub fn new(enabled: bool) -> Self {
        let mut grid = Self {
            preset: grid::bundled().into_iter().next(),
            source: None,
            source_stamp: None,
            controllers: controllers_dir(),
            queue: Arc::new(ArrayQueue::new(256)),
            overflow: Arc::default(),
            lost_input: false,
            ports: Arc::default(),
            enabled,
            page: None,
            provided: BTreeSet::new(),
            mods: Mods::NONE,
            held: HashMap::new(),
            held_with: HashMap::new(),
            library: LibraryView::default(),
            next_scan: 0,
            next_paint: 0,
            error: None,
            init: Vec::new(),
            surface: None,
            written: None,
            routed: Vec::new(),
            map_dirty: true,
            owner_seen: Owner::Off,
            suite_sends: false,
            suite_stamp: None,
            link: Link::None,
            suite_commands: Vec::new(),
            claimed: None,
            class_actions: std::collections::VecDeque::new(),
        };
        grid.load_source();
        grid.follow_pages();
        grid
    }

    /// Who draws the grid now.
    pub fn owner(&self) -> Owner {
        if !self.enabled {
            return Owner::Off;
        }
        let mode = self
            .surface
            .as_ref()
            .map_or(DIRECT, |s| s.mode.load(Acquire));
        match mode {
            AGENT => Owner::Agent,
            WAITING => Owner::Waiting,
            _ => Owner::Direct,
        }
    }

    /// The agent has the Launchpad open for curado, and its version when connected.
    fn agent(&self) -> (bool, Option<String>, bool) {
        if let Some(s) = &self.surface {
            return s.client.session(|s| {
                (
                    !s.devices().is_empty(),
                    s.agent().map(str::to_owned),
                    s.object_arguments(),
                )
            });
        }
        (false, None, false)
    }

    fn agent_port(&self) -> Option<String> {
        if let Some(s) = &self.surface {
            return s
                .client
                .session(|s| s.devices().first().map(|d| d.port.clone()));
        }
        None
    }

    pub fn status(&self) -> GridStatus {
        let pages = self
            .preset
            .as_ref()
            .map(|p| {
                p.visible_pages(&self.provided)
                    .into_iter()
                    .map(|i| GridPageInfo {
                        id: p.pages[i].id.clone(),
                        title: p.pages[i].title.clone(),
                        color: p.pages[i].color.name(),
                    })
                    .collect()
            })
            .unwrap_or_default();
        let owner = self.owner();
        let (open, agent, objects) = self.agent();
        let port = match owner {
            Owner::Agent => self.agent_port(),
            Owner::Direct => self.ports.lock().unwrap().port.clone(),
            _ => None,
        };
        // An agent before 0.6.1 does not route object arguments: every pad stays dark.
        let error = match (owner, &agent) {
            (Owner::Agent, Some(version)) if !objects => Some(format!(
                "El agente nu9ve {version} no enruta los pads de curado: hace falta 0.6.1 o después."
            )),
            _ => self.error.clone(),
        };
        GridStatus {
            enabled: self.enabled,
            port,
            name: self
                .preset
                .as_ref()
                .map(|p| format!("{} {}", p.profile.vendor, p.profile.name)),
            page: self
                .page
                .and_then(|i| self.preset.as_ref()?.pages.get(i))
                .map(|p| p.id.clone()),
            pages,
            mixer: self.provided.contains("mixer"),
            error,
            pads: self
                .preset
                .as_ref()
                .filter(|_| self.enabled)
                .map(|p| pads(p, self.page, &self.provided))
                .unwrap_or_default(),
            shift: self.preset.as_ref().map(|p| p.shift.clone()),
            delete: self.preset.as_ref().map(|p| p.delete.clone()),
            click: self.preset.as_ref().and_then(|p| p.click.clone()),
            shift_held: self.mods.shift,
            delete_held: self.mods.delete,
            click_held: self.mods.click,
            held_pads: {
                let mut held: Vec<String> = self.held.keys().cloned().collect();
                held.sort();
                held
            },
            page_controls: self
                .preset
                .as_ref()
                .map(|p| p.page_controls.clone())
                .unwrap_or_default(),
            owner,
            agent: agent.filter(|_| open || owner == Owner::Agent),
            source: self.source.as_ref().map(|p| p.display().to_string()),
            map_folder: self.controllers.as_ref().map(|p| p.display().to_string()),
        }
    }

    /// Writes the bundled grid as the person's `curado.grid.json`, never over one that exists. The
    /// next scan reads it.
    pub fn copy_source(&mut self) -> Result<String, String> {
        let dir = self
            .controllers
            .clone()
            .ok_or("No hay carpeta de mapas de la suite en este sistema.")?;
        let path = dir.join(grid::SOURCE_FILE);
        if path.exists() {
            return Err(format!("Ya existe {}.", path.display()));
        }
        let text = grid::bundled()
            .into_iter()
            .next()
            .and_then(|p| p.bundled_text())
            .ok_or("Sin rejilla")?;
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        nu9ve_fs::atomic_write_with(&path, text.as_bytes(), nu9ve_fs::SyncMode::Plain)
            .map_err(|e| e.to_string())?;
        self.next_scan = 0;
        Ok(path.display().to_string())
    }

    /// curado came to the front: with the agent, its page goes to curado (nu9ve-surface-v1 §5).
    pub fn focus(&self) {
        if let Some(s) = &self.surface {
            s.client.focus();
        }
    }

    /// On by default. Off, curado leaves the Launchpad and the agent alone.
    pub fn set_enabled(&mut self, enabled: bool, app: &AppState) {
        self.enabled = enabled;
        if !enabled {
            // Still linked for the suite page's actions: the map says it is off at the next tick.
            if !self.suite_sends {
                self.leave_agent();
            }
            self.ports.lock().unwrap().close();
            self.reset_hands(app);
        }
        self.map_dirty = true;
        self.next_scan = 0;
    }

    /// curado is quitting (§7.1, leaving in order). With the agent: every action off, a moment
    /// for the agent to draw it, then `bye`. In direct mode the blackout is the last message;
    /// CoreMIDI sends after the call returns, so the ports stay open a moment before they close.
    pub fn shutdown(&mut self) {
        self.enabled = false;
        self.leave_agent();
        let mut ports = self.ports.lock().unwrap();
        if ports.output.is_some() {
            ports.blackout();
            std::thread::sleep(SHUTDOWN_DRAIN);
        }
        ports.close();
    }

    fn leave_agent(&mut self) {
        {
            if let Some(s) = self.surface.take() {
                s.client.leave(nu9ve_surface::LEAVE_DELAY);
            }
            self.link = Link::None;
        }
    }

    /// `suite.json` sits at the root of `controllers/`, above curado's profile folder (§6).
    fn suite_root(&self) -> Option<PathBuf> {
        Some(self.controllers.as_ref()?.parent()?.to_path_buf())
    }

    /// Reads `suite.json` again when it appears, changes or goes away (§8, §12.3).
    fn load_suite(&mut self) {
        let Some(root) = self.suite_root() else {
            self.suite_sends = false;
            return;
        };
        let stamp = std::fs::metadata(nu9ve_surface::suite_link::suite_file(&root))
            .ok()
            .filter(|m| m.is_file())
            .and_then(|m| m.modified().ok());
        if self.suite_stamp == Some(stamp) {
            return;
        }
        self.suite_stamp = Some(stamp);
        self.suite_sends = nu9ve_surface::suite_link::sends_actions_in(suite::APP, &root);
    }

    /// The link curado wants now (ADR-056).
    fn wanted_link(&self) -> Link {
        let reachable = self.controllers.is_some() && nu9ve_surface::agent_folder().is_some();
        suite::link(
            self.enabled,
            self.preset.is_some(),
            self.suite_sends,
            reachable,
        )
    }

    /// Suite page actions read since the last call, oldest first.
    pub fn take_suite_commands(&mut self) -> Vec<suite::Playlist> {
        std::mem::take(&mut self.suite_commands)
    }

    /// The capabilities of what else is connected: the DDJ-SB brings a mixer.
    pub fn set_provided(&mut self, provided: BTreeSet<String>, app: &AppState) {
        if provided == self.provided {
            return;
        }
        self.provided = provided;
        self.release_all(app);
        self.follow_pages();
        self.reset_init();
        self.next_paint = 0;
    }

    /// The port curado's own MIDI has open and what it reads there, so the agent's class layers
    /// leave those controls alone.
    pub fn set_claimed(&mut self, claimed: Option<curado_midi::DeviceMap>) {
        if claimed != self.claimed {
            self.claimed = claimed;
            self.map_dirty = true;
        }
    }

    /// The agent serves curado (or is about to): the class layers are its, not curado's own MIDI's.
    pub fn agent_serves(&self) -> bool {
        matches!(self.owner(), Owner::Agent | Owner::Waiting)
    }

    /// Reads the person's grid file when it appears, changes or goes away. A file that does not
    /// read leaves the bundled grid and says why. True when the grid changed.
    fn load_source(&mut self) -> bool {
        let Some(path) = self.controllers.as_ref().map(|d| d.join(grid::SOURCE_FILE)) else {
            return false;
        };
        let meta = std::fs::metadata(&path).ok().filter(|m| m.is_file());
        let stamp = meta.as_ref().and_then(|m| m.modified().ok());
        if stamp == self.source_stamp {
            return false;
        }
        self.source_stamp = stamp;
        let read = match meta {
            None => None,
            Some(m) if m.len() > MAX_SOURCE => Some(Err("es demasiado grande".to_string())),
            Some(_) => Some(
                std::fs::read_to_string(&path)
                    .map_err(|e| e.to_string())
                    .and_then(|t| GridPreset::read(&t)),
            ),
        };
        let (preset, source) = match read {
            Some(Ok(preset)) => {
                self.error = None;
                (Some(preset), Some(path))
            }
            Some(Err(e)) => {
                self.error = Some(format!(
                    "{}: {e}. Uso la rejilla de curado.",
                    path.display()
                ));
                (grid::bundled().into_iter().next(), None)
            }
            None => (grid::bundled().into_iter().next(), None),
        };
        self.preset = preset;
        self.source = source;
        self.page = None;
        self.map_dirty = true;
        true
    }

    fn reset_init(&mut self) {
        self.init = self
            .preset
            .iter()
            .flat_map(|p| p.init.iter())
            .filter(|(_, condition)| condition.holds(&self.provided))
            .map(|(action, _)| PresetInit::new(action))
            .collect();
    }

    /// The init reaches each new engine once, when the session mode allows each action.
    fn apply_init(&mut self, app: &AppState) {
        let generation = app.generation.load(Acquire);
        if app.output.lock().unwrap().is_none() {
            return;
        }
        let mode = *app.mode.lock().unwrap();
        for init in &mut self.init {
            if let Err(e) = init.apply(generation, mode, |action| app.action(action)) {
                self.error = Some(e);
            }
        }
    }

    /// Keeps the page among the visible ones; the first one when it went away.
    fn follow_pages(&mut self) {
        let Some(preset) = &self.preset else { return };
        let visible = preset.visible_pages(&self.provided);
        if !self.page.is_some_and(|p| visible.contains(&p)) {
            self.page = visible.first().copied();
        }
        self.map_dirty = true;
    }

    /// Connects to the agent when curado has a grid to offer; the client then says who owns it.
    fn ensure_surface(&mut self) {
        use nu9ve_surface::{Client, Config, Event, Mode, Notice, Session};
        let wanted = self.wanted_link();
        if wanted == Link::None {
            if self.surface.is_some() {
                self.leave_agent();
            }
            return;
        }
        if wanted != self.link {
            // Grid ⇄ suite only: the map turns on or off; the connection stays.
            self.link = wanted;
            self.map_dirty = true;
        }
        if self.surface.is_some() {
            return;
        }
        let Some(folder) = nu9ve_surface::agent_folder() else {
            return;
        };
        let items = catalog(self.preset.as_ref());
        // The map is there before `hello`, so the agent opens the Launchpad for curado, or knows it
        // should not (§8).
        self.write_map();
        let ports = self.ports.clone();
        let mode = Arc::new(AtomicU8::new(DIRECT));
        let actions = Arc::new(ArrayQueue::new(256));
        let (m, queue) = (mode.clone(), actions.clone());
        let overflow = self.overflow.clone();
        let mut session = Session::new(suite::APP, None, items);
        // Opened hidden for a suite page action: no page until the window opens (§12.3, §7.1).
        if suite::start_hidden() {
            let _ = session.set_hidden(true);
        }
        let client = Client::start(Config::new(&folder), session, move |notice| match notice {
            // Before connecting: curado lets go of the Launchpad here, so the agent never
            // draws on a device curado still draws (§7.1).
            Notice::Mode(Mode::Agent) => {
                ports.lock().unwrap().close();
                m.store(AGENT, Release);
            }
            Notice::Mode(Mode::Waiting) => m.store(WAITING, Release),
            Notice::Mode(Mode::Direct) => m.store(DIRECT, Release),
            Notice::Event(Event::Action(action)) => {
                if queue.push(action).is_err() {
                    overflow.store(true, Relaxed);
                }
            }
            Notice::Event(_) => {}
        });
        self.surface = Some(Surface {
            client,
            actions,
            mode,
        });
    }

    /// Writes the plain map of the page shown where the agent reads it (§6, §11), when it changed.
    fn write_map(&mut self) {
        self.map_dirty = false;
        let Some(dir) = &self.controllers else {
            return;
        };
        let grid = self.link == Link::Grid;
        let others: Vec<curado_midi::DeviceMap> = self.claimed.iter().cloned().collect();
        let file = match (&self.preset, grid) {
            (Some(preset), true) => {
                self.routed = preset.routed(self.page, &self.provided);
                preset.map_file(self.page, &self.provided, &others)
            }
            // Only for the suite page: a map that is off, so the agent opens no device and gives
            // curado no page (§8).
            (preset, _) => {
                self.routed.clear();
                off_map(preset.as_ref(), self.page, &self.provided)
            }
        };
        let Ok(text) = serde_json::to_string_pretty(&file) else {
            return;
        };
        if self.written.as_deref() == Some(text.as_str()) {
            return;
        }
        let result = std::fs::create_dir_all(dir)
            .map_err(|e| e.to_string())
            .and_then(|()| {
                nu9ve_fs::atomic_write_with(
                    &dir.join(grid::MAP_FILE),
                    text.as_bytes(),
                    nu9ve_fs::SyncMode::Plain,
                )
                .map_err(|e| e.to_string())
            });
        match result {
            Ok(()) => self.written = Some(text),
            Err(e) => self.error = Some(format!("No pude escribir el mapa de curado: {e}")),
        }
    }

    fn scan(&mut self, app: &AppState) {
        let Some(profile) = self.preset.as_ref().map(|p| p.profile.clone()) else {
            return;
        };
        let Ok(input) = MidiInput::new("curado grid") else {
            return;
        };
        let names: Vec<String> = input
            .ports()
            .iter()
            .filter_map(|p| input.port_name(p).ok())
            .collect();
        let open = self.ports.lock().unwrap().port.clone();
        if let Some(port) = open {
            if !names.contains(&port) {
                self.ports.lock().unwrap().close();
                self.reset_hands(app);
                self.error = Some(format!("{port} se desconectó."));
            }
            return;
        }
        let Some(name) = names.iter().find(|n| profile.matches(n)).cloned() else {
            return;
        };
        if let Err(e) = self.open(input, &name) {
            self.ports.lock().unwrap().close();
            self.error = Some(e);
        }
    }

    fn open(&mut self, mut input: MidiInput, name: &str) -> Result<(), String> {
        let preset = self.preset.as_ref().ok_or("Sin preset")?;
        input.ignore(Ignore::All);
        let port = input
            .ports()
            .into_iter()
            .find(|p| input.port_name(p).ok().as_deref() == Some(name))
            .ok_or("Puerto MIDI no disponible")?;
        let out = MidiOutput::new("curado grid").map_err(|e| e.to_string())?;
        // The output port shares the input's name, or at least the profile's.
        let out_port = out
            .ports()
            .into_iter()
            .filter(|p| out.port_name(p).is_ok_and(|n| preset.profile.matches(&n)))
            .max_by_key(|p| out.port_name(p).ok().as_deref() == Some(name))
            .ok_or("El Launchpad no tiene salida para sus luces")?;
        let queue = self.queue.clone();
        let overflow = self.overflow.clone();
        let input = input
            .connect(
                &port,
                "curado grid input",
                move |_, data, _| {
                    if data.len() >= 3
                        && matches!(data[0] & 0xf0, 0x80 | 0x90 | 0xb0)
                        && queue
                            .push(Raw {
                                status: data[0],
                                number: data[1],
                                value: data[2],
                            })
                            .is_err()
                    {
                        overflow.store(true, Relaxed);
                    }
                },
                (),
            )
            .map_err(|e| e.to_string())?;
        let mut output = out
            .connect(&out_port, "curado grid lights")
            .map_err(|e| e.to_string())?;
        let mut board = LightBoard::new(preset.profile.clone()).with_batches(true);
        // Programmer layout, every light off; the first paint draws the page.
        for message in board.forget() {
            output.send(&message).map_err(|e| e.to_string())?;
        }
        for _ in 0..self.queue.capacity() {
            if self.queue.pop().is_none() {
                break;
            }
        }
        *self.ports.lock().unwrap() = Ports {
            input: Some(input),
            output: Some(output),
            board: Some(board),
            port: Some(name.to_string()),
        };
        self.error = None;
        self.follow_pages();
        self.reset_init();
        self.next_paint = 0;
        Ok(())
    }

    /// Reads presses (from the ports, or from the agent), sends actions and repaints. `local`
    /// takes what belongs to the interface.
    pub fn tick(&mut self, now: u64, app: &AppState, local: &dyn Fn(usize, &'static str, f64)) {
        if now >= self.next_scan {
            self.next_scan = now + SCAN_MS;
            if self.load_source() {
                self.release_all(app);
                self.follow_pages();
                self.reset_init();
                if let Some(s) = &self.surface {
                    s.client.set_catalog(catalog(self.preset.as_ref()));
                }
            }
            self.load_suite();
            self.ensure_surface();
            if self.enabled && self.owner() == Owner::Direct {
                self.scan(app);
            }
        }
        self.lost_input = self.overflow.swap(false, Relaxed);
        if self.lost_input {
            self.reset_hands(app);
            if let Some(surface) = &self.surface {
                for _ in 0..surface.actions.capacity() {
                    if surface.actions.pop().is_none() {
                        break;
                    }
                }
            }
            self.error = Some("Se perdieron mensajes MIDI. Vuelve a pulsar los pads.".into());
            return;
        }
        let owner = self.owner();
        if owner != self.owner_seen {
            // The device changed hands: nothing stays held across it.
            if self.owner_seen == Owner::Direct {
                self.reset_hands(app);
            } else {
                self.release_all(app);
            }
            self.owner_seen = owner;
            self.next_paint = 0;
        }
        if self.map_dirty && self.surface.is_some() {
            self.write_map();
        }
        // Every action from the agent, read whatever the grid's state: the suite page's go to their
        // commands (§12.3), the grid's wait for it below.
        let grid_actions: Vec<nu9ve_surface::Action> = {
            let mut grid_actions = Vec::new();
            for _ in 0..64 {
                let Some(action) = self.surface.as_ref().and_then(|s| s.actions.pop()) else {
                    break;
                };
                match suite::route(
                    &action.via,
                    &action.action,
                    suite::text(action.argument.as_ref()),
                ) {
                    Route::Grid => grid_actions.push(action),
                    Route::Suite(command) => self.suite_commands.push(command),
                    Route::Ignore => {}
                }
            }
            grid_actions
        };
        let mut pressed = false;
        match owner {
            Owner::Off | Owner::Waiting => return,
            Owner::Direct => {
                if self.ports.lock().unwrap().input.is_none() {
                    return;
                }
                self.apply_init(app);
                for _ in 0..64 {
                    let Some(raw) = self.queue.pop() else { break };
                    let Some(message) = Message::parse(&[raw.status, raw.number, raw.value]) else {
                        continue;
                    };
                    if !matches!(message.key.kind, Kind::Note | Kind::Cc) {
                        continue;
                    }
                    let control = self
                        .preset
                        .as_ref()
                        .and_then(|p| p.profile.control_by_key(message.key))
                        .map(|c| c.id.clone());
                    if let Some(control) = control {
                        self.press(&control, message.value > 0, app, local);
                        pressed = true;
                    }
                }
            }
            Owner::Agent => {
                if self.agent().0 {
                    self.apply_init(app);
                }
                for action in grid_actions {
                    let from_grid = self
                        .preset
                        .as_ref()
                        .is_some_and(|p| from_device(&action.device, &p.profile.id));
                    if !from_grid {
                        if self.class_actions.len() >= MAX_CLASS_ACTIONS {
                            self.class_actions.pop_front();
                        }
                        self.class_actions.push_back(ClassAction {
                            device: action.device,
                            control: action.control,
                            action: action.action,
                            argument: action.argument,
                            value: action.value,
                            delta: action.delta,
                        });
                        continue;
                    }
                    // A continuous action of the class catalog toggles 1 and 0 on each press:
                    // the grid only wants the press.
                    let tap = curado_midi::class::bundled().is_continuous(&action.action);
                    match action.value.filter(|_| !tap) {
                        // A momentary trigger: 1 down, 0 up (agent 0.5.2 and later).
                        Some(v) => self.press(&action.control, v > 0., app, local),
                        // An older agent sends the press alone: a tap.
                        None => {
                            self.press(&action.control, true, app, local);
                            self.press(&action.control, false, app, local);
                        }
                    }
                    pressed = true;
                }
            }
        }
        if pressed || now >= self.next_paint {
            self.next_paint = now + PAINT_MS;
            self.paint(app, owner);
        }
    }

    /// A control went down or up, with the modifiers held. The grid resolves it by the control,
    /// from the same file the agent's map came from, so a layer stays curado's.
    fn press(
        &mut self,
        id: &str,
        down: bool,
        app: &AppState,
        local: &dyn Fn(usize, &'static str, f64),
    ) {
        let Some(preset) = &self.preset else { return };
        let id = id.to_string();
        let is_shift = id == preset.shift;
        let is_delete = id == preset.delete;
        let is_click = preset.click.as_ref() == Some(&id);
        let page_button = preset
            .page_controls
            .iter()
            .position(|c| *c == id)
            .map(|i| preset.visible_pages(&self.provided).get(i).copied());
        let mapping = preset.find(self.page, &self.provided, &id).map(|m| {
            (
                m.pressed(self.mods).clone(),
                m.position,
                m.show,
                m.step_with(self.mods),
                m.held_with(self.mods),
            )
        });
        if is_shift || is_delete || is_click {
            let which = if is_shift {
                self.mods.shift = down;
                Mods::SHIFT
            } else if is_delete {
                self.mods.delete = down;
                Mods::DELETE
            } else {
                self.mods.click = down;
                Mods::CLICK
            };
            if !down {
                self.release_with(which, app);
            }
            return;
        }
        if let Some(page) = page_button {
            if let (true, Some(page)) = (down, page) {
                self.release_all(app);
                self.page = Some(page);
                self.map_dirty = true;
            }
            return;
        }
        if !down {
            self.held_with.remove(&id);
            if let Some(action) = self.held.remove(&id) {
                release(&action, app, &mut self.error);
            }
            return;
        }
        let Some((action, position, show, step, with)) = mapping else {
            return;
        };
        match with {
            Some(which) => self.held_with.insert(id.clone(), which),
            None => self.held_with.remove(&id),
        };
        match action.kind.as_str() {
            grid::PAGE_NEXT | grid::PAGE_PREVIOUS => {
                let step = if action.kind == grid::PAGE_NEXT {
                    1
                } else {
                    -1
                };
                self.step_page(step, app);
                return;
            }
            grid::MODE => {
                local(0, "mode", action.value);
                return;
            }
            grid::LOOP_MOVE => {
                let beats = app
                    .snapshot()
                    .and_then(|s| s.slots.get(action.slot).map(|d| d.loop_beats))
                    .filter(|&b| b > 0.)
                    .unwrap_or(4.)
                    .min(64.);
                self.error = app
                    .midi_action(engine(&action, beats * action.value).with_kind("beatJump"))
                    .err();
                return;
            }
            grid::TEMPO_RESET => {
                self.error = app.midi_action(engine(&action, 1.).with_kind("rate")).err();
                return;
            }
            // An older grid file's beat touch plays on the touch unit too, like `fx.touch`.
            grid::BEAT_TOUCH => {
                self.error = app
                    .midi_action(engine(&action, action.value).with_kind("fxTouch"))
                    .err();
                if self.error.is_none() {
                    self.held.insert(id, action);
                }
                return;
            }
            _ => {}
        }
        // An empty hot cue is saved by its press, so Shift is free for other things.
        let action = match action.kind.as_str() {
            "cue" if app.snapshot().is_some_and(|s| empty_cue(&s, &action)) => PresetAction {
                kind: "setCue".into(),
                ..action
            },
            _ => action,
        };
        let result = match (action.kind.as_str(), position) {
            (kind, Some(p)) => {
                let now = app
                    .snapshot()
                    .and_then(|s| View::from_snapshot(&s, false).travel(kind, action.slot));
                let value = match step {
                    Some(step) => stepped(step, p, now),
                    None => position_value(kind, p, show, now),
                };
                match crate::midi::continuous(kind, value, None) {
                    Some(value) => app.midi_action(engine(&action, value)),
                    None => Ok(()),
                }
            }
            (kind, _) if LIBRARY_KINDS.contains(&kind) => {
                local(action.slot, local_kind(kind), action.value);
                Ok(())
            }
            (kind, _) if crate::midi::is_toggle(kind) => {
                match app.toggled(&engine(&action, action.value)) {
                    Some(value) => app.midi_action(engine(&action, value)),
                    None => Ok(()),
                }
            }
            _ => app.midi_action(engine(&action, action.value)),
        };
        if result.is_ok() {
            if action.kind == "roll" {
                self.held
                    .retain(|_, a| a.slot != action.slot || a.kind != "roll");
            }
            self.held.insert(id, action);
        }
        self.error = result.err();
    }

    /// The next or previous shown page, round the end.
    fn step_page(&mut self, step: isize, app: &AppState) {
        let Some(preset) = &self.preset else { return };
        let visible = preset.visible_pages(&self.provided);
        if visible.is_empty() {
            return;
        }
        let at = self
            .page
            .and_then(|p| visible.iter().position(|&v| v == p))
            .unwrap_or(0) as isize;
        let next = visible[(at + step).rem_euclid(visible.len() as isize) as usize];
        self.release_all(app);
        self.page = Some(next);
        self.map_dirty = true;
    }

    /// Held pads end what they hold (roll, release FX) before the layout under them changes.
    /// A modifier was let go: what it held together with a pad ends now.
    fn release_with(&mut self, which: Mods, app: &AppState) {
        let ids: Vec<String> = self
            .held_with
            .iter()
            .filter(|(_, m)| **m == which)
            .map(|(id, _)| id.clone())
            .collect();
        for id in ids {
            self.held_with.remove(&id);
            if let Some(action) = self.held.remove(&id) {
                release(&action, app, &mut self.error);
            }
        }
    }

    fn release_all(&mut self, app: &AppState) {
        self.held_with.clear();
        for (_, action) in self.held.drain() {
            release(&action, app, &mut self.error);
        }
        self.mods = Mods::NONE;
    }

    /// The port is closed, but its held actions still belong to the live engine.
    fn reset_hands(&mut self, app: &AppState) {
        self.release_all(app);
        for _ in 0..self.queue.capacity() {
            if self.queue.pop().is_none() {
                break;
            }
        }
    }

    fn paint(&mut self, app: &AppState, owner: Owner) {
        let Some(preset) = &self.preset else { return };
        let mix = *app.mode.lock().unwrap() == session::Mode::Mix;
        let mut view = app
            .snapshot()
            .map(|s| View::from_snapshot(&s, mix))
            .unwrap_or_default();
        view.library = self.library;
        let wanted = lights(
            preset,
            self.page,
            &self.provided,
            &view,
            &self.held,
            self.mods,
        );
        match owner {
            Owner::Direct => {
                let mut ports = self.ports.lock().unwrap();
                let Ports { board, output, .. } = &mut *ports;
                let (Some(board), Some(output)) = (board, output) else {
                    return;
                };
                for message in board.update(&wanted) {
                    if let Err(e) = output.send(&message) {
                        self.error = Some(e.to_string());
                        break;
                    }
                }
            }
            Owner::Agent => {
                if let Some(s) = &self.surface {
                    s.client.update(states(&self.routed, &wanted));
                }
            }
            _ => {}
        }
    }
}

impl Drop for Grid {
    fn drop(&mut self) {
        self.leave_agent();
        self.ports.lock().unwrap().close();
    }
}

/// The map file while curado is linked only for the suite page: the grid's map, off, so the agent opens
/// no device for curado and gives it no page (surface §8, ADR-056).
fn off_map(
    preset: Option<&GridPreset>,
    page: Option<usize>,
    provided: &BTreeSet<String>,
) -> serde_json::Value {
    let mut file = preset.map_or_else(
        || serde_json::json!({"schemaVersion": 1, "devices": []}),
        |p| p.map_file(page, provided, &[]),
    );
    file["enabled"] = serde_json::Value::Bool(false);
    file
}

/// The catalog curado declares to the agent: every action a pad of the grid sends without a
/// modifier, the modifiers and the pages, as momentary triggers (value 1 down, 0 up), so a held
/// pad (a roll, a beat FX touch) ends on release and a modifier is held like a key.
///
/// The class layers come first (controller-map §7, ADR-054): curado's default catalog in its order,
/// which the agent's default logic walks, with the arguments it hands out. An id the grid shares
/// with them keeps the class's kind; a continuous one pressed on the grid is read as a tap.
fn catalog(preset: Option<&GridPreset>) -> Vec<nu9ve_surface::Item> {
    let Some(preset) = preset else {
        return suite::catalog();
    };
    let classes = curado_midi::class::bundled();
    let mut out: Vec<nu9ve_surface::Item> = classes
        .catalog
        .iter()
        .map(|i| {
            let group = i.id.split('.').next().unwrap_or("curado");
            let item = match i.kind {
                curado_midi::ItemKind::Continuous => {
                    nu9ve_surface::Item::continuous(&i.id, &i.id, group)
                }
                curado_midi::ItemKind::Trigger => {
                    nu9ve_surface::Item::trigger(&i.id, &i.id, group).momentary()
                }
            };
            i.arguments
                .iter()
                .fold(item, |item, a| item.argument(a.value.as_str(), &a.value))
        })
        .collect();
    let class_ids: BTreeSet<String> = out.iter().map(|i| i.id.clone()).collect();
    out.extend(
        preset
            .catalog()
            .into_iter()
            .filter(|id| !class_ids.contains(id))
            .map(|id| {
                let group = id.split('.').next().unwrap_or("curado").to_string();
                let title = preset
                    .pages
                    .iter()
                    .find(|p| id.strip_prefix(grid::PAGE_PREFIX) == Some(p.id.as_str()))
                    .map_or_else(|| id.clone(), |p| format!("Página {}", p.title));
                nu9ve_surface::Item::trigger(&id, &title, &group).momentary()
            }),
    );
    // The suite page's actions, plain triggers (§12.3).
    out.extend(suite::catalog());
    out
}

/// The states the agent draws: each routed control's light, as the state of its action and
/// argument. Two controls with one action and argument share a state, the first one's.
pub fn states(
    routed: &[grid::Routed],
    lights: &BTreeMap<String, Light>,
) -> Vec<nu9ve_surface::State> {
    let mut seen = BTreeSet::new();
    routed
        .iter()
        .filter(|r| {
            seen.insert((
                r.action.clone(),
                r.argument
                    .as_ref()
                    .map(|a| serde_json::Value::Object(a.clone()).to_string()),
            ))
        })
        .map(|r| {
            let light = lights.get(&r.control).copied().unwrap_or(Light::OFF);
            let state = if light.is_off() {
                ActionState::Off
            } else if light.dim {
                ActionState::Available
            } else {
                ActionState::Active
            };
            let s = nu9ve_surface::State::new(&r.action, state).light(light);
            match &r.argument {
                Some(a) => s.argument(nu9ve_surface::Argument::Object(a.clone())),
                None => s,
            }
        })
        .collect()
}

/// The agent names an open device `<profile>-<n>` (or `midi-<n>` without a profile).
fn from_device(device: &str, profile: &str) -> bool {
    device
        .strip_prefix(profile)
        .and_then(|rest| rest.strip_prefix('-'))
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// The interface's name for a kind it carries out, as the `'static` the event takes.
fn local_kind(kind: &str) -> &'static str {
    LIBRARY_KINDS
        .into_iter()
        .find(|k| *k == kind)
        .unwrap_or("listMove")
}

/// A hot cue that is not saved, on a deck with a track.
fn empty_cue(s: &Snapshot, action: &PresetAction) -> bool {
    s.slots.get(action.slot).is_some_and(|d| {
        d.duration > 0. && d.cues.get(action.value as usize).is_some_and(|&t| t <= 0.)
    })
}

fn engine(action: &PresetAction, value: f64) -> Action {
    Action {
        slot: action.slot,
        kind: action.kind.clone(),
        value,
    }
}

fn release(action: &PresetAction, app: &AppState, error: &mut Option<String>) {
    let mut press = engine(action, action.value);
    if press.kind == grid::BEAT_TOUCH {
        press.kind = "fxTouch".into();
    }
    if let Some(end) = crate::midi::End::for_press(&press) {
        if let Err(e) = app.end_midi(end) {
            *error = Some(e);
        }
    }
}

trait WithKind {
    fn with_kind(self, kind: &str) -> Self;
}
impl WithKind for Action {
    fn with_kind(mut self, kind: &str) -> Self {
        self.kind = kind.into();
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linked_only_for_the_suite_page_the_map_is_off_and_the_catalog_has_its_actions() {
        let lp = launchpad();
        let off = off_map(Some(&lp), None, &BTreeSet::new());
        assert_eq!(off["enabled"], false);
        assert_eq!(
            off["devices"],
            lp.map_file(None, &BTreeSet::new(), &[])["devices"]
        );
        assert_eq!(off_map(None, None, &BTreeSet::new())["enabled"], false);
        {
            let ids = |items: Vec<nu9ve_surface::Item>| -> Vec<String> {
                items.into_iter().map(|i| i.id).collect()
            };
            let with_grid = ids(catalog(Some(&lp)));
            assert!(with_grid.iter().any(|id| id == suite::PLAY));
            assert!(with_grid.iter().any(|id| id == suite::SHUFFLE));
            assert!(with_grid.len() > 2);
            assert_eq!(ids(catalog(None)), [suite::PLAY, suite::SHUFFLE]);
        }
    }

    fn launchpad() -> GridPreset {
        grid::bundled().into_iter().next().unwrap()
    }

    #[test]
    fn only_the_grid_s_own_device_presses_its_pads() {
        assert!(from_device(
            "novation-launchpad-pro-1",
            "novation-launchpad-pro"
        ));
        assert!(from_device(
            "novation-launchpad-pro-12",
            "novation-launchpad-pro"
        ));
        assert!(!from_device(
            "korg-nanokontrol2-1",
            "novation-launchpad-pro"
        ));
        assert!(!from_device("midi-1", "novation-launchpad-pro"));
        assert!(!from_device(
            "novation-launchpad-pro-mk3-1",
            "novation-launchpad-pro"
        ));
        assert!(!from_device(
            "novation-launchpad-pro",
            "novation-launchpad-pro"
        ));
    }

    #[test]
    fn the_catalog_puts_the_class_layers_first_and_keeps_every_grid_action() {
        let lp = launchpad();
        let items = catalog(Some(&lp));
        let classes = curado_midi::class::bundled();
        for (item, class) in items.iter().zip(&classes.catalog) {
            assert_eq!(item.id, class.id);
            assert_eq!(item.arguments.len(), class.arguments.len());
        }
        let ids: BTreeSet<&str> = items.iter().map(|i| i.id.as_str()).collect();
        assert_eq!(ids.len(), items.len(), "one item per id");
        for id in lp.catalog() {
            assert!(ids.contains(id.as_str()), "{id}");
        }
        let fader = items.iter().find(|i| i.id == "mixer.volume").unwrap();
        assert_eq!(fader.kind, nu9ve_surface::Kind::Continuous);
        let roll = items.iter().find(|i| i.id == "loop.roll").unwrap();
        assert!(roll.momentary, "a held pad still ends on release");
    }

    fn lit(lights: &BTreeMap<String, Light>, id: &str) -> Light {
        lights.get(id).copied().unwrap_or(Light::OFF)
    }

    #[test]
    fn the_library_page_lights_playlists_and_how_tracks_fit() {
        let lp = launchpad();
        let alone = BTreeSet::new();
        let page = lp.pages.iter().position(|p| p.id == "library");
        let mut view = View::default();
        view.library.playlists[0] = 2;
        view.library.playlists[1] = 1;
        view.library.tracks[0] = 2 | 8;
        view.library.tracks[1] = 4;
        view.library.tracks[2] = 1;
        view.library.sort = 1;
        let l = lights(&lp, page, &alone, &view, &HashMap::new(), Mods::NONE);
        let lit = |c: &str| lit(&l, c);
        // The playlist shown is bright, another one dim, no playlist dark.
        assert!(!lit("pad-1-1").dim && !lit("pad-1-1").is_off());
        assert!(lit("pad-1-2").dim);
        assert!(lit("pad-1-3").is_off());
        // Tracks take the color of how they fit; the selected one is bright.
        assert_eq!(lit("pad-3-1").color, Some(Color::Green));
        assert!(!lit("pad-3-1").dim);
        assert_eq!(lit("pad-3-2").color, Some(Color::Red));
        assert!(lit("pad-3-2").dim);
        assert_eq!(lit("pad-3-3").color, Some(Color::White));
        assert!(lit("pad-3-4").is_off());
        // Sorted by BPM: that pad lit, the key one dim.
        assert!(!lit("pad-7-5").dim);
        assert!(lit("pad-7-6").dim);
        // Shift shows the next sixteen playlists.
        let shifted = lights(&lp, page, &alone, &view, &HashMap::new(), Mods::SHIFT);
        assert!(super::tests::lit(&shifted, "pad-1-1").is_off());
    }

    #[test]
    fn the_deck_page_lights_what_the_engine_reports() {
        let lp = launchpad();
        let alone = BTreeSet::new();
        let page = lp.visible_pages(&alone).first().copied();
        let mut view = View::default();
        view.decks[0].loaded = true;
        view.decks[0].playing = true;
        view.decks[0].cues[0] = true;
        view.decks[0].looping = true;
        view.decks[0].loop_beats = 4.;
        view.decks[1].sync = true;
        view.crossfader = 0.;
        let held = HashMap::new();
        let l = lights(&lp, page, &alone, &view, &held, Mods::NONE);
        // Hot cue 1 is saved, bright pink; 2 is empty, dim white.
        assert_eq!(
            lit(&l, "pad-1-1"),
            Light::for_state(ActionState::Active, Color::Pink)
        );
        assert_eq!(
            lit(&l, "pad-1-2"),
            Light::for_state(ActionState::Available, Color::White)
        );
        // IN green and OUT red, bright while the deck loops.
        assert_eq!(
            lit(&l, "pad-4-1"),
            Light::for_state(ActionState::Active, Color::Green)
        );
        assert_eq!(
            lit(&l, "pad-4-6"),
            Light::for_state(ActionState::Available, Color::Red)
        );
        // Jumps of 4 purple around two rolls, yellow; the modes each their own color.
        assert_eq!(lit(&l, "pad-6-1").color, Some(Color::Purple));
        assert_eq!(lit(&l, "pad-6-2").color, Some(Color::Yellow));
        let modes: BTreeSet<_> = (1..=4)
            .map(|c| lit(&l, &format!("pad-7-{c}")).color)
            .collect();
        assert_eq!(modes.len(), 4);
        // Shift turns the loop pads yellow (roll) and the cues orange (loop cues); Click turns
        // the first cue row blue (FX touch) and the second orange (samples); Delete the cues red.
        let shifted = lights(&lp, page, &alone, &view, &held, Mods::SHIFT);
        assert_eq!(lit(&shifted, "pad-3-1").color, Some(Color::Yellow));
        assert_eq!(lit(&shifted, "pad-1-1").color, Some(Color::Orange));
        assert_eq!(lit(&shifted, "pad-4-1").color, Some(Color::Cyan));
        assert_eq!(lit(&shifted, "pad-6-1").color, Some(Color::Pink));
        let clicked = lights(&lp, page, &alone, &view, &held, Mods::CLICK);
        assert_eq!(lit(&clicked, "pad-1-1").color, Some(Color::Blue));
        // No sample is loaded: the sample pads under Click are dark.
        assert!(lit(&clicked, "pad-2-1").is_off());
        assert!(lit(&clicked, "left-2").color == Some(Color::Blue) && !lit(&clicked, "left-2").dim);
        let deleting = lights(&lp, page, &alone, &view, &held, Mods::DELETE);
        assert_eq!(lit(&deleting, "pad-1-1").color, Some(Color::Red));
        assert_eq!(lit(&deleting, "pad-3-1").color, Some(Color::Orange));
        // The 4-beat loop plays on deck A; deck B's same pad stays dim.
        assert!(!lit(&l, "pad-3-3").dim);
        assert!(lit(&l, "pad-3-7").dim);
        // Play on A, sync on B.
        assert!(!lit(&l, "pad-8-1").dim);
        assert!(lit(&l, "pad-8-5").dim);
        assert!(!lit(&l, "pad-7-5").dim);
        // The crossfader at A lights its first pad only.
        assert!(!lit(&l, "bottom-1").dim);
        assert!(lit(&l, "bottom-2").dim);
        // The page button of the shown page is bright, the other five dim, the rest dark.
        assert!(!lit(&l, "right-1").dim);
        assert!(lit(&l, "right-2").dim);
        assert!(lit(&l, "right-6").dim);
        assert!(lit(&l, "right-7").is_off());
        // Modifiers rest dim.
        assert!(lit(&l, "left-1").dim);
        assert_eq!(lit(&l, "left-4").color, Some(Color::Red));
    }

    #[test]
    fn a_held_pad_is_bright_and_a_mixer_takes_the_crossfader_away() {
        let lp = launchpad();
        let mixer: BTreeSet<String> = ["mixer".to_string()].into();
        let page = lp.visible_pages(&mixer).first().copied();
        let roll = lp.find(page, &mixer, "pad-5-1").unwrap().action.clone();
        let held: HashMap<String, PresetAction> = [("pad-5-1".to_string(), roll)].into();
        let l = lights(&lp, page, &mixer, &View::default(), &held, Mods::SHIFT);
        assert!(!lit(&l, "pad-5-1").dim);
        assert!(!lit(&l, "left-1").dim);
        assert_eq!(lit(&l, "bottom-1").color, Some(Color::Purple));
        assert!(lit(&l, "bottom-8").is_off());
    }

    #[test]
    fn every_grid_action_is_one_the_engine_or_the_interface_takes() {
        let lp = launchpad();
        for provided in [BTreeSet::new(), ["mixer".to_string()].into()] {
            for page in lp.visible_pages(&provided) {
                for m in lp.layer(Some(page), &provided) {
                    for action in [Some(&m.action)]
                        .into_iter()
                        .chain(
                            [&m.shift, &m.delete, &m.click].map(|l| l.as_ref().map(|l| &l.action)),
                        )
                        .flatten()
                    {
                        if LIBRARY_KINDS.contains(&action.kind.as_str())
                            || matches!(
                                action.kind.as_str(),
                                grid::MODE | grid::PAGE_NEXT | grid::PAGE_PREVIOUS
                            )
                        {
                            continue;
                        }
                        // The grid's own actions become these engine actions.
                        let sent: &[(&str, f64)] = match action.kind.as_str() {
                            grid::LOOP_MOVE => &[("beatJump", 4.), ("beatJump", -64.)],
                            grid::TEMPO_RESET => &[("rate", 1.)],
                            grid::BEAT_TOUCH => {
                                &[("fxTouch", action.value), ("fxTouchEnd", action.value + 1.)]
                            }
                            _ => &[],
                        };
                        if !sent.is_empty() {
                            for &(kind, value) in sent {
                                let a = engine(action, value).with_kind(kind);
                                assert!(a.validate().is_ok(), "{} {a:?}", m.control);
                            }
                            continue;
                        }
                        let value = match m.position {
                            Some(p) => crate::midi::continuous(&action.kind, p, None).unwrap(),
                            None => action.value,
                        };
                        let a = engine(action, value);
                        assert!(a.validate().is_ok(), "{} {a:?}", m.control);
                        if let Some((end, v)) = match action.kind.as_str() {
                            "roll" => Some(("rollEnd", 0.)),
                            "fxTouch" => Some(("fxTouchEnd", action.value + 1.)),
                            "releaseFx" => Some(("releaseEnd", 0.)),
                            _ => None,
                        } {
                            assert!(engine(action, v).with_kind(end).validate().is_ok());
                        }
                    }
                }
            }
        }
    }

    fn page(lp: &GridPreset, provided: &BTreeSet<String>, id: &str) -> Option<usize> {
        lp.visible_pages(provided)
            .into_iter()
            .find(|&p| lp.pages[p].id == id)
    }

    #[test]
    fn the_deck_page_kills_bands_and_lights_a_filter_away_from_the_centre() {
        let lp = launchpad();
        let alone = BTreeSet::new();
        let deck = page(&lp, &alone, "deck");
        let mut view = View::default();
        view.decks[0].low = 0.;
        view.decks[0].mid = 1.;
        view.decks[0].color = 0.4;
        view.decks[1].mid = 1.;
        let l = lights(&lp, deck, &alone, &view, &HashMap::new(), Mods::NONE);
        // LOW is killed on A, MID is not: the kill pads are LOW, MID, HI on row 5, low on the left.
        assert_eq!(
            lit(&l, "pad-5-1"),
            Light::for_state(ActionState::Active, Color::Red)
        );
        assert!(lit(&l, "pad-5-2").dim);
        // A's filter is off its centre, B's is at it.
        assert!(!lit(&l, "pad-5-4").dim);
        assert!(lit(&l, "pad-5-8").dim);
        // The kill sends the band to 0; pressed again where it is, back to the centre.
        assert_eq!(position_value("low", 0., Show::Point, Some(0.)), 0.5);
        // Shift on a quick loop rolls.
        let pad = lp.find(deck, &alone, "pad-3-1").unwrap();
        assert_eq!(pad.pressed(Mods::SHIFT).kind, "roll");
    }

    #[test]
    fn through_the_agent_every_routed_control_is_the_state_of_its_action() {
        let lp = launchpad();
        let alone = BTreeSet::new();
        let deck = page(&lp, &alone, "deck");
        let mut view = View::default();
        view.decks[0].loaded = true;
        view.decks[0].playing = true;
        view.decks[0].low = 0.;
        let routed = lp.routed(deck, &alone);
        let l = lights(&lp, deck, &alone, &view, &HashMap::new(), Mods::SHIFT);
        // Every routed control has a light of curado's: nothing the agent draws is left to it.
        assert!(
            routed.iter().all(|r| l.contains_key(&r.control)),
            "a routed control without a light"
        );
        let states = states(&routed, &l);
        let object = |v: serde_json::Value| match v {
            serde_json::Value::Object(o) => Some(nu9ve_surface::Argument::Object(o)),
            _ => None,
        };
        let find = |action: &str, argument: serde_json::Value| {
            let argument = object(argument);
            states
                .iter()
                .find(|s| s.action == action && s.argument == argument)
                .cloned()
                .unwrap_or_else(|| panic!("{action} {argument:?}"))
        };
        let color = |s: &nu9ve_surface::State| s.light.and_then(|l| l.color);
        // Play is on: bright green without a modifier, yellow (stutter) under Shift.
        let plain = super::states(
            &routed,
            &lights(&lp, deck, &alone, &view, &HashMap::new(), Mods::NONE),
        );
        let play = plain
            .iter()
            .find(|s| s.action == "deck.play_pause")
            .unwrap();
        assert_eq!(
            (play.state, color(play)),
            (ActionState::Active, Some(Color::Green))
        );
        let play = find("deck.play_pause", serde_json::json!({"deck": "a"}));
        assert_eq!(color(&play), Some(Color::Yellow));
        // Shift is held: lit, and the cues show their Shift color.
        assert_eq!(
            find(grid::SHIFT_ACTION, serde_json::Value::Null).state,
            ActionState::Active
        );
        let cue = find("deck.hot_cue", serde_json::json!({"deck": "a", "value": 7}));
        assert_eq!(color(&cue), Some(Color::Orange));
        // The LOW kill of A is at its pad: the position is in the argument.
        let kill = find(
            "mixer.eq_low",
            serde_json::json!({"deck": "a", "position": 0.0}),
        );
        assert_eq!(kill.state, ActionState::Active);
        // One state per action and argument: hot cue 1 is on two pads, once.
        let cue1 = object(serde_json::json!({"deck": "a", "value": 0}));
        assert_eq!(
            states
                .iter()
                .filter(|s| s.action == "deck.hot_cue" && s.argument == cue1)
                .count(),
            1
        );
        assert_eq!(
            find("surface.page.deck", serde_json::Value::Null).state,
            ActionState::Active
        );
    }

    #[test]
    fn the_interface_gets_the_shown_page_on_a_ten_by_ten_frame() {
        let lp = launchpad();
        let alone = BTreeSet::new();
        let shown = pads(&lp, page(&lp, &alone, "deck"), &alone);
        let at = |control: &str| shown.iter().find(|p| p.control == control).unwrap();
        let cue = at("pad-1-1");
        assert_eq!(
            (cue.row, cue.col, cue.color, cue.idle),
            (1, 1, "pink", Some("white"))
        );
        assert_eq!(cue.kind, "cue");
        assert_eq!(cue.shift.as_ref().unwrap().color, Some("orange"));
        assert_eq!(cue.click.as_ref().unwrap().kind, "fxTouch");
        assert_eq!(cue.delete.as_ref().unwrap().color, Some("red"));
        assert_eq!((at("top-5").row, at("top-5").col), (0, 5));
        assert_eq!((at("bottom-8").row, at("bottom-8").col), (9, 8));
        // Pads come row by row, left to right.
        assert!(shown
            .windows(2)
            .all(|w| (w[0].row, w[0].col) < (w[1].row, w[1].col)));
    }

    #[test]
    fn a_kill_or_the_filter_pad_toggles_with_the_centre_and_shift_steps() {
        let kill = |now: f32| position_value("low", 0., Show::Point, Some(now));
        // From the centre it kills; from a raised or killed band it comes back to the centre.
        assert_eq!(kill(0.5), 0.);
        assert_eq!(kill(0.7), 0.5);
        assert_eq!(kill(0.), 0.5);
        let filter = |now: f32| position_value("color", 0.2, Show::Away, Some(now));
        assert_eq!(filter(0.5), 0.2);
        assert_eq!(filter(0.8), 0.5);
        assert_eq!(filter(0.2), 0.5);
        // Steps move from where the control is, within its travel.
        let up = grid::Step {
            by: 0.0625,
            toward: false,
        };
        let down = grid::Step { by: -0.0625, ..up };
        assert_eq!(stepped(up, 0., Some(0.)), 0.0625);
        assert_eq!(stepped(down, 0., Some(0.)), 0.);
        assert_eq!(stepped(up, 0., Some(1.)), 1.);
        // Toward the pad: up from below, down from above, never past it.
        let fine = grid::Step {
            by: 1. / 32.,
            toward: true,
        };
        assert_eq!(stepped(fine, 1., Some(0.5)), 0.5 + 1. / 32.);
        assert_eq!(stepped(fine, 0., Some(0.5)), 0.5 - 1. / 32.);
        assert_eq!(stepped(fine, 0.51, Some(0.5)), 0.51);
        // The Deck page's kills and filter carry the steps on Shift (up) and Delete (down).
        let lp = launchpad();
        let alone = BTreeSet::new();
        let deck = page(&lp, &alone, "deck");
        for control in ["pad-5-1", "pad-5-3", "pad-5-4", "pad-5-8"] {
            let m = lp.find(deck, &alone, control).unwrap();
            assert_eq!(
                m.step_with(Mods::SHIFT).map(|s| s.by),
                Some(0.0625),
                "{control}"
            );
            assert_eq!(
                m.step_with(Mods::DELETE).map(|s| s.by),
                Some(-0.0625),
                "{control}"
            );
            assert_eq!(m.step_with(Mods::NONE), None);
        }
    }

    #[test]
    fn a_mixing_column_lights_as_a_bar_up_to_where_the_engine_is() {
        let lp = launchpad();
        let alone = BTreeSet::new();
        let mix = page(&lp, &alone, "mix");
        let mut view = View::default();
        view.decks[0].gain = 1.5 * 4. / 7.;
        let l = lights(&lp, mix, &alone, &view, &HashMap::new(), Mods::NONE);
        // Deck A's volume column: the bottom five pads (positions 0..4/7) are lit, the rest dim.
        assert!(!lit(&l, "pad-8-1").dim);
        assert!(!lit(&l, "pad-4-1").dim);
        assert!(lit(&l, "pad-3-1").dim);
        assert!(lit(&l, "pad-1-1").dim);
    }

    #[test]
    fn a_sample_pad_is_dark_until_loaded_and_bright_while_it_sounds() {
        let lp = launchpad();
        let alone = BTreeSet::new();
        let sampler = page(&lp, &alone, "sampler");
        let pad = |slot: usize| {
            lp.layer(sampler, &alone)
                .find(|m| m.action.kind == "trigger" && m.action.slot == slot)
                .map(|m| m.control.clone())
                .unwrap()
        };
        let mut view = View::default();
        view.samples[0].loaded = true;
        view.samples[1] = SampleView {
            loaded: true,
            playing: true,
        };
        let l = lights(&lp, sampler, &alone, &view, &HashMap::new(), Mods::NONE);
        assert!(lit(&l, &pad(2)).dim);
        assert!(!lit(&l, &pad(3)).dim);
        assert!(lit(&l, &pad(4)).is_off());
    }

    #[test]
    fn a_crossfader_pad_sets_its_place_and_the_lit_middle_returns_to_centre() {
        let x = |p: f64, now: f32| position_value("crossfader", p, Show::Bar, Some(now));
        assert_eq!(x(0., 0.5), 0.);
        assert_eq!(x(1., 0.), 1.);
        let third = 3. / 7.;
        assert_eq!(x(third, 0.), third);
        assert_eq!(x(third, third as f32), 0.5);
        // Any lit pad of a centred control, an end too, pressed again returns it to centre.
        assert_eq!(x(0., 0.), 0.5);
        // A kill on a centred band is a point at 0: pressed again it returns to centre.
        assert_eq!(position_value("low", 0., Show::Point, Some(0.)), 0.5);
        // A level that is not centred stays where it was set.
        assert_eq!(position_value("gain", 1., Show::Bar, Some(1.)), 1.);
        assert_eq!(position_value("gain", 0.5, Show::Bar, None), 0.5);
    }
}

#[cfg(test)]
mod live_grid {
    use super::*;
    #[test]
    fn a_page_change_disable_and_lost_port_end_a_real_roll() {
        crate::test_player::mixing(|app, r| {
            let mut g = Grid::new(true);
            let local = |_: usize, _: &'static str, _: f64| {};
            for reason in 0..4 {
                g.enabled = true;
                g.page = None;
                g.follow_pages();
                g.press("pad-6-2", true, app, &local);
                r.render(&mut [0_f32; 512], 2);
                assert!(app.snapshot().unwrap().slots[0].rolling);
                match reason {
                    0 => g.step_page(1, app),
                    1 => g.reset_hands(app),
                    2 => {
                        g.next_scan = u64::MAX;
                        g.overflow.store(true, Relaxed);
                        g.tick(0, app, &local);
                        assert!(g.lost_input);
                    }
                    _ => g.set_enabled(false, app),
                }
                r.render(&mut [0_f32; 512], 2);
                assert!(!app.snapshot().unwrap().slots[0].rolling);
                assert!(g.held.is_empty());
                assert_eq!(app.input.take()[0].kind, "roll");
            }
        });
    }
}
