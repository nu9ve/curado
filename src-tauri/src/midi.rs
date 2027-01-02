//! MIDI ports, learning and dispatch. `nu9ve-midi` reads the hardware; `curado-midi` maps
//! its control IDs to curado actions. See docs/MIDI.md.

use crate::{grid, session, AppState};
use crossbeam_queue::ArrayQueue;
use curado_audio::Action;
use curado_midi::class::{self, ClassBinding};
use curado_midi::detect::{Detected, Explorer, Seen, Want};
use curado_midi::grid::is_grid_port;
use curado_midi::input::{combine_cc14, normalize, Gate, Mode};
use curado_midi::message::{Key, Kind, Message};
use curado_midi::preset::{self, Named, Preset, PresetAction};
use curado_midi::{default_tolerance, DeviceClass, Discovery, Pickups};
use midir::{Ignore, MidiInput, MidiInputConnection};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::{
    atomic::{
        AtomicU64,
        Ordering::{Acquire, Relaxed},
    },
    Arc, Mutex,
};
use std::time::Instant;
use tauri::Emitter;

/// A mapping from one control to one action. It is stored, and sent to the interface, as a
/// command id with its argument (ADR-055); one read in the old `{slot, kind, value}` shape is
/// converted, and one no command fits is kept, unavailable, with what it was.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(from = "Stored", into = "Stored")]
pub struct Binding {
    pub device: String,
    /// 0x90 note, 0xB0 CC, 0xE0 pitch bend.
    pub status: u8,
    pub channel: u8,
    pub number: u8,
    /// What it sends. Meaningless, and never sent, while `unavailable`.
    pub action: Action,
    /// The CC with the low 7 bits of a 14-bit control.
    pub lsb: Option<u8>,
    pub mode: Mode,
    pub invert: bool,
    /// Relative: what one step is worth. Seconds for `jog`, rows for `listMove`, else 0–1.
    pub scale: Option<f64>,
    /// Absolute: how far a lone message has to move (of 0–1) to count.
    pub deadband: Option<f64>,
    /// Tempo: ± around 1.
    pub range: Option<f64>,
    /// The control's name on the hardware, from a preset.
    pub label: Option<String>,
    /// The preset this came from; `None` when learned.
    pub preset: Option<String>,
    /// Kept but never acted on: no command fits what it was.
    pub unavailable: Option<Unavailability>,
}

/// A binding curado keeps without acting on it, and why (ADR-055).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Unavailability {
    pub reason: preset::Unavailable,
    /// The action as it was stored: the old `{slot, kind, value}`, or `{action, argument}`.
    pub was: Value,
}

/// A binding as the `midi` setting and the interface hold it.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Stored {
    device: String,
    status: u8,
    channel: u8,
    number: u8,
    /// A command id; in the old shape, `{slot, kind, value}`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    action: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    argument: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    unavailable: Option<Unavailability>,
    #[serde(default)]
    lsb: Option<u8>,
    #[serde(default)]
    mode: Mode,
    #[serde(default)]
    invert: bool,
    #[serde(default)]
    scale: Option<f64>,
    #[serde(default)]
    deadband: Option<f64>,
    #[serde(default)]
    range: Option<f64>,
    #[serde(default)]
    label: Option<String>,
    #[serde(default)]
    preset: Option<String>,
}

fn engine_action(action: PresetAction) -> Action {
    Action {
        slot: action.slot,
        kind: action.kind,
        value: action.value,
    }
}

/// What a stored action sends, or why it cannot be sent.
fn read_action(action: Option<Value>, argument: Option<Value>) -> Result<Action, Unavailability> {
    let unavailable = |reason, was| Unavailability { reason, was };
    match action {
        Some(Value::String(id)) => {
            let argument = argument.unwrap_or_else(|| Value::Object(Default::default()));
            let was = serde_json::json!({ "action": id, "argument": argument });
            let named = serde_json::from_value(argument)
                .map(|argument| Named {
                    action: id.clone(),
                    argument,
                })
                .map_err(|_| unavailable(preset::Unavailable::ArgumentDoesNotFit, was.clone()))?;
            preset::binding_action(&named)
                .map(engine_action)
                .map_err(|reason| unavailable(reason, was))
        }
        // The shape before ADR-055: converted as it is read.
        Some(old @ Value::Object(_)) => {
            let Ok(action) = serde_json::from_value::<Action>(old.clone()) else {
                return Err(unavailable(preset::Unavailable::Unreadable, old));
            };
            preset::binding_command(&PresetAction {
                slot: action.slot,
                kind: action.kind,
                value: action.value,
            })
            .and_then(|named| preset::binding_action(&named))
            .map(engine_action)
            .map_err(|reason| unavailable(reason, old))
        }
        other => Err(unavailable(
            preset::Unavailable::Unreadable,
            other.unwrap_or(Value::Null),
        )),
    }
}

impl From<Stored> for Binding {
    fn from(stored: Stored) -> Self {
        let (action, unavailable) = match stored.unavailable {
            Some(kept) => (None, Some(kept)),
            None => match read_action(stored.action, stored.argument) {
                Ok(action) => (Some(action), None),
                Err(kept) => (None, Some(kept)),
            },
        };
        Binding {
            device: stored.device,
            status: stored.status,
            channel: stored.channel,
            number: stored.number,
            action: action.unwrap_or(Action {
                slot: 0,
                kind: String::new(),
                value: 0.,
            }),
            lsb: stored.lsb,
            mode: stored.mode,
            invert: stored.invert,
            scale: stored.scale,
            deadband: stored.deadband,
            range: stored.range,
            label: stored.label,
            preset: stored.preset,
            unavailable,
        }
    }
}

impl From<Binding> for Stored {
    fn from(binding: Binding) -> Self {
        let named = match binding.unavailable {
            Some(kept) => Err(kept),
            None => {
                let was = serde_json::to_value(&binding.action).unwrap_or(Value::Null);
                preset::binding_command(&PresetAction {
                    slot: binding.action.slot,
                    kind: binding.action.kind,
                    value: binding.action.value,
                })
                .map_err(|reason| Unavailability { reason, was })
            }
        };
        let (action, argument, unavailable) = match named {
            Ok(named) => (
                Some(Value::String(named.action)),
                serde_json::to_value(named.argument).ok(),
                None,
            ),
            Err(kept) => (None, None, Some(kept)),
        };
        Stored {
            device: binding.device,
            status: binding.status,
            channel: binding.channel,
            number: binding.number,
            action,
            argument,
            unavailable,
            lsb: binding.lsb,
            mode: binding.mode,
            invert: binding.invert,
            scale: binding.scale,
            deadband: binding.deadband,
            range: binding.range,
            label: binding.label,
            preset: binding.preset,
        }
    }
}

/// The key that keeps the `midi` setting as it was before ADR-055 rewrote it.
pub const BINDINGS_BEFORE_COMMANDS: &str = "midi-before-commands";

/// The saved bindings, with any in the old shape converted (ADR-055). The first time an old
/// shape is read, the setting as it was is copied to [`BINDINGS_BEFORE_COMMANDS`] and only
/// then rewritten; an entry that does not read at all leaves the setting as it is.
pub fn load_bindings(db: &crate::Database) -> Vec<Binding> {
    let Some(raw) = db.setting::<Value>("midi") else {
        return Vec::new();
    };
    let entries = raw.as_array().cloned().unwrap_or_default();
    let read: Vec<_> = entries
        .iter()
        .map(|entry| serde_json::from_value::<Binding>(entry.clone()))
        .collect();
    let bindings: Vec<Binding> = read
        .iter()
        .filter_map(|b| b.as_ref().ok())
        .cloned()
        .collect();
    let old = entries
        .iter()
        .any(|entry| entry.get("action").is_some_and(Value::is_object));
    if old
        && db.save(BINDINGS_BEFORE_COMMANDS, &raw).is_ok()
        && read.iter().all(Result::is_ok)
        && raw.is_array()
    {
        let _ = db.save("midi", &bindings);
    }
    bindings
}

impl Binding {
    fn key(&self) -> Option<Key> {
        Some(Key {
            kind: Kind::from_status(self.status)?,
            channel: self.channel,
            number: self.number,
        })
    }
    fn from_preset(device: &str, preset: &Preset) -> Vec<Self> {
        preset
            .mapped()
            .map(|(control, mapping)| {
                let action = &mapping.action;
                let key = control.key();
                Binding {
                    device: device.into(),
                    status: key.kind.status(),
                    channel: key.channel,
                    number: key.number,
                    action: Action {
                        slot: action.slot,
                        kind: action.kind.clone(),
                        value: action.value,
                    },
                    lsb: control.lsb,
                    mode: control.mode,
                    invert: mapping.invert,
                    scale: mapping.scale,
                    deadband: mapping.deadband.or(control.deadband),
                    range: mapping.range,
                    label: Some(control.label.clone()),
                    preset: Some(preset.profile.id.clone()),
                    unavailable: None,
                }
            })
            .collect()
    }
    fn fader_range(&self, ranges: &session::TempoRanges) -> Option<f64> {
        if self.preset.as_deref() == Some("pioneer-ddj-sb")
            && self.action.kind == "rate"
            && self.action.slot < 2
        {
            return Some(ranges.get(self.action.slot));
        }
        self.range
    }
    fn button_kind(&self) -> &str {
        if self.preset.as_deref() == Some("pioneer-ddj-sb") && self.action.kind == "loopBeats" {
            "toggleLoopBeats"
        } else {
            &self.action.kind
        }
    }
    /// A control the class layers drive on the chosen port (direct mode, ADR-054). Never saved.
    fn from_class(device: &str, c: &ClassBinding) -> Self {
        Binding {
            device: device.into(),
            status: c.key.kind.status(),
            channel: c.key.channel,
            number: c.key.number,
            action: Action {
                slot: c.action.slot,
                kind: c.action.kind.clone(),
                value: c.action.value,
            },
            lsb: c.lsb,
            mode: c.mode,
            invert: false,
            scale: None,
            deadband: c.deadband,
            range: None,
            label: Some(c.label.clone()),
            preset: None,
            unavailable: None,
        }
    }
    fn learned(device: &str, d: &Detected, action: Action) -> Self {
        let scale = match d.mode {
            Mode::Relative { .. } => Some(match action.kind.as_str() {
                "jog" => JOG_SECONDS,
                "listMove" => 1.,
                _ => 1. / 128.,
            }),
            _ => None,
        };
        Binding {
            device: device.into(),
            status: d.key.kind.status(),
            channel: d.key.channel,
            number: d.key.number,
            action,
            lsb: d.lsb,
            mode: d.mode,
            invert: false,
            scale,
            deadband: None,
            range: None,
            label: None,
            preset: None,
            unavailable: None,
        }
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PresetInfo {
    pub id: String,
    pub name: String,
    pub vendor: String,
    pub controls: usize,
    pub mapped: usize,
    pub notes: Vec<String>,
    /// What it brings to a set-up: `mixer` sends the grid's mixing elsewhere.
    pub provides: Vec<String>,
}
impl From<&Preset> for PresetInfo {
    fn from(p: &Preset) -> Self {
        Self {
            id: p.profile.id.clone(),
            name: p.profile.name.clone(),
            vendor: p.profile.vendor.clone(),
            controls: p.profile.controls.len(),
            mapped: p.mapped().count(),
            notes: p.notes.clone(),
            provides: p.provides.clone(),
        }
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MidiPort {
    pub name: String,
    pub preset: Option<PresetInfo>,
    /// curado drives it by itself as a grid; it is not chosen as the input.
    pub grid: bool,
}

/// What the interface sees 20 times a second. Bindings and the explored controls are read on
/// request (`midi_bindings`, `midi_seen`): a preset has a hundred of them.
#[derive(Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MidiStatus {
    pub connected: Option<String>,
    /// Connected again whenever it is plugged in.
    pub remembered: Option<String>,
    #[serde(skip_serializing)]
    pub bindings: Vec<Binding>,
    pub bindings_version: u64,
    /// Bindings for the connected device.
    pub mapped: usize,
    /// The bundled preset for the connected device, if there is one.
    pub preset: Option<PresetInfo>,
    pub learning: Option<Action>,
    /// What the last learn found and bound.
    pub learned: Option<Detected>,
    /// The last gesture seen while not learning.
    pub detected: Option<Detected>,
    /// While listening for controls that move by themselves.
    pub baseline_left_ms: Option<u64>,
    /// Controls found moving by themselves.
    pub noisy: Vec<Key>,
    pub last_message: Option<String>,
    pub error: Option<String>,
    pub dropped: u64,
    pub tempo_pickup: [bool; 2],
    pub grid: grid::GridStatus,
    /// The class the chosen port is mapped by when nothing of the person's covers a control, and
    /// how many controls that gives it here (direct mode, controller-map §7, ADR-054). `None` with a
    /// preset, or while the nu9ve agent maps classes for curado.
    pub class: Option<DeviceClass>,
    pub class_mapped: usize,
}
impl MidiStatus {
    fn add_defaults(&mut self, device: &str, preset: &Preset) -> bool {
        if self.bindings.iter().any(|binding| binding.device == device) {
            return false;
        }
        self.bindings.extend(Binding::from_preset(device, preset));
        true
    }

    pub(crate) fn changed_bindings(&mut self) {
        self.bindings_version += 1;
        self.mapped = match &self.connected {
            Some(device) => self.bindings.iter().filter(|b| &b.device == device).count(),
            None => 0,
        };
    }
}

#[derive(Clone, Copy)]
struct Raw {
    status: u8,
    number: u8,
    value: u8,
}

/// A local action for the interface: the list belongs to it, not to the engine.
#[derive(Clone, Serialize)]
struct Local {
    slot: usize,
    kind: &'static str,
    value: f64,
}

/// One jog step, in seconds of music, until a controller says otherwise: 720 steps a turn of
/// a record at 33⅓.
const JOG_SECONDS: f64 = 1.8 / 720.;
/// A jog turned without touching the top bends the tempo: this much bend per second of music
/// the step is worth, so 0.04 for one DDJ-SB step.
const BEND_PER_SECOND: f64 = 16.;
/// The bend lets go when the jog stops sending.
const BEND_HOLD_MS: u64 = 60;
/// How often curado looks for a remembered controller, or notices it gone.
const SCAN_MS: u64 = 2000;
const BASELINE_MS: u64 = 3000;

/// The MIDI worker submits to the engine first. Only telemetry talks to the HUD.
/// Losing a flash is preferable to delaying a command.
#[derive(Default)]
pub(crate) struct Input {
    flashes: Mutex<Vec<Action>>,
    // One per held target, only when the audio command queue was full.
    pending: Mutex<HashMap<End, u64>>,
}

impl Input {
    fn record(&self, action: Action) {
        let Ok(mut batch) = self.flashes.try_lock() else {
            return;
        };
        let same = |other: &Action| {
            other.slot == action.slot
                && other.kind == action.kind
                && (other.value == action.value
                    || continuous(&action.kind, 0., None).is_some()
                    || matches!(action.kind.as_str(), "jogMove" | "jogBend"))
        };
        if let Some(i) = batch.iter().position(same) {
            batch.remove(i);
        } else if batch.len() == 8 {
            batch.remove(0);
        }
        batch.push(action);
    }

    pub fn take(&self) -> Vec<Action> {
        std::mem::take(&mut *self.flashes.lock().unwrap())
    }
}

impl AppState {
    /// A lost note-off must never become a permanent roll or scratch. Ends are
    /// valid even after switching to Player, and never start or load anything.
    fn try_end(&self, end: End, generation: u64) -> Result<(), String> {
        let output = self.output.lock().unwrap();
        let Some(out) = output.as_ref() else {
            return Ok(());
        };
        if out.handle.failed() || self.generation.load(Acquire) != generation {
            return Ok(());
        }
        out.handle.control(end.0, end.action().validate()?)
    }

    pub(crate) fn end_midi(&self, end: End) -> Result<(), String> {
        let generation = self.generation.load(Acquire);
        let result = self.try_end(end, generation);
        let mut pending = self.input.pending.lock().unwrap();
        if result.is_err() {
            pending.insert(end, generation);
        } else {
            pending.remove(&end);
        }
        result
    }

    fn retry_midi_ends(&self) {
        self.input
            .pending
            .lock()
            .unwrap()
            .retain(|end, generation| self.try_end(*end, *generation).is_err());
    }

    pub(crate) fn midi_action(&self, action: Action) -> Result<(), String> {
        self.action(action.clone())?;
        if let Some(end) = End::for_press(&action) {
            // A more recent press on this voice supersedes an unsent end.
            self.input.pending.lock().unwrap().remove(&end);
        }

        self.input.record(action);
        Ok(())
    }
}

/// Only the last pad to start a roll owns that roll. Touch voices are independent.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct End(usize, &'static str, u8);

impl End {
    pub(crate) fn for_press(action: &Action) -> Option<Self> {
        let slot = action.slot;
        Some(match action.kind.as_str() {
            "roll" => Self(slot, "rollEnd", 0),
            "releaseFx" if matches!(action.value, 5. | 7.) => Self(slot, "releaseEnd", 0),
            "fxTouch" => Self(slot, "fxTouchEnd", (action.value as u8).checked_add(1)?),
            "jogTouch" if slot < 2 => Self(slot, "jogTouch", 0),
            "jogBend" => Self(slot, "jogBend", 0),
            _ => return None,
        })
    }

    fn action(self) -> Action {
        Action {
            slot: self.0,
            kind: self.1.into(),
            value: self.2.into(),
        }
    }
}

pub struct Midi {
    pub state: Arc<Mutex<MidiStatus>>,
    next_grid_status: u64,
    queue: Arc<ArrayQueue<Raw>>,
    dropped: Arc<AtomicU64>,
    connection: Option<MidiInputConnection<()>>,
    /// For list actions; set once the app runs.
    pub app: Option<tauri::AppHandle>,
    pub grid: grid::Grid,
    clock: Instant,
    explorer: Explorer,
    /// The high half of each 14-bit control, waiting for its low half.
    msb: HashMap<(u8, u8), u16>,
    held_toggles: HashSet<Key>,
    held: HashMap<End, Key>,
    bindings_seen: u64,
    agent_seen: bool,
    tempo_pickups: Pickups<Key, TempoContext>,
    gates: HashMap<(u8, u8, u8), Gate>,
    /// Position of a relative encoder bound to a parameter with ends.
    positions: HashMap<(u8, u8, u8), f64>,
    touched: [bool; 2],
    bend_until: [Option<u64>; 2],
    next_scan: u64,
    init: Vec<PresetInit>,
    /// Direct mode of the class layers (ADR-054): what they drive on the chosen port while the
    /// agent does not serve curado, and what a port no profile names has sent so far.
    class_bindings: Vec<Binding>,
    discovery: Discovery,
    discovering: bool,
    discovery_changes: u64,
    class_signature: Option<(Option<String>, u64, u64, bool)>,
    /// A stand-in address for each device control the agent routes by class, so an endless
    /// knob keeps its own position.
    agent_controls: HashMap<String, (u8, u8)>,
}

/// The stand-in addresses of agent controls start above the 16 MIDI channels.
const AGENT_CHANNELS: u8 = 16;
const MAX_AGENT_CONTROLS: usize = 128 * 64;

#[derive(Clone, Copy, PartialEq)]
struct TempoContext {
    generation: u64,
    revision: u64,
    range: f64,
    slot: usize,
    invert: bool,
}

pub(crate) struct PresetInit {
    action: Action,
    generation: Option<u64>,
}

impl PresetInit {
    pub(crate) fn new(action: &PresetAction) -> Self {
        Self {
            action: Action {
                slot: action.slot,
                kind: action.kind.clone(),
                value: action.value,
            },
            generation: None,
        }
    }

    pub(crate) fn apply(
        &mut self,
        generation: u64,
        mode: session::Mode,
        send: impl FnOnce(Action) -> Result<(), String>,
    ) -> Result<(), String> {
        if self.generation != Some(generation) && mode.allows(&self.action) {
            send(self.action.clone())?;
            self.generation = Some(generation);
        }
        Ok(())
    }
}

/// On/off controls: the engine takes the state to set, and a button only knows it was pressed.
pub(crate) fn is_toggle(kind: &str) -> bool {
    matches!(
        kind,
        "slip"
            | "rollSlip"
            | "reverse"
            | "beatFxOn"
            | "sync"
            | "keyLock"
            | "channelCue"
            | "quantize"
            | "masterCue"
            | "autoGain"
            | "fxSlot1On"
            | "fxSlot2On"
            | "fxSlot3On"
    )
}
/// The value that flips a toggle from what the engine reports now.
pub fn flipped(snapshot: &curado_audio::Snapshot, action: &Action) -> Option<f64> {
    let slot = || snapshot.slots.get(action.slot);
    let on = match action.kind.as_str() {
        "slip" => slot()?.slip,
        "rollSlip" => slot()?.roll_slip,
        "reverse" => slot()?.reverse,
        "beatFxOn" => snapshot.beat_fx.get(action.slot)?.on,
        "sync" => slot()?.sync,
        "keyLock" => slot()?.tuning.key_lock,
        "channelCue" => slot()?.cue,
        "quantize" => slot()?.quantize,
        "masterCue" => snapshot.cue_master,
        "autoGain" => snapshot.auto_gain,
        "fxSlot1On" | "fxSlot2On" | "fxSlot3On" => {
            let slot = usize::from(action.kind.as_bytes()[6] - b'1');
            snapshot.fx_slots.get(action.slot)?.slots.get(slot)?.on
        }
        _ => return None,
    };
    Some(if on { 0. } else { 1. })
}
/// The engine value for a continuous action at `x` of its travel, or `None` for one that is not.
pub fn continuous(kind: &str, x: f64, range: Option<f64>) -> Option<f64> {
    Some(match kind {
        "gain" | "sampler" => x * 1.5,
        // Unity at the centre detent.
        "low" | "mid" | "high" | "trim" => x * 2.,
        "rate" => 1. + (x * 2. - 1.) * range.unwrap_or(0.2).clamp(0.01, 0.5),
        "color" => (x * 2. - 1.).clamp(-1., 1.),
        "master" | "crossfader" | "filter" | "echo" | "highPass" | "colorParam" | "beatFxDepth"
        | "fxSlotsDepth" | "fxTouchDepth" | "cueMix" | "cueLevel" => x,
        _ => return None,
    })
}
/// The action a command learned from the interface sends, if a control may be learned for it.
pub fn learn_action(command: &Named) -> Result<Action, String> {
    let action = preset::binding_action(command)
        .map(engine_action)
        .map_err(|_| "Control o valor inválido".to_string())?;
    validate_target(&action)?;
    Ok(action)
}

/// What a control may be learned for: an engine action, or one of MIDI's own (the jog, which
/// scratches or bends depending on touch, and the list, which belongs to the interface).
pub fn validate_target(action: &Action) -> Result<(), String> {
    match action.kind.as_str() {
        "jog" if action.slot < 2 => Ok(()),
        "listMove" if action.value != 0. && action.value.abs() <= 64. => Ok(()),
        "listLoad" if action.slot < 2 => Ok(()),
        "jog" | "listMove" | "listLoad" => Err("Control o valor inválido".into()),
        _ => action.validate().map(|_| ()),
    }
}
// The stock profile predates this address. An explicit binding wins over this default.
// Pioneer DDJ-SB List of MIDI messages v1.00 lists SHIFT + KEY LOCK as 9n 60.
fn ddj_sb_tempo_range_slot(state: &MidiStatus, key: Key) -> Option<usize> {
    (key.kind == Kind::Note
        && key.number == 0x60
        && key.channel < 2
        && state.bindings.iter().any(|binding| {
            state.connected.as_ref() == Some(&binding.device)
                && binding.preset.as_deref() == Some("pioneer-ddj-sb")
                && binding.channel == key.channel
                && binding.unavailable.is_none()
                && binding.action.kind == "keyLock"
        }))
    .then_some(key.channel as usize)
}

/// Which kind of control learning should prefer for an action.
/// The controls the person's bindings read on a port, an LSB half included.
fn saved_keys(bindings: &[Binding], port: &str) -> BTreeSet<Key> {
    bindings
        .iter()
        .filter(|b| b.device == port)
        .flat_map(|b| {
            let lsb = b.lsb.map(|lsb| Key {
                kind: Kind::Cc,
                channel: b.channel,
                number: lsb,
            });
            b.key().into_iter().chain(lsb)
        })
        .collect()
}

fn wanted(kind: &str) -> Want {
    if continuous(kind, 0., None).is_some() || matches!(kind, "jog" | "listMove") {
        Want::Continuous
    } else {
        Want::Button
    }
}

impl Midi {
    pub fn new(bindings: Vec<Binding>, remembered: Option<String>, grid_enabled: bool) -> Self {
        // A grid is never the chosen input: an older choice of it is forgotten.
        let remembered = remembered.filter(|name| !is_grid_port(name));
        Self {
            state: Arc::new(Mutex::new(MidiStatus {
                bindings,
                remembered,
                ..Default::default()
            })),
            queue: Arc::new(ArrayQueue::new(256)),
            dropped: Arc::new(AtomicU64::new(0)),
            connection: None,
            app: None,
            grid: grid::Grid::new(grid_enabled),
            next_grid_status: 0,
            clock: Instant::now(),
            explorer: Explorer::default(),
            msb: HashMap::new(),
            held_toggles: HashSet::new(),
            held: HashMap::new(),
            bindings_seen: 0,
            agent_seen: false,
            tempo_pickups: Pickups::new(),
            gates: HashMap::new(),
            positions: HashMap::new(),
            touched: [false; 2],
            bend_until: [None; 2],
            next_scan: 0,
            init: Vec::new(),
            class_bindings: Vec::new(),
            discovery: Discovery::new(),
            discovering: false,
            discovery_changes: 0,
            class_signature: None,
            agent_controls: HashMap::new(),
        }
    }
    fn now(&self) -> u64 {
        self.clock.elapsed().as_millis() as u64
    }
    pub fn ports() -> Result<Vec<String>, String> {
        let midi = MidiInput::new("curado").map_err(|e| e.to_string())?;
        midi.ports()
            .iter()
            .map(|p| midi.port_name(p).map_err(|e| e.to_string()))
            .collect()
    }
    pub fn ports_with_presets() -> Result<Vec<MidiPort>, String> {
        Ok(Self::ports()?
            .into_iter()
            .map(|name| MidiPort {
                preset: preset::for_port(&name).as_ref().map(PresetInfo::from),
                grid: is_grid_port(&name),
                name,
            })
            .collect())
    }
    /// Opens a port, or closes the current one with `None`. A controller with a bundled preset
    /// and nothing mapped yet gets the preset. Saving is the caller's: `remember`.
    pub fn connect(&mut self, name: Option<String>, app: &AppState) -> Result<(), String> {
        self.connection = None;
        self.release_controls(app);
        self.positions.clear();
        self.init.clear();
        while self.queue.pop().is_some() {}
        self.explorer.reset();
        self.tempo_pickups.clear();
        self.gates.clear();
        self.forget_class();
        let mut state = self.state.lock().unwrap();
        state.connected = None;
        state.learning = None;
        state.preset = None;
        state.tempo_pickup = [false; 2];
        state.changed_bindings();
        let Some(name) = name else {
            return Ok(());
        };
        if is_grid_port(&name) {
            return Err(format!(
                "{name} lo maneja curado solo, como rejilla: no hace falta elegirlo aquí."
            ));
        }
        let mut midi = MidiInput::new("curado").map_err(|e| e.to_string())?;
        midi.ignore(Ignore::All);
        let port = midi
            .ports()
            .into_iter()
            .find(|p| midi.port_name(p).ok().as_ref() == Some(&name))
            .ok_or("Puerto MIDI no disponible")?;
        let queue = self.queue.clone();
        let dropped = self.dropped.clone();
        self.connection = Some(
            midi.connect(
                &port,
                "curado input",
                move |_, data, _| {
                    // Copy three bytes and leave: notes, CCs and pitch bend only.
                    if data.len() >= 3
                        && matches!(data[0] & 0xf0, 0x80 | 0x90 | 0xb0 | 0xe0)
                        && queue
                            .push(Raw {
                                status: data[0],
                                number: data[1],
                                value: data[2],
                            })
                            .is_err()
                    {
                        dropped.fetch_add(1, Relaxed);
                    }
                },
                (),
            )
            .map_err(|e| format!("{e}. Cierra otro programa DJ que lo tenga abierto."))?,
        );
        state.connected = Some(name.clone());
        state.error = None;
        // A port neither a preset nor a profile names is learned as it is touched (§7.1).
        self.discovering = preset::for_port(&name).is_none()
            && !class::profiles().iter().any(|p| p.matches(&name));
        if let Some(found) = preset::for_port(&name) {
            state.preset = Some(PresetInfo::from(&found));
            if state.add_defaults(&name, &found) {
                app.db.lock().unwrap().save("midi", &state.bindings)?;
            }
            self.init = found.init.iter().map(PresetInit::new).collect();
        }
        state.changed_bindings();
        Ok(())
    }
    /// Replaces this device's mappings with its bundled preset.
    pub fn apply_preset(&mut self, app: &AppState) -> Result<(), String> {
        let mut state = self.state.lock().unwrap();
        let device = state
            .connected
            .clone()
            .ok_or("Conecta primero un dispositivo MIDI")?;
        let found = preset::for_port(&device).ok_or("No hay un preset para este equipo")?;
        state.bindings.retain(|b| b.device != device);
        state.bindings.extend(Binding::from_preset(&device, &found));
        self.gates.clear();
        self.positions.clear();
        self.tempo_pickups.clear();
        state.tempo_pickup = [false; 2];
        state.changed_bindings();
        app.db.lock().unwrap().save("midi", &state.bindings)
    }
    /// Forgets every mapping of the connected device.
    pub fn clear_device(&mut self, app: &AppState) -> Result<(), String> {
        let mut state = self.state.lock().unwrap();
        let device = state
            .connected
            .clone()
            .ok_or("Conecta primero un dispositivo MIDI")?;
        state.bindings.retain(|b| b.device != device);
        self.tempo_pickups.clear();
        state.tempo_pickup = [false; 2];
        state.changed_bindings();
        app.db.lock().unwrap().save("midi", &state.bindings)
    }
    pub fn start_baseline(&mut self) {
        let now = self.now();
        self.explorer.start_baseline(now, BASELINE_MS);
        let mut state = self.state.lock().unwrap();
        state.baseline_left_ms = Some(BASELINE_MS);
        state.detected = None;
    }
    pub fn seen(&self) -> Vec<Seen> {
        self.explorer.seen()
    }
    /// A new learn starts from nothing, so a gesture already under way is not bound.
    pub fn learn(&mut self, action: Option<Action>) -> Result<(), String> {
        let mut state = self.state.lock().unwrap();
        if action.is_some() && state.connected.is_none() {
            return Err("Conecta primero un dispositivo MIDI".into());
        }
        self.explorer.reset();
        state.learning = action;
        state.learned = None;
        Ok(())
    }

    fn release_controls(&mut self, app: &AppState) {
        let mut error = None;
        for (end, _) in self.held.drain() {
            if let Err(e) = app.end_midi(end) {
                error = Some(e);
            }
        }
        for (slot, until) in self.bend_until.iter_mut().enumerate() {
            if until.take().is_some() {
                if let Err(e) = app.end_midi(End(slot, "jogBend", 0)) {
                    error = Some(e);
                }
            }
        }
        if let Some(e) = error {
            self.state.lock().unwrap().error = Some(e);
        }
        self.touched = [false; 2];
        self.held_toggles.clear();
        self.msb.clear();
    }

    pub fn tick(&mut self, app: &AppState) {
        app.retry_midi_ends();
        let now = self.now();
        self.tick_grid(now, app);
        if now >= self.next_scan {
            self.next_scan = now + SCAN_MS;
            self.scan(app);
        }
        self.init_output(app);
        let shared = self.state.clone();
        let mut state = shared.lock().unwrap();
        let dropped = self.dropped.load(Relaxed);
        let agent = self.grid.agent_serves();
        let baseline = self.explorer.baseline_left_ms(now);
        if dropped != state.dropped
            || self.bindings_seen != state.bindings_version
            || self.agent_seen != agent
            || self.grid.lost_input
            || ((!self.held.is_empty() || !self.held_toggles.is_empty())
                && (state.learning.is_some() || baseline.is_some()))
        {
            if dropped != state.dropped {
                // A note-off may have been lost. Discard the corresponding stale presses too.
                for _ in 0..self.queue.capacity() {
                    if self.queue.pop().is_none() {
                        break;
                    }
                }
            }
            self.bindings_seen = state.bindings_version;
            self.agent_seen = agent;
            drop(state);
            self.release_controls(app);
            state = shared.lock().unwrap();
        }
        state.dropped = dropped;
        state.baseline_left_ms = baseline;
        self.refresh_class(&mut state);
        for _ in 0..64 {
            let Some(raw) = self.queue.pop() else {
                break;
            };
            let Some(message) = Message::parse(&[raw.status, raw.number, raw.value]) else {
                continue;
            };
            state.last_message = Some(format!("{} · {}", message.key.label(), message.value));
            self.explorer.feed(now, message);
            if self.discovering && self.discovery.feed(message) {
                self.discovery_changes += 1;
                self.refresh_class(&mut state);
            }
            // While learning or listening for noise, the controller drives nothing.
            if state.learning.is_some() || baseline.is_some() {
                continue;
            }
            self.dispatch(message, now, app, &mut state);
        }
        if baseline.is_none() {
            let noisy: Vec<Key> = self.explorer.noisy().iter().copied().collect();
            if noisy != state.noisy {
                state.noisy = noisy;
            }
        }
        match state.learning.clone() {
            Some(action) => {
                if let Some(d) = self.explorer.poll(now, Some(wanted(&action.kind))) {
                    self.bind(&mut state, d, action, app);
                }
            }
            None => {
                if let Some(d) = self.explorer.poll(now, None) {
                    state.detected = Some(d);
                }
            }
        }
        for slot in 0..2 {
            if self.bend_until[slot].is_some_and(|until| now >= until) {
                self.bend_until[slot] = None;
                if let Err(e) = app.end_midi(End(slot, "jogBend", 0)) {
                    state.error = Some(e);
                }
            }
        }
    }

    /// The grid follows what the chosen input brings (a mixer) and reports its state.
    fn tick_grid(&mut self, now: u64, app: &AppState) {
        let provided = {
            let state = self.state.lock().unwrap();
            state
                .preset
                .iter()
                .flat_map(|p| p.provides.iter().cloned())
                .collect()
        };
        self.grid.set_provided(provided, app);
        let claimed = {
            let state = self.state.lock().unwrap();
            state
                .connected
                .as_ref()
                .filter(|_| self.grid.agent_serves())
                .and_then(|port| class::claimed(port, &saved_keys(&state.bindings, port)))
        };
        self.grid.set_claimed(claimed);
        let handle = self.app.clone();
        let local = move |slot: usize, kind: &'static str, value: f64| {
            if let Some(app) = &handle {
                let _ = app.emit("midi:local", Local { slot, kind, value });
            }
        };
        self.grid.tick(now, app, &local);
        // Suite page actions decode a track: off the MIDI thread, like a command (ADR-056).
        for command in self.grid.take_suite_commands() {
            if let Some(handle) = self.app.clone() {
                std::thread::spawn(move || {
                    use tauri::Manager;
                    if let Some(state) = handle.try_state::<Arc<crate::AppState>>() {
                        state.suite(command);
                    }
                });
            }
        }
        if !self.grid.class_actions.is_empty() {
            let actions: Vec<grid::ClassAction> = self.grid.class_actions.drain(..).collect();
            let shared = self.state.clone();
            let mut state = shared.lock().unwrap();
            for action in actions {
                self.class_action(action, now, app, &mut state);
            }
        }
        // The interface's copy, with the page's pads, at the lights' pace rather than each tick.
        if now < self.next_grid_status {
            return;
        }
        self.next_grid_status = now + grid::STATUS_MS;
        let status = self.grid.status();
        let mut state = self.state.lock().unwrap();
        if state.grid != status {
            state.grid = status;
        }
    }

    /// Output reconfiguration creates a fresh engine, so preset defaults need
    /// to reach it too. Deck B waits until the session allows its actions.
    fn init_output(&mut self, app: &AppState) {
        let generation = app.generation.load(Acquire);
        if self
            .init
            .iter()
            .all(|init| init.generation == Some(generation))
            || app.output.lock().unwrap().is_none()
        {
            return;
        }
        let mode = *app.mode.lock().unwrap();
        for init in &mut self.init {
            if let Err(error) = init.apply(generation, mode, |action| app.action(action)) {
                self.state.lock().unwrap().error = Some(error);
            }
        }
    }

    /// Notices a remembered controller plugged in or pulled out.
    fn scan(&mut self, app: &AppState) {
        let (remembered, connected) = {
            let state = self.state.lock().unwrap();
            (state.remembered.clone(), state.connected.clone())
        };
        let Some(wanted) = remembered else {
            return;
        };
        let Ok(ports) = Self::ports() else {
            return;
        };
        let present = ports.contains(&wanted);
        if connected.is_some() && !present {
            let _ = self.connect(None, app);
            let mut state = self.state.lock().unwrap();

            state.error = Some(format!(
                "{wanted} se desconectó. curado lo conectará de nuevo al volver."
            ));
        } else if connected.is_none() && present {
            if let Err(e) = self.connect(Some(wanted), app) {
                self.state.lock().unwrap().error = Some(e);
            }
        }
    }

    fn bind(&mut self, state: &mut MidiStatus, d: Detected, action: Action, app: &AppState) {
        let Some(device) = state.connected.clone() else {
            return;
        };
        let lsb_key = d.lsb.map(|lsb| (d.key.channel, lsb));
        // A control does one thing: learning it again replaces what it did, here or as an LSB.
        state.bindings.retain(|b| {
            let same = b.device == device
                && b.channel == d.key.channel
                && b.status == d.key.kind.status()
                && b.number == d.key.number;
            let overlaps = b.device == device
                && b.status == 0xb0
                && d.key.kind == Kind::Cc
                && (lsb_key == Some((b.channel, b.number))
                    || b.lsb
                        .is_some_and(|l| (b.channel, l) == (d.key.channel, d.key.number)));
            !(same || overlaps)
        });
        self.tempo_pickups.release(&d.key);
        state.tempo_pickup = [false; 2];
        state.bindings.push(Binding::learned(&device, &d, action));
        state.learning = None;
        state.learned = Some(d);
        state.changed_bindings();
        if let Err(e) = app.db.lock().unwrap().save("midi", &state.bindings) {
            state.error = Some(e);
        }
    }

    fn dispatch(&mut self, message: Message, now: u64, app: &AppState, state: &mut MidiStatus) {
        let Some(device) = state.connected.clone() else {
            return;
        };
        let key = message.key;
        let mut hits: Vec<(Binding, u16, u8)> = Vec::new();
        let class_bindings = std::mem::take(&mut self.class_bindings);
        for b in state
            .bindings
            .iter()
            .chain(class_bindings.iter())
            .filter(|b| b.device == device && b.channel == key.channel && b.unavailable.is_none())
        {
            if key.kind == Kind::Cc && b.status == 0xb0 && b.lsb == Some(key.number) {
                // The low half completes the value the high half started.
                let high = self.msb.get(&(b.channel, b.number)).copied().unwrap_or(0);
                hits.push((b.clone(), combine_cc14(high, message.value), 14));
            } else if b.key() == Some(key) {
                if b.lsb.is_some() {
                    self.msb.insert((b.channel, b.number), message.value);
                    continue;
                }
                let bits = if key.kind == Kind::PitchBend { 14 } else { 7 };
                hits.push((b.clone(), message.value, bits));
            }
        }
        self.class_bindings = class_bindings;
        if hits.is_empty() {
            if let Some(slot) = ddj_sb_tempo_range_slot(state, key) {
                if self.toggle_press(key, message.pressed()) {
                    self.send(app, state, slot, "tempoRange", 0.);
                }
            }
        }
        for (binding, value, bits) in hits {
            let mode = match binding.mode {
                Mode::Auto if key.kind == Kind::Note => Mode::Button,
                Mode::Auto if continuous(&binding.action.kind, 0., None).is_some() => {
                    Mode::Absolute
                }
                Mode::Auto => Mode::Button,
                mode => mode,
            };
            match mode {
                Mode::Button => {
                    let pressed = match key.kind {
                        Kind::Note => message.value > 0,
                        _ => value >= 1 << (bits - 1),
                    };
                    self.button(&binding, pressed, app, state);
                }
                Mode::Absolute => self.absolute(&binding, value, bits, now, app, state),
                Mode::Relative { encoding } => {
                    let delta = encoding.delta(value);
                    if delta != 0 {
                        self.relative(&binding, delta, now, app, state);
                    }
                }
                Mode::Auto => {}
            }
        }
    }

    fn forget_class(&mut self) {
        self.class_bindings.clear();
        self.discovery.clear();
        self.discovering = false;
        self.discovery_changes = 0;
        self.class_signature = None;
    }

    /// Direct mode (ADR-054): the class layers for the chosen port, when the agent does not serve
    /// curado. Resolved again only when the port, the person's bindings, what a port without a
    /// profile has taught or the agent's presence changed.
    fn refresh_class(&mut self, state: &mut MidiStatus) {
        let agent = self.grid.agent_serves();
        let signature = (
            state.connected.clone(),
            state.bindings_version,
            self.discovery_changes,
            agent,
        );
        if self.class_signature.as_ref() == Some(&signature) {
            return;
        }
        self.class_signature = Some(signature);
        self.class_bindings.clear();
        state.class = None;
        state.class_mapped = 0;
        let Some(port) = state.connected.clone().filter(|_| !agent) else {
            return;
        };
        let discovered = self.discovering.then(|| self.discovery.profile());
        let taken = saved_keys(&state.bindings, &port);
        if let Some((class, bindings)) = class::direct(&port, &taken, discovered.as_ref()) {
            state.class = Some(class);
            state.class_mapped = bindings.len();
            self.class_bindings = bindings
                .iter()
                .map(|b| Binding::from_class(&port, b))
                .collect();
        }
    }

    /// An action the agent routed by class from another device: a press, a value or a step.
    fn class_action(
        &mut self,
        a: grid::ClassAction,
        now: u64,
        app: &AppState,
        state: &mut MidiStatus,
    ) {
        let Ok(action) = class::action(&a.action, a.argument.as_ref()) else {
            return;
        };
        if self.agent_controls.len() >= MAX_AGENT_CONTROLS {
            self.agent_controls.clear();
        }
        let next = self.agent_controls.len();
        let (channel, number) = *self
            .agent_controls
            .entry(format!("{}\u{0}{}", a.device, a.control))
            .or_insert((AGENT_CHANNELS + (next / 128) as u8, (next % 128) as u8));
        let b = Binding {
            device: a.device,
            status: 0xb0,
            channel,
            number,
            action: Action {
                slot: action.slot,
                kind: action.kind,
                value: action.value,
            },
            lsb: None,
            mode: Mode::Absolute,
            invert: false,
            scale: None,
            // The agent already reads the control; its values all count.
            deadband: Some(0.),
            range: None,
            label: None,
            preset: None,
            unavailable: None,
        };
        if let Some(delta) = a.delta {
            let delta = delta.clamp(-64, 64) as i32;
            if delta != 0 {
                self.relative(&b, delta, now, app, state);
            }
        } else if class::bundled().is_continuous(&a.action) {
            if let Some(x) = a.value.filter(|x| x.is_finite()) {
                let raw = (x.clamp(0., 1.) * 16383.).round() as u16;
                self.absolute(&b, raw, 14, now, app, state);
            }
        } else {
            match a.value {
                Some(v) => self.button(&b, v > 0., app, state),
                // A trigger the agent sends without a value is a tap.
                None => {
                    self.button(&b, true, app, state);
                    self.button(&b, false, app, state);
                }
            }
        }
    }

    fn toggle_press(&mut self, key: Key, pressed: bool) -> bool {
        if pressed {
            self.held_toggles.insert(key)
        } else {
            self.held_toggles.remove(&key);
            false
        }
    }

    fn button(&mut self, b: &Binding, pressed: bool, app: &AppState, state: &mut MidiStatus) {
        let slot = b.action.slot;
        let kind = b.button_kind();
        if kind == "toggleLoopBeats" {
            if let Some(key) = b.key() {
                if self.toggle_press(key, pressed) {
                    self.send(app, state, slot, kind, b.action.value);
                }
            }
            return;
        }
        let end = End::for_press(&b.action);

        if let Some(end) = end {
            let Some(key) = b.key() else {
                return;
            };
            if !pressed {
                if self.held.get(&end) == Some(&key) {
                    self.held.remove(&end);
                    if kind == "jogTouch" {
                        self.touched[slot] = false;
                    }
                    if let Err(e) = app.end_midi(end) {
                        state.error = Some(e);
                    }
                }
                return;
            }
            let mut action = b.action.clone();
            if kind == "jogTouch" {
                if self.bend_until[slot].take().is_some() {
                    if let Err(e) = app.end_midi(End(slot, "jogBend", 0)) {
                        state.error = Some(e);
                    }
                }
                action.value = 1.;
            }
            match app.midi_action(action) {
                Ok(()) => {
                    self.held.insert(end, key);
                    if kind == "jogTouch" {
                        self.touched[slot] = true;
                    }
                }
                Err(e) => state.error = Some(e),
            }
            return;
        }
        if !pressed {
            return;
        }

        match kind {
            "listMove" => self.local(slot, "listMove", b.action.value),
            "listLoad" => self.local(slot, "listLoad", 0.),
            _ if is_toggle(kind) => {
                if let Some(value) = app.toggled(&b.action) {
                    self.send(app, state, slot, kind, value);
                }
            }
            _ => {
                if let Err(e) = app.midi_action(b.action.clone()) {
                    state.error = Some(e);
                }
            }
        }
    }

    fn absolute(
        &mut self,
        b: &Binding,
        raw: u16,
        bits: u8,
        now: u64,
        app: &AppState,
        state: &mut MidiStatus,
    ) {
        let mut x = normalize(raw, bits);
        if b.invert {
            x = 1. - x;
        }
        let kind = b.action.kind.as_str();
        let Some(value) = continuous(kind, x, b.fader_range(&app.tempo_ranges)) else {
            // A button-like action on a fader: it acts as it crosses the middle.
            if x >= 0.5 {
                self.button(b, true, app, state);
            }
            return;
        };
        // A light dead band by default on 14 bits, where a resting fader still whispers.
        let deadband = b.deadband.unwrap_or(if bits == 14 { 0.002 } else { 0. });
        if deadband > 0. {
            let gate = self
                .gates
                .entry((b.status, b.channel, b.number))
                .or_default();
            if !gate.pass(x, now, deadband) {
                return;
            }
        }
        if kind == "rate" && b.action.slot < 2 {
            self.tempo_fader(b, x, bits, app, state);
        } else {
            self.send(app, state, b.action.slot, kind, value);
        }
    }

    fn tempo_fader(
        &mut self,
        b: &Binding,
        position: f64,
        bits: u8,
        app: &AppState,
        state: &mut MidiStatus,
    ) {
        let slot = b.action.slot;
        let (Some(key), Some((generation, rate, revision))) = (b.key(), app.tempo_target(slot))
        else {
            return;
        };
        let range = b
            .fader_range(&app.tempo_ranges)
            .unwrap_or(0.2)
            .clamp(0.01, 0.5);
        let context = TempoContext {
            generation,
            revision,
            range,
            slot,
            invert: b.invert,
        };
        let target = (rate - 1.) / (2. * range) + 0.5;
        // A new context (another deck generation, revision, range or direction) starts over, and
        // a f32 tempo that rounds just outside 0–1 at a range end still counts as that end.
        let caught =
            self.tempo_pickups
                .apply(key, context, position, target, default_tolerance(bits));
        state.tempo_pickup[slot] = caught.is_none();
        // The capture itself returns the target, clamped to 0–1: the tempo does not move.
        if let Some(position) = caught.filter(|&position| position != target.clamp(0., 1.)) {
            let value = 1. + (position * 2. - 1.) * range;
            let action = Action {
                slot,
                kind: "rate".into(),
                value,
            };
            match app.action_with_pickup(action.clone(), Some((generation, revision))) {
                Err(error) => state.error = Some(error),
                Ok(()) => app.input.record(action),
            }
        }
    }

    fn relative(
        &mut self,
        b: &Binding,
        delta: i32,
        now: u64,
        app: &AppState,
        state: &mut MidiStatus,
    ) {
        let slot = b.action.slot;
        let kind = b.action.kind.as_str();
        match kind {
            "jog" if slot < 2 => {
                let seconds = delta as f64 * b.scale.unwrap_or(JOG_SECONDS);
                if self.touched[slot] {
                    self.send(app, state, slot, "jogMove", seconds.clamp(-8., 8.));
                } else {
                    let bend = (seconds * BEND_PER_SECOND).clamp(-0.5, 0.5);
                    self.bend_until[slot] = Some(now + BEND_HOLD_MS);
                    self.send(app, state, slot, "jogBend", bend);
                }
            }
            "listMove" => {
                let rows = (delta as f64 * b.scale.unwrap_or(1.)).round();
                if rows != 0. {
                    self.local(slot, "listMove", rows);
                }
            }
            _ => {
                // An endless knob on a parameter with ends: curado keeps where it is.
                let at = self
                    .positions
                    .entry((b.status, b.channel, b.number))
                    .or_insert(0.5);
                *at = (*at + delta as f64 * b.scale.unwrap_or(1. / 128.)).clamp(0., 1.);
                if let Some(value) = continuous(kind, *at, b.range) {
                    self.send(app, state, slot, kind, value);
                }
            }
        }
    }

    fn send(&self, app: &AppState, state: &mut MidiStatus, slot: usize, kind: &str, value: f64) {
        let action = Action {
            slot,
            kind: kind.into(),
            value,
        };
        if let Err(e) = app.midi_action(action) {
            state.error = Some(e);
        }
    }

    fn local(&self, slot: usize, kind: &'static str, value: f64) {
        if let Some(app) = &self.app {
            let _ = app.emit("midi:local", Local { slot, kind, value });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use curado_audio::{engine, Control};

    #[test]
    fn without_the_agent_a_class_device_is_read_by_class_and_what_the_person_bound_wins() {
        let mut midi = Midi::new(vec![], None, false);
        let port = "nanoKONTROL2 SLIDER/KNOB";
        let shared = midi.state.clone();
        let mut state = shared.lock().unwrap();
        state.connected = Some(port.into());
        midi.refresh_class(&mut state);
        assert_eq!(state.class, Some(DeviceClass::Mixer));
        assert_eq!(state.class_mapped, midi.class_bindings.len());
        let profile = class::profiles().iter().find(|p| p.matches(port)).unwrap();
        let fader = profile.control_by_role("fader-1").unwrap().key();
        let on_fader = |midi: &Midi| {
            midi.class_bindings
                .iter()
                .find(|b| b.key() == Some(fader))
                .map(|b| (b.action.slot, b.action.kind.clone()))
        };
        assert_eq!(on_fader(&midi), Some((0, "gain".to_string())));
        // Learning the fader for something else takes it from the class layers.
        state.bindings.push(Binding::learned(
            port,
            &Detected {
                key: fader,
                lsb: None,
                mode: Mode::Absolute,
                bits: 7,
                min: 0,
                max: 127,
                count: 3,
                mirrors: Vec::new(),
            },
            Action {
                slot: 1,
                kind: "filter".into(),
                value: 0.,
            },
        ));
        state.changed_bindings();
        midi.refresh_class(&mut state);
        assert_eq!(on_fader(&midi), None);
        // A DJ controller with its preset is never read by class.
        state.connected = Some("PIONEER DDJ-SB".into());
        midi.refresh_class(&mut state);
        assert!(midi.class_bindings.is_empty() && state.class.is_none());
    }

    #[test]
    fn a_port_no_profile_names_is_mapped_as_it_is_touched() {
        let mut midi = Midi::new(vec![], None, false);
        let shared = midi.state.clone();
        let mut state = shared.lock().unwrap();
        state.connected = Some("Some Box".into());
        midi.discovering = true;
        midi.refresh_class(&mut state);
        assert!(midi.class_bindings.is_empty(), "nothing touched yet");
        for bytes in [[0xB0, 7, 0], [0xB0, 7, 40], [0xB0, 7, 90]] {
            if midi.discovery.feed(Message::parse(&bytes).unwrap()) {
                midi.discovery_changes += 1;
            }
        }
        midi.refresh_class(&mut state);
        assert_eq!(state.class, Some(DeviceClass::Generic));
        assert_eq!(midi.class_bindings.len(), 1);
        assert_eq!(midi.class_bindings[0].action.kind, "crossfader");
        assert_eq!(midi.class_bindings[0].mode, Mode::Absolute);
    }

    #[test]
    fn saved_keys_include_the_low_half_of_a_14_bit_control() {
        let b = Binding {
            lsb: Some(0x33),
            ..Binding::learned(
                "x",
                &Detected {
                    key: Key {
                        kind: Kind::Cc,
                        channel: 2,
                        number: 0x13,
                    },
                    lsb: Some(0x33),
                    mode: Mode::Absolute,
                    bits: 14,
                    min: 0,
                    max: 16383,
                    count: 3,
                    mirrors: Vec::new(),
                },
                Action {
                    slot: 0,
                    kind: "gain".into(),
                    value: 0.,
                },
            )
        };
        let keys = saved_keys(&[b], "x");
        assert_eq!(keys.len(), 2);
        assert!(keys.contains(&Key {
            kind: Kind::Cc,
            channel: 2,
            number: 0x33
        }));
        assert!(saved_keys(&[], "x").is_empty());
    }

    #[test]
    fn a_grid_is_never_the_chosen_input_and_an_old_choice_of_it_is_forgotten() {
        let midi = Midi::new(vec![], Some("Launchpad Pro Standalone Port".into()), false);
        assert_eq!(midi.state.lock().unwrap().remembered, None);
        let midi = Midi::new(vec![], Some("PIONEER DDJ-SB".into()), false);
        assert_eq!(
            midi.state.lock().unwrap().remembered.as_deref(),
            Some("PIONEER DDJ-SB")
        );
    }

    #[test]
    fn preset_init_waits_for_mix_and_follows_the_output_generation() {
        let preset = preset::for_port("PIONEER DDJ-SB").unwrap();
        let mut init = preset.init.iter().map(PresetInit::new).collect::<Vec<_>>();
        assert_eq!(init.len(), 2);
        let mut apply = |generation, mode, handle: &curado_audio::EngineHandle| {
            for init in &mut init {
                init.apply(generation, mode, |action| {
                    assert_eq!((action.kind.as_str(), action.value), ("colorFx", 6.));
                    handle.action(action)
                })
                .unwrap();
            }
        };
        let (first, mut renderer) = engine(48000);
        let mut output = [0.; 512];
        let effects = |handle: &curado_audio::EngineHandle| {
            let snapshot = handle.snapshot();
            [snapshot.slots[0].color_fx, snapshot.slots[1].color_fx]
        };
        apply(0, session::Mode::Player, &first);
        renderer.render(&mut output, 2);
        assert_eq!(effects(&first), [6, 0]);

        let (second, mut renderer) = engine(48000);
        apply(1, session::Mode::Player, &second);
        renderer.render(&mut output, 2);
        assert_eq!(effects(&second), [6, 0]);
        second.control(0, Control::ColorFx(1)).unwrap();
        second.control(0, Control::SetMode(true)).unwrap();
        apply(1, session::Mode::Mix, &second);
        renderer.render(&mut output, 2);
        assert_eq!(effects(&second), [1, 6]);

        let (third, mut renderer) = engine(48000);
        third.control(0, Control::SetMode(true)).unwrap();
        apply(2, session::Mode::Mix, &third);
        renderer.render(&mut output, 2);
        assert_eq!(effects(&third), [6, 6]);
    }

    #[test]
    fn preset_init_retries_failed_actions() {
        let preset = preset::for_port("PIONEER DDJ-SB").unwrap();
        let mut init = PresetInit::new(&preset.init[0]);
        assert!(init
            .apply(0, session::Mode::Mix, |_| Err("queue full".into()))
            .is_err());
        assert_eq!(init.generation, None);
        init.apply(0, session::Mode::Mix, |_| Ok(())).unwrap();
        init.apply(0, session::Mode::Mix, |_| panic!("already applied"))
            .unwrap();
    }

    #[test]
    fn ddj_sb_load_and_jogs_keep_their_deck_and_wire_values() {
        use curado_midi::Encoding;

        let device = "PIONEER DDJ-SB";
        let preset = preset::for_port(device).unwrap();
        let bindings = Binding::from_preset(device, &preset);
        let binding = |bytes: [u8; 3]| {
            let message = Message::parse(&bytes).unwrap();
            bindings
                .iter()
                .find(|b| b.key() == Some(message.key))
                .unwrap()
        };
        for (slot, load) in [(0, 0x46), (1, 0x47)] {
            let load = binding([0x96, load, 127]);
            assert_eq!(
                (load.action.slot, load.action.kind.as_str()),
                (slot, "listLoad")
            );
            assert_eq!(load.mode, Mode::Button);
            validate_target(&load.action).unwrap();

            let status = 0x90 + slot as u8;
            let touch = binding([status, 0x35, 127]);
            assert_eq!(
                (touch.action.slot, touch.action.kind.as_str()),
                (slot, "jogTouch")
            );
            assert_eq!(touch.mode, Mode::Button);
            let pressed = Message::parse(&[status, 0x35, 127]).unwrap();
            for release in [[status, 0x35, 0], [status - 0x10, 0x35, 64]] {
                let released = Message::parse(&release).unwrap();
                assert_eq!((released.key, released.value), (pressed.key, 0));
            }
            for cc in [0x21, 0x23] {
                let jog = binding([0xb0 + slot as u8, cc, 65]);
                assert_eq!((jog.action.slot, jog.action.kind.as_str()), (slot, "jog"));
                let Mode::Relative { encoding } = jog.mode else {
                    panic!("jog must be relative");
                };
                assert_eq!(encoding, Encoding::Offset64);
                assert_eq!(jog.scale, Some(0.0025));
                assert!(!jog.invert);
                assert_eq!(
                    [encoding.delta(63), encoding.delta(64), encoding.delta(65)],
                    [-1, 0, 1]
                );
            }
            let tempo = binding([0xb0 + slot as u8, 0, 64]);
            assert_eq!(
                (tempo.lsb, tempo.deadband, tempo.range),
                (Some(0x20), Some(0.008), Some(0.1))
            );
        }
    }

    #[test]
    fn ddj_sb_shift_key_lock_and_factory_bindings_follow_deck_controls() {
        let preset = preset::for_port("PIONEER DDJ-SB").unwrap();
        let bindings = Binding::from_preset("PIONEER DDJ-SB", &preset);
        let state = MidiStatus {
            connected: Some("PIONEER DDJ-SB".into()),
            bindings: bindings.clone(),
            ..Default::default()
        };
        let mut midi = Midi::new(vec![], None, false);
        let ranges = session::TempoRanges::default();
        for slot in 0..2 {
            let shifted = Message::parse(&[0x90 + slot as u8, 0x60, 127]).unwrap();
            let released = Message::parse(&[0x90 + slot as u8, 0x60, 0]).unwrap();
            let unshifted = Message::parse(&[0x90 + slot as u8, 0x1a, 127]).unwrap();
            assert_eq!(ddj_sb_tempo_range_slot(&state, shifted.key), Some(slot));
            assert_eq!(ddj_sb_tempo_range_slot(&state, unshifted.key), None);
            assert!(midi.toggle_press(shifted.key, shifted.pressed()));
            assert!(!midi.toggle_press(shifted.key, shifted.pressed()));
            assert!(!midi.toggle_press(released.key, released.pressed()));
            assert!(midi.toggle_press(shifted.key, shifted.pressed()));

            let tempo = bindings
                .iter()
                .find(|b| b.action.slot == slot && b.action.kind == "rate")
                .unwrap();
            assert_eq!(tempo.fader_range(&ranges), Some(0.10));
            ranges.cycle(slot).unwrap();
            assert_eq!(
                continuous("rate", 1., tempo.fader_range(&ranges)),
                Some(1.16)
            );
            ranges.cycle(slot).unwrap();
            assert_eq!(
                continuous("rate", 0., tempo.fader_range(&ranges)),
                Some(0.50)
            );
            let mut custom = tempo.clone();
            custom.preset = None;
            assert_eq!(custom.fader_range(&ranges), Some(0.10));

            for pad in bindings
                .iter()
                .filter(|b| b.action.slot == slot && b.action.kind == "loopBeats")
            {
                assert_eq!(pad.button_kind(), "toggleLoopBeats");
            }
        }
    }

    #[test]
    fn a_button_flips_what_the_engine_reports() {
        let (handle, mut renderer) = engine(48000);
        let action = |slot, kind: &str| Action {
            slot,
            kind: kind.into(),
            value: 0.,
        };
        let mut output = vec![0_f32; 512];
        let snapshot = |renderer: &mut curado_audio::Renderer, output: &mut [f32]| {
            renderer.render(output, 2);
            handle.snapshot()
        };
        let before = snapshot(&mut renderer, &mut output);
        for (slot, kind) in [(0, "slip"), (1, "reverse"), (2, "beatFxOn"), (0, "sync")] {
            assert!(is_toggle(kind));
            assert_eq!(flipped(&before, &action(slot, kind)), Some(1.));
        }
        handle.control(0, Control::Slip(true)).unwrap();
        handle.control(1, Control::Reverse(true)).unwrap();
        handle.control(2, Control::BeatFxOn(true)).unwrap();
        let after = snapshot(&mut renderer, &mut output);
        for (slot, kind) in [(0, "slip"), (1, "reverse"), (2, "beatFxOn")] {
            assert_eq!(flipped(&after, &action(slot, kind)), Some(0.));
        }
        // Key lock starts on.
        assert_eq!(flipped(&after, &action(0, "keyLock")), Some(0.));
        assert_eq!(flipped(&after, &action(0, "gain")), None);
        assert!(!is_toggle("gain"));
    }

    #[test]
    fn every_toggle_is_an_engine_action_with_both_states() {
        for kind in [
            "slip",
            "reverse",
            "beatFxOn",
            "sync",
            "keyLock",
            "channelCue",
            "quantize",
            "masterCue",
            "autoGain",
        ] {
            for value in [0., 1.] {
                let action = Action {
                    slot: 0,
                    kind: kind.into(),
                    value,
                };
                action.validate().unwrap_or_else(|e| panic!("{kind}: {e}"));
            }
        }
    }

    #[test]
    fn continuous_values_rest_on_their_detents_and_stay_in_range() {
        assert_eq!(continuous("low", 0.5, None), Some(1.));
        assert_eq!(continuous("color", 0.5, None), Some(0.));
        assert_eq!(continuous("rate", 0.5, Some(0.1)), Some(1.));
        assert_eq!(continuous("rate", 1., Some(0.1)), Some(1.1));
        assert_eq!(continuous("toggle", 1., None), None);
        for kind in [
            "gain",
            "sampler",
            "low",
            "mid",
            "high",
            "trim",
            "rate",
            "color",
            "master",
            "crossfader",
            "filter",
            "echo",
            "highPass",
            "colorParam",
            "beatFxDepth",
            "fxSlotsDepth",
            "fxTouchDepth",
            "cueMix",
            "cueLevel",
        ] {
            for x in [0., 0.25, 0.5, 0.75, 1.] {
                let value = continuous(kind, x, None).unwrap();
                let slot = if kind == "beatFxDepth" { 2 } else { 0 };
                Action {
                    slot,
                    kind: kind.into(),
                    value,
                }
                .validate()
                .unwrap_or_else(|e| panic!("{kind} at {x}: {e}"));
            }
        }
    }

    #[test]
    fn every_preset_action_is_one_the_engine_or_the_list_takes() {
        for preset in preset::bundled() {
            let bindings = Binding::from_preset("x", &preset);
            assert_eq!(bindings.len(), preset.mapped().count());
            for b in bindings.iter().chain(
                preset
                    .init
                    .iter()
                    .map(|a| Binding {
                        action: Action {
                            slot: a.slot,
                            kind: a.kind.clone(),
                            value: a.value,
                        },
                        ..bindings[0].clone()
                    })
                    .collect::<Vec<_>>()
                    .iter(),
            ) {
                let kind = b.action.kind.as_str();
                if matches!(kind, "jog" | "listMove" | "listLoad") {
                    continue;
                }
                if kind == "jogTouch" || is_toggle(kind) {
                    for value in [0., 1.] {
                        Action {
                            value,
                            ..b.action.clone()
                        }
                        .validate()
                        .unwrap_or_else(|e| panic!("{}: {e}", b.label.clone().unwrap_or_default()));
                    }
                    continue;
                }
                let action = match continuous(kind, 0.5, b.range) {
                    Some(value) => Action {
                        value,
                        ..b.action.clone()
                    },
                    None => b.action.clone(),
                };
                action
                    .validate()
                    .unwrap_or_else(|e| panic!("{}: {e}", b.label.clone().unwrap_or_default()));
            }
        }
    }

    #[test]
    fn saved_custom_and_legacy_bindings_keep_the_remembered_port_and_skip_defaults() {
        let db = crate::Database::open(std::path::Path::new(":memory:")).unwrap();
        let device = "PIONEER DDJ-SB";
        let preset = preset::for_port(device).unwrap();
        let old = serde_json::json!([
            {"device": device, "status": 176, "channel": 0, "number": 7,
             "action": {"slot": 0, "kind": "low", "value": 0}},
            {"device": device, "status": 176, "channel": 1, "number": 0, "lsb": 32,
             "mode": {"type": "absolute"}, "deadband": 0.012, "invert": true, "range": 0.06,
             "action": {"slot": 1, "kind": "rate", "value": 1}}
        ]);
        db.save("midi", &old).unwrap();
        db.save("midi-device", &Some(device)).unwrap();
        let midi = Midi::new(
            db.setting("midi").unwrap(),
            db.setting("midi-device"),
            false,
        );
        let mut state = midi.state.lock().unwrap();
        assert_eq!(state.remembered.as_deref(), Some(device));
        assert!(!state.add_defaults(device, &preset));
        assert_eq!(state.bindings.len(), 2);
        assert_eq!(
            (state.bindings[0].mode, state.bindings[0].lsb),
            (Mode::Auto, None)
        );
        let custom = &state.bindings[1];
        assert_eq!(
            (custom.mode, custom.lsb, custom.deadband, custom.range),
            (Mode::Absolute, Some(32), Some(0.012), Some(0.06))
        );
        assert!(custom.invert);
        assert!(state.add_defaults("DDJ-SB MIDI", &preset));
        assert_eq!(state.bindings.len(), 97);
    }

    const BEFORE: &str = include_str!("../../crates/midi/tests/stored-bindings/before.json");
    const AFTER: &str = include_str!("../../crates/midi/tests/stored-bindings/after.json");

    fn migrated() -> Vec<Value> {
        let before: Vec<Binding> = serde_json::from_str(BEFORE).unwrap();
        before
            .into_iter()
            .map(|b| serde_json::to_value(b).unwrap())
            .collect()
    }

    /// `CURADO_WRITE_FIXTURES=1` writes `after.json` from `before.json`, to be read before it
    /// is committed; without it the test compares.
    #[test]
    fn stored_bindings_migrate_to_command_ids_one_by_one() {
        let after = migrated();
        if std::env::var_os("CURADO_WRITE_FIXTURES").is_some() {
            let path = concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../crates/midi/tests/stored-bindings/after.json"
            );
            let text = serde_json::to_string_pretty(&after).unwrap() + "\n";
            std::fs::write(path, text).unwrap();
        }
        let expected: Vec<Value> = serde_json::from_str(AFTER).unwrap();
        let before: Vec<Value> = serde_json::from_str(BEFORE).unwrap();
        assert_eq!(after.len(), before.len());
        let mut unavailable = 0;
        for (i, (old, new)) in before.iter().zip(&after).enumerate() {
            assert_eq!(new, &expected[i], "mapping {i}");
            // Everything but the action is as it was.
            for field in [
                "device", "status", "channel", "number", "lsb", "mode", "invert", "scale",
                "deadband", "range", "label", "preset",
            ] {
                assert_eq!(old.get(field), new.get(field), "mapping {i}: {field}");
            }
            let read: Binding = serde_json::from_value(new.clone()).unwrap();
            match &read.unavailable {
                // An unavailable one keeps what it was, word for word.
                Some(kept) => {
                    assert_eq!(&kept.was, &old["action"], "mapping {i}");
                    assert!(new.get("action").is_none());
                    unavailable += 1;
                }
                // A converted one sends what the old one sent; a target-less action on slot 0,
                // whose slot the engine ignores (ADR-045).
                None => {
                    let was: Action = serde_json::from_value(old["action"].clone()).unwrap();
                    let spec = COMMANDS.iter().find(|c| c["kind"] == was.kind.as_str());
                    let slot = match spec.map(|c| c["target"] == "none") {
                        Some(true) => 0,
                        _ => was.slot,
                    };
                    assert_eq!(
                        (
                            read.action.slot,
                            read.action.kind.as_str(),
                            read.action.value
                        ),
                        (slot, was.kind.as_str(), was.value),
                        "mapping {i}"
                    );
                    assert!(new["action"].is_string(), "mapping {i}");
                }
            }
            // Reading the new shape again changes nothing.
            assert_eq!(&serde_json::to_value(read).unwrap(), new, "mapping {i}");
        }
        assert_eq!(unavailable, 5);
    }

    static COMMANDS: std::sync::LazyLock<Vec<Value>> = std::sync::LazyLock::new(|| {
        let table: Value =
            serde_json::from_str(include_str!("../../crates/midi/commands.json")).unwrap();
        table["commands"].as_array().unwrap().clone()
    });

    #[test]
    fn the_old_setting_is_copied_before_it_is_rewritten() {
        let db = crate::Database::open(std::path::Path::new(":memory:")).unwrap();
        let before: Value = serde_json::from_str(BEFORE).unwrap();
        db.save("midi", &before).unwrap();
        let bindings = load_bindings(&db);
        assert_eq!(bindings.len(), before.as_array().unwrap().len());
        assert_eq!(
            db.setting::<Value>(BINDINGS_BEFORE_COMMANDS),
            Some(before.clone())
        );
        let after: Value = serde_json::from_str(AFTER).unwrap();
        assert_eq!(db.setting::<Value>("midi"), Some(after.clone()));
        // Read again, nothing is old: the copy stays the first one.
        db.save(BINDINGS_BEFORE_COMMANDS, &"kept").unwrap();
        assert_eq!(load_bindings(&db).len(), bindings.len());
        assert_eq!(
            db.setting::<String>(BINDINGS_BEFORE_COMMANDS).as_deref(),
            Some("kept")
        );
        assert_eq!(db.setting::<Value>("midi"), Some(after));
    }

    #[test]
    fn an_entry_that_does_not_read_leaves_the_setting_as_it_was() {
        let db = crate::Database::open(std::path::Path::new(":memory:")).unwrap();
        let old = serde_json::json!([
            {"device": "x", "status": 144, "channel": 0, "number": 1,
             "action": {"slot": 0, "kind": "toggle", "value": 0}},
            {"status": 144, "channel": 0, "number": 2,
             "action": {"slot": 0, "kind": "toggle", "value": 0}}
        ]);
        db.save("midi", &old).unwrap();
        let bindings = load_bindings(&db);
        assert_eq!(bindings.len(), 1);
        assert_eq!(db.setting::<Value>("midi"), Some(old.clone()));
        assert_eq!(db.setting::<Value>(BINDINGS_BEFORE_COMMANDS), Some(old));
    }

    #[test]
    fn an_unavailable_binding_is_never_sent() {
        let binding: Binding = serde_json::from_value(serde_json::json!(
            {"device": "x", "status": 144, "channel": 0, "number": 1,
             "action": {"slot": 0, "kind": "warp", "value": 0}}
        ))
        .unwrap();
        assert_eq!(
            binding.unavailable.as_ref().map(|u| u.reason),
            Some(preset::Unavailable::UnknownKind)
        );
        let midi = Midi::new(vec![binding], Some("x".into()), false);
        let state = midi.state.lock().unwrap();
        assert!(state.bindings.iter().all(|b| b.unavailable.is_some()));
        // `dispatch` and the DDJ-SB tempo-range check filter on `unavailable`.
    }

    #[test]
    fn learning_names_a_command() {
        let named = |action: &str, argument: Value| Named {
            action: action.into(),
            argument: serde_json::from_value(argument).unwrap(),
        };
        let action = learn_action(&named(
            "deck.hot_cue",
            serde_json::json!({"deck": "b", "value": 4}),
        ))
        .unwrap();
        assert_eq!(
            (action.slot, action.kind.as_str(), action.value),
            (1, "cue", 4.)
        );
        assert!(learn_action(&named("deck.nope", serde_json::json!({}))).is_err());
        assert!(learn_action(&named("library.move", serde_json::json!({"value": 0}))).is_err());
    }

    #[test]
    fn learning_asks_for_the_right_kind_of_control() {
        assert_eq!(wanted("toggle"), Want::Button);
        assert_eq!(wanted("jogTouch"), Want::Button);
        assert_eq!(wanted("low"), Want::Continuous);
        assert_eq!(wanted("jog"), Want::Continuous);
        assert_eq!(wanted("listMove"), Want::Continuous);
    }
}

#[cfg(test)]
mod live_controls {
    use super::*;
    use crate::test_player::mixing;
    const DEVICE: &str = "PIONEER DDJ-SB";

    // Exercise the same parsed notes and saved bindings as the dispatch worker.
    fn prepare(midi: &mut Midi) {
        let mut state = midi.state.lock().unwrap();
        state.connected = Some(DEVICE.to_owned());
        assert!(state.add_defaults(DEVICE, &preset::for_port(DEVICE).unwrap()));
        let mut custom = state
            .bindings
            .iter()
            .find(|b| b.action.kind == "jogTouch")
            .unwrap()
            .clone();
        custom.channel = 12;
        for (number, kind, value) in [
            (1, "roll", 1.),
            (2, "roll", 2.),
            (3, "fxTouch", 3.),
            (4, "fxTouch", 7.),
            (5, "releaseFx", 5.),
        ] {
            custom.action = Action {
                slot: 0,
                kind: kind.into(),
                value,
            };
            custom.number = number;
            state.bindings.push(custom.clone());
        }
    }
    fn wire(midi: &mut Midi, app: &AppState, data: [u8; 3]) {
        let state = midi.state.clone();
        midi.dispatch(
            Message::parse(&data).unwrap(),
            123,
            app,
            &mut state.lock().unwrap(),
        );
    }

    #[test]
    fn port_loss_releases_only_held_actions_and_restores_normal_jog_speed() {
        mixing(|app, renderer| {
            let mut m = app.midi.lock().unwrap();
            prepare(&mut m);
            for bytes in [
                [0xb1, 0x21, 67],
                [0x91, 0x35, 127],
                [0x9c, 1, 127],
                [0x9c, 2, 127],
                [0x8c, 1, 0],
                [0x9c, 3, 127],
                [0x9c, 4, 127],
                [0x9c, 3, 0],
                [0x9c, 5, 127],
            ] {
                wire(&mut m, app, bytes);
            }
            renderer.render(&mut [0_f32; 4096], 2);
            let before = app.snapshot().unwrap();
            assert!(before.slots[0].rolling);
            assert_eq!(before.slots[0].loop_beats, 2.);
            assert_eq!(before.touch_kinds[0], 1 << 7);
            assert!(m.touched[1]);
            let feedback = app.input.take();
            assert!(feedback.iter().any(|a| a.kind == "roll" && a.value == 2.));
            assert!(feedback.iter().any(|a| a.kind == "jogTouch" && a.slot == 1));
            m.connect(None, app).unwrap();
            renderer.render(&mut [0_f32; 4096], 2);
            let after = app.snapshot().unwrap();
            assert!(m.held.is_empty() && !m.touched[1]);
            assert!(!after.slots[0].rolling);
            assert_eq!(after.touch_kinds[0], 0);
            assert!(after.slots[0].playing && after.slots[1].playing);
            renderer.render(&mut [0_f32; 9600], 2);
            let advance = app.snapshot().unwrap().slots[1].position - after.slots[1].position;
            assert!((advance - 0.1).abs() < 0.0001, "{advance}");
            assert!(app.input.take().is_empty());
        });
    }

    #[test]
    fn failed_release_is_retried_when_engine_accepts_commands_again() {
        mixing(|app, renderer| {
            let mut m = app.midi.lock().unwrap();
            prepare(&mut m);
            wire(&mut m, app, [0x9c, 1, 127]);
            let handle = app.output.lock().unwrap().as_ref().unwrap().handle.clone();
            for _ in 0..256 {
                let _ = handle.control(0, curado_audio::Control::Gain(0.8));
            }
            wire(&mut m, app, [0x9c, 1, 0]);
            assert_eq!(app.input.pending.lock().unwrap().len(), 1);
            renderer.render(&mut [0_f32; 512], 2);
            assert!(app.snapshot().unwrap().slots[0].rolling);
            app.retry_midi_ends();
            assert!(app.input.pending.lock().unwrap().is_empty());
            for _ in 0..4 {
                renderer.render(&mut [0_f32; 512], 2);
            }
            assert!(!app.snapshot().unwrap().slots[0].rolling);
        });
    }

    #[test]
    fn fader_feedback_is_bounded_coalesced_and_distinct_from_audio_dispatch() {
        let input = Input::default();
        for slot in 0..10 {
            input.record(Action {
                slot,
                kind: "gain".into(),
                value: 0.,
            });
        }
        for i in 0..1000 {
            input.record(Action {
                slot: 9,
                kind: "gain".into(),
                value: i as f64 / 1000.,
            });
        }
        let actions = input.take();
        assert_eq!(actions.len(), 8);
        assert_eq!(actions[0].slot, 2);
        assert_eq!(actions[7].value, 0.999);
        assert!(input.take().is_empty());
    }
}
