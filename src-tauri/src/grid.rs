//! The Launchpad Pro as a grid of pages, driven by curado itself next to the chosen MIDI input.
//! `curado-midi::grid` says what each pad does; this opens the ports, follows what else is
//! connected, sends actions and draws the lights from the engine's state. See docs/MIDI.md.

use crate::AppState;
use crossbeam_queue::ArrayQueue;
use curado_audio::{Action, Snapshot};
use curado_midi::grid::{self, GridMapping, GridPreset};
use curado_midi::message::{Kind, Message};
use curado_midi::preset::PresetAction;
use curado_midi::{ActionState, Color, Light, LightBoard};
use midir::{Ignore, MidiInput, MidiInputConnection, MidiOutput, MidiOutputConnection};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

/// How often curado looks for the grid, or notices it gone.
const SCAN_MS: u64 = 2000;
/// Lights follow the engine at 25 frames a second, and at once after a press.
const PAINT_MS: u64 = 40;

#[derive(Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GridPageInfo {
    pub id: String,
    pub title: String,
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
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct View {
    pub decks: [DeckView; 2],
    pub master_deck: usize,
    pub crossfader: f32,
    pub beat_fx: [bool; 3],
}

impl View {
    pub fn from_snapshot(s: &Snapshot) -> Self {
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
                })
                .unwrap_or_default()
        };
        Self {
            decks: [deck(0), deck(1)],
            master_deck: s.master_deck,
            crossfader: s.crossfader,
            beat_fx: std::array::from_fn(|u| s.beat_fx.get(u).is_some_and(|f| f.on)),
        }
    }
}

/// Which of eight pads a fader position falls on: the pad lit for it.
fn position_pad(x: f32) -> usize {
    (x.clamp(0., 1.) * 7.).round() as usize
}

/// The state a pad shows: lit bright when what it does is on or held, dim when it is ready.
pub fn state_of(m: &GridMapping, view: &View, held: bool) -> ActionState {
    if held {
        return ActionState::Active;
    }
    let a = &m.action;
    let deck = view.decks.get(a.slot);
    let on = |f: fn(&DeckView) -> bool| deck.is_some_and(f);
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
        "loop" => on(|d| d.looping),
        "loopBeats" | "toggleLoopBeats" => {
            deck.is_some_and(|d| d.looping && (d.loop_beats - a.value).abs() < 1e-6)
        }
        "beatFxOn" => view.beat_fx.get(a.slot).copied().unwrap_or(false),
        "crossfader" => m
            .position
            .is_some_and(|p| position_pad(view.crossfader) == position_pad(p as f32)),
        _ => false,
    };
    if active {
        ActionState::Active
    } else {
        ActionState::Available
    }
}

/// Every light of the grid for a page and what is connected.
pub fn lights(
    preset: &GridPreset,
    page: Option<usize>,
    provided: &BTreeSet<String>,
    view: &View,
    held: &HashMap<String, PresetAction>,
    modifiers: (bool, bool),
) -> BTreeMap<String, Light> {
    let mut out = BTreeMap::new();
    for m in preset.layer(page, provided) {
        let state = state_of(m, view, held.contains_key(&m.control));
        out.insert(m.control.clone(), Light::for_state(state, m.color));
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
    out.insert(preset.shift.clone(), modifier(modifiers.0, Color::White));
    out.insert(preset.delete.clone(), modifier(modifiers.1, Color::Red));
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

/// The engine value a pad that sets a position sends: the lit pad again returns to the centre.
pub fn position_value(position: f64, now: f32) -> f64 {
    if position_pad(now) == position_pad(position as f32) && (0.25..=0.75).contains(&position) {
        0.5
    } else {
        position
    }
}

pub struct Grid {
    preset: Option<GridPreset>,
    queue: Arc<ArrayQueue<Raw>>,
    input: Option<MidiInputConnection<()>>,
    output: Option<MidiOutputConnection>,
    board: Option<LightBoard>,
    port: Option<String>,
    enabled: bool,
    page: Option<usize>,
    provided: BTreeSet<String>,
    shift: bool,
    delete: bool,
    held: HashMap<String, PresetAction>,
    next_scan: u64,
    next_paint: u64,
    error: Option<String>,
}

impl Grid {
    pub fn new(enabled: bool) -> Self {
        Self {
            preset: grid::bundled().into_iter().next(),
            queue: Arc::new(ArrayQueue::new(256)),
            input: None,
            output: None,
            board: None,
            port: None,
            enabled,
            page: None,
            provided: BTreeSet::new(),
            shift: false,
            delete: false,
            held: HashMap::new(),
            next_scan: 0,
            next_paint: 0,
            error: None,
        }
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
                    })
                    .collect()
            })
            .unwrap_or_default();
        GridStatus {
            enabled: self.enabled,
            port: self.port.clone(),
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
            error: self.error.clone(),
        }
    }

    /// On by default. Off lets another program (the nu9ve agent) have the Launchpad.
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        if !enabled {
            self.close();
        }
        self.next_scan = 0;
    }

    /// The capabilities of what else is connected: the DDJ-SB brings a mixer.
    pub fn set_provided(&mut self, provided: BTreeSet<String>, app: &AppState) {
        if provided == self.provided {
            return;
        }
        self.provided = provided;
        self.release_all(app);
        self.follow_pages();
        self.next_paint = 0;
    }

    /// Keeps the page among the visible ones; the first one when it went away.
    fn follow_pages(&mut self) {
        let Some(preset) = &self.preset else { return };
        let visible = preset.visible_pages(&self.provided);
        if !self.page.is_some_and(|p| visible.contains(&p)) {
            self.page = visible.first().copied();
        }
    }

    fn close(&mut self) {
        if let (Some(board), Some(output)) = (&mut self.board, &mut self.output) {
            for message in board.blackout() {
                let _ = output.send(&message);
            }
        }
        self.input = None;
        self.output = None;
        self.board = None;
        self.port = None;
        self.shift = false;
        self.delete = false;
        self.held.clear();
        while self.queue.pop().is_some() {}
    }

    fn scan(&mut self) {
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
        if let Some(port) = self.port.clone() {
            if !names.contains(&port) {
                self.close();
                self.error = Some(format!("{port} se desconectó."));
            }
            return;
        }
        let Some(name) = names.iter().find(|n| profile.matches(n)).cloned() else {
            return;
        };
        if let Err(e) = self.open(input, &name) {
            self.close();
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
        let input = input
            .connect(
                &port,
                "curado grid input",
                move |_, data, _| {
                    if data.len() >= 3 && matches!(data[0] & 0xf0, 0x80 | 0x90 | 0xb0) {
                        let _ = queue.push(Raw {
                            status: data[0],
                            number: data[1],
                            value: data[2],
                        });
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
        self.input = Some(input);
        self.output = Some(output);
        self.board = Some(board);
        self.port = Some(name.to_string());
        self.error = None;
        self.follow_pages();
        self.next_paint = 0;
        Ok(())
    }

    /// Reads presses, sends actions and repaints. `local` takes what belongs to the interface.
    pub fn tick(&mut self, now: u64, app: &AppState, local: &dyn Fn(usize, &'static str, f64)) {
        if now >= self.next_scan {
            self.next_scan = now + SCAN_MS;
            if self.enabled {
                self.scan();
            }
        }
        if self.input.is_none() {
            return;
        }
        let mut pressed = false;
        for _ in 0..64 {
            let Some(raw) = self.queue.pop() else { break };
            let Some(message) = Message::parse(&[raw.status, raw.number, raw.value]) else {
                continue;
            };
            if matches!(message.key.kind, Kind::Note | Kind::Cc) {
                self.press(message, app, local);
                pressed = true;
            }
        }
        if pressed || now >= self.next_paint {
            self.next_paint = now + PAINT_MS;
            self.paint(app);
        }
    }

    fn press(
        &mut self,
        message: Message,
        app: &AppState,
        local: &dyn Fn(usize, &'static str, f64),
    ) {
        let down = message.value > 0;
        let Some(preset) = &self.preset else { return };
        let Some(control) = preset.profile.control_by_key(message.key) else {
            return;
        };
        let id = control.id.clone();
        let is_shift = id == preset.shift;
        let is_delete = id == preset.delete;
        let page_button = preset
            .page_controls
            .iter()
            .position(|c| *c == id)
            .map(|i| preset.visible_pages(&self.provided).get(i).copied());
        let mapping = preset
            .find(self.page, &self.provided, &id)
            .map(|m| (m.pressed(self.shift, self.delete).clone(), m.position));
        if is_shift {
            self.shift = down;
            return;
        }
        if is_delete {
            self.delete = down;
            return;
        }
        if let Some(page) = page_button {
            if let (true, Some(page)) = (down, page) {
                self.release_all(app);
                self.page = Some(page);
            }
            return;
        }
        if !down {
            if let Some(action) = self.held.remove(&id) {
                release(&action, app, &mut self.error);
            }
            return;
        }
        let Some((action, position)) = mapping else {
            return;
        };
        self.held.insert(id, action.clone());
        let result = match (action.kind.as_str(), position) {
            (kind, Some(p)) => {
                let now = app.snapshot().map_or(0.5, |s| s.crossfader);
                match crate::midi::continuous(kind, position_value(p, now), None) {
                    Some(value) => app.action(engine(&action, value)),
                    None => Ok(()),
                }
            }
            ("listMove" | "bankMove", _) => {
                local(action.slot, local_kind(&action.kind), action.value);
                Ok(())
            }
            ("listLoad", _) => {
                local(action.slot, "listLoad", 0.);
                Ok(())
            }
            (kind, _) if crate::midi::is_toggle(kind) => {
                match app.toggled(&engine(&action, action.value)) {
                    Some(value) => app.action(engine(&action, value)),
                    None => Ok(()),
                }
            }
            _ => app.action(engine(&action, action.value)),
        };
        self.error = result.err();
    }

    /// Held pads end what they hold (roll, release FX) before the layout under them changes.
    fn release_all(&mut self, app: &AppState) {
        for (_, action) in self.held.drain() {
            release(&action, app, &mut self.error);
        }
        self.shift = false;
        self.delete = false;
    }

    fn paint(&mut self, app: &AppState) {
        let Some(preset) = &self.preset else { return };
        let view = app
            .snapshot()
            .map(|s| View::from_snapshot(&s))
            .unwrap_or_default();
        let wanted = lights(
            preset,
            self.page,
            &self.provided,
            &view,
            &self.held,
            (self.shift, self.delete),
        );
        let (Some(board), Some(output)) = (&mut self.board, &mut self.output) else {
            return;
        };
        for message in board.update(&wanted) {
            if let Err(e) = output.send(&message) {
                self.error = Some(e.to_string());
                break;
            }
        }
    }
}

impl Drop for Grid {
    fn drop(&mut self) {
        self.close();
    }
}

fn local_kind(kind: &str) -> &'static str {
    match kind {
        "bankMove" => "bankMove",
        _ => "listMove",
    }
}

fn engine(action: &PresetAction, value: f64) -> Action {
    Action {
        slot: action.slot,
        kind: action.kind.clone(),
        value,
    }
}

fn release(action: &PresetAction, app: &AppState, error: &mut Option<String>) {
    let end = match action.kind.as_str() {
        "roll" => "rollEnd",
        "releaseFx" => "releaseEnd",
        _ => return,
    };
    if let Err(e) = app.action(engine(action, 0.).with_kind(end)) {
        *error = Some(e);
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

    fn launchpad() -> GridPreset {
        grid::bundled().into_iter().next().unwrap()
    }

    fn lit(lights: &BTreeMap<String, Light>, id: &str) -> Light {
        lights.get(id).copied().unwrap_or(Light::OFF)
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
        let l = lights(&lp, page, &alone, &view, &held, (false, false));
        // Hot cue 1 is saved, 2 is not: bright against dim, both pink.
        assert_eq!(
            lit(&l, "pad-1-1"),
            Light::for_state(ActionState::Active, Color::Pink)
        );
        assert_eq!(
            lit(&l, "pad-1-2"),
            Light::for_state(ActionState::Available, Color::Pink)
        );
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
        // The page button of the shown page is bright; no others exist alone.
        assert!(!lit(&l, "right-1").dim);
        assert!(lit(&l, "right-2").is_off());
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
        let l = lights(&lp, page, &mixer, &View::default(), &held, (true, false));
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
                    for action in [Some(&m.action), m.shift.as_ref(), m.delete.as_ref()]
                        .into_iter()
                        .flatten()
                    {
                        if matches!(action.kind.as_str(), "listMove" | "listLoad" | "bankMove") {
                            continue;
                        }
                        let value = match m.position {
                            Some(p) => crate::midi::continuous(&action.kind, p, None).unwrap(),
                            None => action.value,
                        };
                        let a = engine(action, value);
                        assert!(a.validate().is_ok(), "{} {a:?}", m.control);
                        if let Some(end) = match action.kind.as_str() {
                            "roll" => Some("rollEnd"),
                            "releaseFx" => Some("releaseEnd"),
                            _ => None,
                        } {
                            assert!(engine(action, 0.).with_kind(end).validate().is_ok());
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_crossfader_pad_sets_its_place_and_the_lit_middle_returns_to_centre() {
        assert_eq!(position_value(0., 0.5), 0.);
        assert_eq!(position_value(1., 0.), 1.);
        let third = 3. / 7.;
        assert_eq!(position_value(third, 0.), third);
        assert_eq!(position_value(third, third as f32), 0.5);
        // An end pressed again stays at the end.
        assert_eq!(position_value(0., 0.), 0.);
    }
}
