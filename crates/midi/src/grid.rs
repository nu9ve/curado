//! Pages for a grid controller (the Launchpad Pro), which change with what else is connected.
//! See docs/MIDI.md#grid-controllers.
//!
//! A grid preset names curado's commands like a [`crate::preset`] mapping does, and adds what a
//! grid needs: a color per pad, pages chosen with a column of buttons, a Shift and a Delete
//! layer, pads that set a fader's position, and conditions on what the rest of the set-up
//! provides. With a mixer connected (the DDJ-SB says `"provides": ["mixer"]`), the pages and
//! pads that duplicate it go away and others take their place.

use crate::preset::{commands, resolve, Argument, PresetAction};
use nu9ve_midi::map::{Argument as MapArgument, DeviceMap, MapFile, Mapping};
use nu9ve_midi::profile::{Profile, NOVATION_LAUNCHPAD_PRO_V2};
use nu9ve_midi::Color;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

/// An argument object, as a map file writes it.
pub type Object = serde_json::Map<String, Value>;

/// What a controller can bring to a set-up. A grid page or pad can depend on it.
pub const CAPABILITIES: [&str; 1] = ["mixer"];

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Condition {
    /// Only while something connected provides this.
    #[serde(default)]
    pub when: Option<String>,
    /// Only while nothing connected provides this.
    #[serde(default)]
    pub unless: Option<String>,
}

impl Condition {
    pub fn holds(&self, provided: &BTreeSet<String>) -> bool {
        self.when.as_ref().is_none_or(|c| provided.contains(c))
            && self.unless.as_ref().is_none_or(|c| !provided.contains(c))
    }

    fn validate(&self) -> Result<(), String> {
        for capability in self.when.iter().chain(&self.unless) {
            if !CAPABILITIES.contains(&capability.as_str()) {
                return Err(format!("unknown capability {capability}"));
            }
        }
        Ok(())
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Alternative {
    action: String,
    #[serde(default)]
    argument: Argument,
    /// The pad's color while this layer's modifier is held, so the change shows.
    #[serde(default)]
    color: Option<String>,
    /// For a pad with a position: this layer moves the control by this much of its travel from
    /// where it is, instead of setting the position (Shift on a kill raises the band a step).
    #[serde(default)]
    step: Option<f64>,
    /// With `step`: the move goes toward the pad's position, up or down, by the step's size
    /// (Shift on a column of pads fine-tunes it).
    #[serde(default)]
    toward: bool,
    /// `"both"`: a held action lasts while the pad and this layer's modifier are both held, so
    /// letting go of either ends it. `"pad"`, the default: the pad alone decides.
    #[serde(default)]
    hold: Option<String>,
}

/// A relative move of a layer, as a part of the control's travel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    pub by: f64,
    /// Toward the pad's position rather than in the sign of `by`.
    pub toward: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    control: String,
    action: String,
    /// Kept as written: the agent's map carries it, compared by canonical JSON.
    #[serde(default)]
    argument: Object,
    color: String,
    /// The color while the pad only offers its action (dim), when it is not `color`: an empty
    /// hot cue dim white, a saved one bright pink.
    #[serde(default)]
    idle: Option<String>,
    /// For a continuous command: the position, 0–1 of its travel, a press sets.
    #[serde(default)]
    position: Option<f64>,
    /// How a pad with a position shows the value: `bar` (default) or `point`.
    #[serde(default)]
    show: Option<Show>,
    #[serde(default)]
    shift: Option<Alternative>,
    #[serde(default)]
    delete: Option<Alternative>,
    /// With the second modifier (Click on the Launchpad) held.
    #[serde(default)]
    click: Option<Alternative>,
    #[serde(flatten)]
    condition: Condition,
}

/// How pads that set a position show where the value is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Show {
    /// Lit up to the value, like a meter: a column of pads as a fader.
    #[default]
    Bar,
    /// Only the pad at the value: the crossfader, a kill, a bipolar knob.
    Point,
    /// Lit while a centred control is away from its centre: a pad that brings it back, and
    /// from the centre sends it to its position (the filter pad).
    Away,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct InitEntry {
    action: String,
    #[serde(default)]
    argument: Argument,
    #[serde(flatten)]
    condition: Condition,
}

/// The grid's own actions, outside the catalog: they change the grid or the app's mode.
pub const PAGE_NEXT: &str = "pageNext";
pub const PAGE_PREVIOUS: &str = "pagePrevious";
/// `value` 1 is mix, 0 is player.
pub const MODE: &str = "mode";
/// Moves a loop by its own length (a beat jump of the loop's beats), back or forth.
pub const LOOP_MOVE: &str = "loopMove";
/// Sets a deck's speed back to its track's own tempo.
pub const TEMPO_RESET: &str = "tempoReset";
/// Holds a beat FX of this kind on its unit while the pad is down.
pub const BEAT_TOUCH: &str = "beatTouch";

/// The id of a grid action, read as an action with a value, or `None` for a catalog command.
fn grid_action(id: &str, argument: &Argument) -> Option<Result<PresetAction, String>> {
    let action = |kind: &str, value: f64| PresetAction {
        slot: 0,
        kind: kind.into(),
        value,
    };
    let at = |name: &Option<String>, names: &[&str]| {
        name.as_deref()
            .and_then(|n| names.iter().position(|x| *x == n))
            .ok_or_else(|| format!("{id}: the argument does not fit"))
    };
    let deck = || at(&argument.deck, &["a", "b"]);
    Some(match id {
        "loop.move" => match argument.value {
            Some(v) if v == 1. || v == -1. => deck().map(|slot| PresetAction {
                slot,
                ..action(LOOP_MOVE, v)
            }),
            _ => Err("loop.move takes a deck and value 1 or -1".into()),
        },
        "deck.tempo_reset" => deck().map(|slot| PresetAction {
            slot,
            ..action(TEMPO_RESET, 0.)
        }),
        "fx.beat_touch" => match argument.value {
            Some(v) if v >= 0. && v.fract() == 0. => {
                at(&argument.unit, &["a", "b", "master"]).map(|slot| PresetAction {
                    slot,
                    ..action(BEAT_TOUCH, v)
                })
            }
            _ => Err("fx.beat_touch takes a unit and a beat FX kind".into()),
        },
        "surface.page.next" => Ok(action(PAGE_NEXT, 0.)),
        "surface.page.previous" => Ok(action(PAGE_PREVIOUS, 0.)),
        "app.mode" => match argument.value {
            Some(v) if v == 0. || v == 1. => Ok(action(MODE, v)),
            _ => Err("app.mode takes value 0 (player) or 1 (mix)".into()),
        },
        _ => return None,
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PageEntry {
    id: String,
    title: String,
    color: String,
    #[serde(flatten)]
    condition: Condition,
    mappings: Vec<Entry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Modifiers {
    shift: String,
    delete: String,
    /// A second Shift, for a third layer.
    #[serde(default)]
    click: Option<String>,
}

/// The modifiers held at a press. A layer for Delete wins, then Click, then Shift.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mods {
    pub shift: bool,
    pub delete: bool,
    pub click: bool,
}

impl Mods {
    pub const NONE: Mods = Mods {
        shift: false,
        delete: false,
        click: false,
    };
    pub const SHIFT: Mods = Mods {
        shift: true,
        ..Mods::NONE
    };
    pub const DELETE: Mods = Mods {
        delete: true,
        ..Mods::NONE
    };
    pub const CLICK: Mods = Mods {
        click: true,
        ..Mods::NONE
    };
    pub fn any(self) -> bool {
        self.shift || self.delete || self.click
    }
}

/// One layer of a pad: what it does, and how it shows and moves, while its modifier is held.
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    pub action: PresetAction,
    pub color: Option<Color>,
    pub step: Option<Step>,
    /// What it starts ends when its modifier is let go too, not only the pad.
    pub with_modifier: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GridFile {
    profile: String,
    #[serde(default)]
    notes: Vec<String>,
    modifiers: Modifiers,
    /// The buttons that choose a page, in order: the first shown page on the first.
    #[serde(rename = "pageControls")]
    page_controls: Vec<String>,
    pages: Vec<PageEntry>,
    /// On every page.
    mappings: Vec<Entry>,
    /// Sent once to each new engine while the grid is connected, as a preset's `init`.
    #[serde(default)]
    init: Vec<InitEntry>,
}

/// One pad or button and what it does.
#[derive(Clone, Debug, PartialEq)]
pub struct GridMapping {
    pub control: String,
    /// The catalog id and argument as the file writes them: what the agent's map routes.
    pub id: String,
    pub argument: Object,
    pub action: PresetAction,
    pub color: Color,
    /// The dim color when it differs from `color`.
    pub idle: Option<Color>,
    /// Set for a pad that puts a continuous command at this part of its travel.
    pub position: Option<f64>,
    pub show: Show,
    /// With Shift, Delete or Click held.
    pub shift: Option<Layer>,
    pub delete: Option<Layer>,
    pub click: Option<Layer>,
    pub condition: Condition,
}

impl GridMapping {
    /// The layer the held modifiers choose, if the pad has one: Delete, then Click, then Shift.
    pub fn layer(&self, m: Mods) -> Option<&Layer> {
        self.layer_and_modifier(m).map(|(layer, _)| layer)
    }

    /// The layer a press takes and the one modifier that chose it.
    fn layer_and_modifier(&self, m: Mods) -> Option<(&Layer, Mods)> {
        [
            (m.delete, &self.delete, Mods::DELETE),
            (m.click, &self.click, Mods::CLICK),
            (m.shift, &self.shift, Mods::SHIFT),
        ]
        .into_iter()
        .find_map(|(held, layer, which)| layer.as_ref().filter(|_| held).map(|l| (l, which)))
    }

    /// The modifier whose release also ends what a press with these modifiers starts, when its
    /// layer says `"hold": "both"`.
    pub fn held_with(&self, m: Mods) -> Option<Mods> {
        self.layer_and_modifier(m)
            .filter(|(layer, _)| layer.with_modifier)
            .map(|(_, which)| which)
    }

    /// What a press does with these modifiers held.
    pub fn pressed(&self, m: Mods) -> &PresetAction {
        self.layer(m).map_or(&self.action, |l| &l.action)
    }

    /// A relative move with these modifiers held, when that layer has one.
    pub fn step_with(&self, m: Mods) -> Option<Step> {
        self.layer(m).and_then(|l| l.step)
    }

    /// The color a pad shows with these modifiers held: a layer that changes what it does can
    /// change its color too (loops turn yellow for roll under Shift).
    pub fn color_with(&self, m: Mods) -> Option<Color> {
        self.layer(m).and_then(|l| l.color)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    pub id: String,
    pub title: String,
    pub color: Color,
    pub condition: Condition,
    pub mappings: Vec<GridMapping>,
}

#[derive(Clone, Debug)]
pub struct GridPreset {
    pub profile: Profile,
    pub notes: Vec<String>,
    pub shift: String,
    pub delete: String,
    pub click: Option<String>,
    pub page_controls: Vec<String>,
    pub pages: Vec<Page>,
    pub mappings: Vec<GridMapping>,
    pub init: Vec<(PresetAction, Condition)>,
}

fn color(name: &str) -> Result<Color, String> {
    Color::from_name(name).ok_or_else(|| format!("unknown color {name}"))
}

impl GridPreset {
    pub fn from_json(profile: &str, text: &str) -> Result<Self, String> {
        let profile = Profile::from_json(profile)?;
        let file: GridFile = serde_json::from_str(text).map_err(|e| e.to_string())?;
        if file.profile != profile.id {
            return Err(format!("{} pages refer to {}", profile.id, file.profile));
        }
        let commands = commands()?;
        let known = |id: &str| {
            profile
                .control(id)
                .map(|_| ())
                .ok_or_else(|| format!("{}: unknown control {id}", profile.id))
        };
        let read = |id: &str, argument: &Argument| {
            grid_action(id, argument).unwrap_or_else(|| resolve(&commands, id, argument))
        };
        let mapping = |entry: Entry| -> Result<GridMapping, String> {
            known(&entry.control)?;
            entry.condition.validate()?;
            let continuous = commands.get(&entry.action).is_some_and(|c| c.continuous);
            let argument: Argument =
                serde_json::from_value(serde_json::Value::Object(entry.argument.clone()))
                    .map_err(|e| format!("{}: {e}", entry.control))?;
            let mut action = read(&entry.action, &argument)?;
            match (continuous, entry.position) {
                (true, Some(p)) if (0. ..=1.).contains(&p) => action.value = p,
                (false, None) => {}
                _ => {
                    return Err(format!(
                        "{}: a pad sets a position only for a continuous command",
                        entry.control
                    ))
                }
            }
            if entry.show.is_some() && entry.position.is_none() {
                return Err(format!(
                    "{}: only a pad with a position shows it",
                    entry.control
                ));
            }
            let layer_color = |a: &Option<Alternative>| {
                a.as_ref()
                    .and_then(|a| a.color.as_deref())
                    .map(color)
                    .transpose()
            };
            let layer_step = |a: &Option<Alternative>| -> Result<Option<Step>, String> {
                let Some(a) = a.as_ref() else {
                    return Ok(None);
                };
                let Some(step) = a.step else {
                    if a.toward {
                        return Err(format!("{}: toward goes with a step", entry.control));
                    }
                    return Ok(None);
                };
                let continuous = commands.get(&a.action).is_some_and(|c| c.continuous);
                if entry.position.is_none() || !continuous || !(-1. ..=1.).contains(&step) {
                    return Err(format!(
                        "{}: a step is for a continuous layer of a pad with a position, within ±1",
                        entry.control
                    ));
                }
                Ok(Some(Step {
                    by: step,
                    toward: a.toward,
                }))
            };
            let layer = |a: &Option<Alternative>| -> Result<Option<Layer>, String> {
                let Some(alt) = a else { return Ok(None) };
                let with_modifier = match alt.hold.as_deref() {
                    None | Some("pad") => false,
                    Some("both") => true,
                    Some(other) => {
                        return Err(format!(
                            "{}: hold is \"pad\" or \"both\", not {other:?}",
                            entry.control
                        ))
                    }
                };
                Ok(Some(Layer {
                    action: read(&alt.action, &alt.argument)?,
                    color: layer_color(a)?,
                    step: layer_step(a)?,
                    with_modifier,
                }))
            };
            let shift = layer(&entry.shift)?;
            let delete = layer(&entry.delete)?;
            let click = layer(&entry.click)?;
            Ok(GridMapping {
                control: entry.control,
                id: entry.action,
                argument: entry.argument,
                action,
                color: color(&entry.color)?,
                idle: entry.idle.as_deref().map(color).transpose()?,
                position: entry.position,
                show: entry.show.unwrap_or_default(),
                shift,
                delete,
                click,
                condition: entry.condition,
            })
        };
        let mappings = file
            .mappings
            .into_iter()
            .map(mapping)
            .collect::<Result<Vec<_>, _>>()?;
        let mut pages = Vec::new();
        let mut ids = BTreeSet::new();
        for page in file.pages {
            if !ids.insert(page.id.clone()) {
                return Err(format!("page {} twice", page.id));
            }
            page.condition.validate()?;
            pages.push(Page {
                color: color(&page.color)?,
                mappings: page
                    .mappings
                    .into_iter()
                    .map(mapping)
                    .collect::<Result<_, _>>()?,
                id: page.id,
                title: page.title,
                condition: page.condition,
            });
        }
        for id in [&file.modifiers.shift, &file.modifiers.delete]
            .into_iter()
            .chain(&file.modifiers.click)
            .chain(&file.page_controls)
        {
            known(id)?;
        }
        let init = file
            .init
            .into_iter()
            .map(|i| {
                i.condition.validate()?;
                Ok((resolve(&commands, &i.action, &i.argument)?, i.condition))
            })
            .collect::<Result<_, String>>()?;
        let preset = Self {
            init,
            notes: profile.notes.iter().cloned().chain(file.notes).collect(),
            profile,
            shift: file.modifiers.shift,
            delete: file.modifiers.delete,
            click: file.modifiers.click,
            page_controls: file.page_controls,
            pages,
            mappings,
        };
        preset.check_layers()?;
        Ok(preset)
    }

    /// Every combination of what is connected gives each control one meaning at most, and no
    /// mapping lands on a modifier or a page button.
    fn check_layers(&self) -> Result<(), String> {
        let reserved: BTreeSet<&str> = [self.shift.as_str(), self.delete.as_str()]
            .into_iter()
            .chain(self.click.as_deref())
            .chain(self.page_controls.iter().map(String::as_str))
            .collect();
        if reserved.len() != self.page_controls.len() + 2 + usize::from(self.click.is_some()) {
            return Err("a modifier or page button twice".into());
        }
        for provided in every_set_up() {
            let shown = self.visible_pages(&provided);
            if shown.is_empty() {
                return Err(format!("no page with {provided:?}"));
            }
            if shown.len() > self.page_controls.len() {
                return Err(format!("more pages than page buttons with {provided:?}"));
            }
            for page in shown {
                let mut seen = BTreeSet::new();
                for m in self.layer(Some(page), &provided) {
                    if reserved.contains(m.control.as_str()) || !seen.insert(m.control.as_str()) {
                        return Err(format!(
                            "{} twice on page {} with {provided:?}",
                            m.control, self.pages[page].id
                        ));
                    }
                }
            }
        }
        Ok(())
    }

    /// The pages shown with what is connected now, as indexes into `pages`.
    pub fn visible_pages(&self, provided: &BTreeSet<String>) -> Vec<usize> {
        (0..self.pages.len())
            .filter(|&i| self.pages[i].condition.holds(provided))
            .collect()
    }

    /// What every control does on a page with what is connected now.
    pub fn layer<'a>(
        &'a self,
        page: Option<usize>,
        provided: &'a BTreeSet<String>,
    ) -> impl Iterator<Item = &'a GridMapping> + 'a {
        let page = page.and_then(|i| self.pages.get(i)).into_iter();
        self.mappings
            .iter()
            .chain(page.flat_map(|p| p.mappings.iter()))
            .filter(move |m| m.condition.holds(provided))
    }

    /// The mapping of one control on a page.
    pub fn find<'a>(
        &'a self,
        page: Option<usize>,
        provided: &'a BTreeSet<String>,
        control: &str,
    ) -> Option<&'a GridMapping> {
        self.layer(page, provided).find(|m| m.control == control)
    }
}

/// The catalog ids of the modifiers, momentary actions of curado's own (docs/MIDI.md, ADR-051).
pub const SHIFT_ACTION: &str = "grid.shift";
pub const DELETE_ACTION: &str = "grid.delete";
pub const CLICK_ACTION: &str = "grid.click";
/// `surface.page.<id>` goes to that page (nu9ve-surface-v1 §11).
pub const PAGE_PREFIX: &str = "surface.page.";
/// The person's copy of the grid, per profile, next to the agent's maps: `controllers/<profile|_>/`.
/// Its name is not an app's, so the agent and nüün leave it alone (§6 reads `<app>.json` only).
pub const SOURCE_FILE: &str = "curado.grid.json";
/// The plain map the agent reads (§6), written by curado for the page shown.
pub const MAP_FILE: &str = "curado.json";

/// One routed mapping of the plain map: what a control sends to curado through the agent.
#[derive(Clone, Debug, PartialEq)]
pub struct Routed {
    pub control: String,
    pub action: String,
    /// `None` when the argument is empty.
    pub argument: Option<Object>,
    /// Set only where two controls of the page share an action and argument but not a color: the
    /// agent keys a state by action and argument, so only a mapping's color tells them apart.
    pub color: Option<Color>,
}

impl GridPreset {
    /// A grid file written by the person (or the bundled one): its profile must be one curado knows.
    pub fn read(text: &str) -> Result<Self, String> {
        #[derive(Deserialize)]
        struct Head {
            profile: String,
        }
        let head: Head = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let profile = BUNDLED
            .iter()
            .map(|(profile, _)| *profile)
            .find(|p| Profile::from_json(p).is_ok_and(|p| p.id == head.profile))
            .ok_or_else(|| format!("unknown profile {}", head.profile))?;
        Self::from_json(profile, text)
    }

    /// The bundled file this preset came from, for a person who wants their own copy.
    pub fn bundled_text(&self) -> Option<&'static str> {
        BUNDLED
            .iter()
            .find(|(p, _)| Profile::from_json(p).is_ok_and(|p| p.id == self.profile.id))
            .map(|(_, text)| *text)
    }

    /// What every control of the page shown sends through the agent: the page's pads with their
    /// position in the argument (so each pad of a column has its own state), the modifiers as
    /// momentary actions and the page buttons as `surface.page.<id>` of the pages shown.
    pub fn routed(&self, page: Option<usize>, provided: &BTreeSet<String>) -> Vec<Routed> {
        let mut out: Vec<(Routed, Color)> = Vec::new();
        for m in self.layer(page, provided) {
            let mut argument = m.argument.clone();
            if let Some(p) = m.position {
                argument.insert("position".into(), json!(p));
            }
            out.push((
                Routed {
                    control: m.control.clone(),
                    action: m.id.clone(),
                    argument: (!argument.is_empty()).then_some(argument),
                    color: None,
                },
                m.color,
            ));
        }
        let plain = |control: &str, action: &str| Routed {
            control: control.into(),
            action: action.into(),
            argument: None,
            color: None,
        };
        for (control, action) in [(&self.shift, SHIFT_ACTION), (&self.delete, DELETE_ACTION)]
            .into_iter()
            .chain(self.click.as_ref().map(|c| (c, CLICK_ACTION)))
        {
            out.push((plain(control, action), Color::White));
        }
        for (button, index) in self.page_controls.iter().zip(self.visible_pages(provided)) {
            let p = &self.pages[index];
            out.push((plain(button, &format!("{PAGE_PREFIX}{}", p.id)), p.color));
        }
        // serde_json's map keeps its keys sorted, so the text is canonical (nu9ve-json-v1).
        let key = |r: &Routed| {
            (
                r.action.clone(),
                r.argument
                    .as_ref()
                    .map(|a| Value::Object(a.clone()).to_string()),
            )
        };
        let mut colors: BTreeMap<_, BTreeSet<&'static str>> = BTreeMap::new();
        for (r, c) in &out {
            colors.entry(key(r)).or_default().insert(c.name());
        }
        out.iter()
            .map(|(r, c)| Routed {
                color: (colors[&key(r)].len() > 1).then_some(*c),
                ..r.clone()
            })
            .collect()
    }

    /// The plain map of nu9ve-surface-v1 §6 for the page shown, as the agent reads it. Until the
    /// agent carries pages (§11, §10.5), curado writes it again when the page changes.
    ///
    /// Every other control of the grid is mapped to `surface.none`, so the `grid` class of curado's
    /// map (controller-map §7, ADR-054) never fills the Launchpad's free buttons: the grid's pages
    /// stay curado's own. The agent leaves `surface.none` out of what it routes.
    pub fn device_map(&self, page: Option<usize>, provided: &BTreeSet<String>) -> DeviceMap {
        let mut mappings: Vec<Mapping> = self
            .routed(page, provided)
            .into_iter()
            .map(|r| Mapping {
                control: Some(r.control),
                key: None,
                action: r.action,
                argument: r.argument.map(MapArgument::Object),
                color: r.color,
            })
            .collect();
        let routed: BTreeSet<String> = mappings.iter().filter_map(|m| m.control.clone()).collect();
        let free: Vec<Mapping> = self
            .profile
            .controls
            .iter()
            .filter(|c| c.mirror_of.is_none() && !routed.contains(&c.id))
            .filter(|c| self.profile.page_control.as_deref() != Some(c.id.as_str()))
            .map(|c| Mapping {
                control: Some(c.id.clone()),
                key: None,
                action: nu9ve_midi::NONE.to_owned(),
                argument: None,
                color: None,
            })
            .collect();
        mappings.extend(free);
        DeviceMap {
            matches: self.profile.ports.first().cloned().unwrap_or_default(),
            profile: Some(self.profile.id.clone()),
            mappings,
            zones: Vec::new(),
            modes: None,
        }
    }

    /// The whole map file (§6) for the page shown.
    /// `others` are the entries below the grid's: the port curado's own MIDI has open, if any. The
    /// class entries of `classes.json` follow (controller-map §7.3).
    pub fn map_file(
        &self,
        page: Option<usize>,
        provided: &BTreeSet<String>,
        others: &[DeviceMap],
    ) -> Value {
        let mut devices = vec![self.device_map(page, provided)];
        devices.extend(others.iter().cloned());
        let file: MapFile = crate::class::map_file(devices);
        serde_json::to_value(file).expect("a map file is JSON")
    }

    /// Every action the agent may send curado for this grid, on any page and set-up: what a
    /// pad does without a modifier, the modifiers and the pages. Layers stay curado's: the agent
    /// sends the pad's own action and curado reads the layer by the control.
    pub fn catalog(&self) -> Vec<String> {
        let mut ids: BTreeSet<String> = self
            .mappings
            .iter()
            .chain(self.pages.iter().flat_map(|p| &p.mappings))
            .map(|m| m.id.clone())
            .collect();
        ids.extend([SHIFT_ACTION, DELETE_ACTION].map(String::from));
        if self.click.is_some() {
            ids.insert(CLICK_ACTION.into());
        }
        ids.extend(self.pages.iter().map(|p| format!("{PAGE_PREFIX}{}", p.id)));
        ids.into_iter().collect()
    }
}

/// Every set of capabilities a set-up can have.
fn every_set_up() -> Vec<BTreeSet<String>> {
    let mut sets = vec![BTreeSet::new()];
    for capability in CAPABILITIES {
        for set in sets.clone() {
            let mut with = set;
            with.insert(capability.to_string());
            sets.push(with);
        }
    }
    sets
}

const BUNDLED: &[(&str, &str)] = &[(
    NOVATION_LAUNCHPAD_PRO_V2,
    include_str!("../presets/novation-launchpad-pro.json"),
)];

pub fn bundled() -> Vec<GridPreset> {
    BUNDLED
        .iter()
        .filter_map(|(profile, text)| GridPreset::from_json(profile, text).ok())
        .collect()
}

/// The grid preset for a port name, if curado drives that controller as a grid.
pub fn for_port(port: &str) -> Option<GridPreset> {
    bundled().into_iter().find(|p| p.profile.matches(port))
}

/// Whether curado drives this port as a grid, by itself, outside the one chosen input.
pub fn is_grid_port(port: &str) -> bool {
    for_port(port).is_some()
}

/// Group-by-control view of a layer, for tests and the interface.
pub fn layer_map<'a>(
    preset: &'a GridPreset,
    page: Option<usize>,
    provided: &'a BTreeSet<String>,
) -> BTreeMap<&'a str, &'a GridMapping> {
    preset
        .layer(page, provided)
        .map(|m| (m.control.as_str(), m))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn provided(names: &[&str]) -> BTreeSet<String> {
        names.iter().map(|n| n.to_string()).collect()
    }

    fn launchpad() -> GridPreset {
        GridPreset::from_json(NOVATION_LAUNCHPAD_PRO_V2, BUNDLED[0].1).unwrap()
    }

    #[test]
    fn the_bundled_grid_reads_and_is_found_by_its_port() {
        assert_eq!(bundled().len(), BUNDLED.len());
        assert!(is_grid_port("Launchpad Pro Standalone Port"));
        assert!(!is_grid_port("DDJ-SB MIDI"));
    }

    #[test]
    fn alone_the_launchpad_mixes_and_with_a_mixer_it_hands_the_mix_over() {
        let lp = launchpad();
        let alone = provided(&[]);
        let mixer = provided(&["mixer"]);
        let shown = |p: &BTreeSet<String>| -> Vec<&str> {
            lp.visible_pages(p)
                .into_iter()
                .map(|i| lp.pages[i].id.as_str())
                .collect()
        };
        assert_eq!(
            shown(&alone),
            ["deck", "mix", "eq", "fx", "sampler", "library"]
        );
        assert_eq!(shown(&mixer), ["pads", "fx", "sampler", "library"]);
        // The filter column needs the FILTER color effect alone; the DDJ-SB sets it itself.
        assert!(lp
            .init
            .iter()
            .all(|(a, c)| a.kind == "colorFx" && !c.holds(&mixer)));

        let deck = layer_map(&lp, Some(lp.visible_pages(&alone)[0]), &alone);
        // The bottom row is the crossfader, ends at 0 and 1.
        assert_eq!(deck["bottom-1"].action.kind, "crossfader");
        assert_eq!(deck["bottom-1"].position, Some(0.));
        assert_eq!(deck["bottom-8"].position, Some(1.));
        // Transport on the deck page: play on the bottom row of each half.
        assert_eq!(deck["pad-8-1"].action.kind, "toggle");
        assert_eq!(deck["pad-8-1"].action.slot, 0);
        assert_eq!(deck["pad-8-5"].action.slot, 1);

        let pads = layer_map(&lp, Some(lp.visible_pages(&mixer)[0]), &mixer);
        // The mixer has the crossfader and transport: the grid has effects and tone instead.
        assert_eq!(pads["bottom-1"].action.kind, "beatFxOn");
        assert_ne!(pads["pad-8-1"].action.kind, "toggle");
        assert!(pads.values().all(|m| m.action.kind != "crossfader"));
    }

    #[test]
    fn decks_mirror_each_other_and_cues_save_with_shift_and_go_with_delete() {
        let lp = launchpad();
        let alone = provided(&[]);
        for page in 0..lp.pages.len() {
            // Deck pages mirror whole; on the others only the deck rows do, checked below.
            if !["deck", "pads"].contains(&lp.pages[page].id.as_str()) {
                continue;
            }
            let layer = layer_map(&lp, Some(page), &alone);
            for row in 1..=8 {
                for col in 1..=4 {
                    let (a, b) = (format!("pad-{row}-{col}"), format!("pad-{row}-{}", col + 4));
                    let (Some(a), Some(b)) = (
                        layer.get(a.as_str()),
                        lp.pages[page].mappings.iter().find(|m| m.control == b),
                    ) else {
                        continue;
                    };
                    assert_eq!((a.action.slot, b.action.slot), (0, 1), "{row}-{col}");
                    assert_eq!(a.action.kind, b.action.kind, "{row}-{col}");
                    assert_eq!(a.color, b.color, "{row}-{col}");
                }
            }
        }
        let deck = layer_map(&lp, Some(0), &alone);
        let cue = deck["pad-2-4"];
        assert_eq!((cue.action.kind.as_str(), cue.action.value), ("cue", 7.));
        // Shift saves the playing loop as this cue; Click plays a sample (row 2); Delete clears,
        // over any other modifier.
        assert_eq!(cue.pressed(Mods::SHIFT).kind, "setLoopCue");
        assert_eq!(cue.pressed(Mods::CLICK).kind, "trigger");
        assert_eq!(cue.pressed(Mods::DELETE).kind, "clearCue");
        let all = Mods {
            shift: true,
            delete: true,
            click: true,
        };
        assert_eq!(cue.pressed(all).kind, "clearCue");
        assert_eq!(deck["pad-1-1"].pressed(Mods::CLICK).kind, "fxTouch");
        // The touch lasts while Click and the pad are both held; a loop cue does not wait on Shift.
        assert_eq!(deck["pad-1-1"].held_with(Mods::CLICK), Some(Mods::CLICK));
        assert_eq!(deck["pad-1-1"].held_with(Mods::SHIFT), None);
        assert_eq!(lp.click.as_deref(), Some("left-2"));
        assert_eq!(cue.color, Color::Pink);
    }

    #[test]
    fn mixing_pages_are_columns_of_pads_from_the_bottom_up() {
        let lp = launchpad();
        let alone = provided(&[]);
        let page = |id: &str| lp.pages.iter().position(|p| p.id == id);
        let mix = layer_map(&lp, page("mix"), &alone);
        // Volume A is the first column, B the fifth: top full, bottom closed.
        for (col, slot) in [(1, 0), (5, 1)] {
            let top = mix[format!("pad-1-{col}").as_str()];
            let bottom = mix[format!("pad-8-{col}").as_str()];
            assert_eq!((top.action.kind.as_str(), top.action.slot), ("gain", slot));
            assert_eq!((top.position, bottom.position), (Some(1.), Some(0.)));
            assert_eq!(top.show, Show::Bar);
        }
        let eq = layer_map(&lp, page("eq"), &alone);
        // Bands run low to high, left to right, on each half.
        for (col, kind) in [(1, "low"), (2, "mid"), (3, "high"), (5, "low"), (7, "high")] {
            assert_eq!(
                eq[format!("pad-4-{col}").as_str()].action.kind,
                kind,
                "{col}"
            );
        }
        let deck = layer_map(&lp, page("deck"), &alone);
        assert_eq!(deck["pad-5-1"].action.kind, "low");
        assert_eq!(deck["pad-5-3"].action.kind, "high");
        // Kills are single pads at the bottom of their band.
        assert_eq!(eq["pad-1-4"].action.kind, "high");
        assert_eq!(
            (eq["pad-1-4"].position, eq["pad-1-4"].show),
            (Some(0.), Show::Point)
        );
        assert_eq!(eq["pad-5-4"].action.kind, "master");
        assert_eq!(eq["pad-5-8"].action.kind, "cueLevel");
        // Beat FX: the deck's own unit, the master unit with Shift.
        let fx = layer_map(&lp, page("fx"), &alone);
        assert_eq!(fx["pad-3-5"].action.slot, 1);
        assert_eq!(fx["pad-3-5"].pressed(Mods::SHIFT).slot, 2);
        // The four top-right buttons: player, mix, previous and next page.
        let edges: Vec<&str> = ["top-5", "top-6", "top-7", "top-8"]
            .iter()
            .map(|c| mix[c].action.kind.as_str())
            .collect();
        assert_eq!(edges, [MODE, MODE, PAGE_PREVIOUS, PAGE_NEXT]);
        assert_eq!(
            (mix["top-5"].action.value, mix["top-6"].action.value),
            (0., 1.)
        );
    }

    #[test]
    fn the_library_page_picks_playlists_and_tracks_and_shift_up_down_changes_playlist() {
        let lp = launchpad();
        let alone = provided(&[]);
        let page = lp.pages.iter().position(|p| p.id == "library");
        let library = layer_map(&lp, page, &alone);
        let first = library["pad-1-1"];
        assert_eq!(
            (first.action.kind.as_str(), first.action.value),
            ("playlistPick", 0.)
        );
        assert_eq!(library["pad-2-8"].action.value, 15.);
        assert_eq!(library["pad-2-8"].pressed(Mods::SHIFT).value, 31.);
        assert_eq!(library["pad-3-1"].action.kind, "listPick");
        assert_eq!(library["pad-6-8"].action.value, 31.);
        assert_eq!(library["pad-8-1"].action.kind, "listLoad");
        assert_eq!(library["pad-8-8"].action.slot, 1);
        assert_eq!(library["pad-8-2"].action.kind, "listLoadSync");
        // On every page, Shift on Up and Down changes playlist and Click moves ten tracks.
        let deck = layer_map(&lp, Some(0), &alone);
        let up = deck["top-1"];
        assert_eq!(
            (
                up.pressed(Mods::SHIFT).kind.as_str(),
                up.pressed(Mods::SHIFT).value
            ),
            ("playlistMove", -1.)
        );
        assert_eq!(up.pressed(Mods::CLICK).value, -10.);
    }

    #[test]
    fn the_page_shown_becomes_a_plain_map_the_agent_reads() {
        let lp = launchpad();
        let alone = provided(&[]);
        let mixer = provided(&["mixer"]);
        let page = |p: &BTreeSet<String>, id: &str| {
            lp.visible_pages(p)
                .into_iter()
                .find(|&i| lp.pages[i].id == id)
        };
        let deck = lp.routed(page(&alone, "deck"), &alone);
        let at = |r: &[Routed], c: &str| r.iter().find(|x| x.control == c).cloned().unwrap();
        // A pad keeps the file's own action and argument; a pad with a position carries it.
        let cue = at(&deck, "pad-1-1");
        assert_eq!(cue.action, "deck.hot_cue");
        assert_eq!(
            Value::Object(cue.argument.clone().unwrap()),
            json!({"deck": "a", "value": 0})
        );
        assert_eq!(
            Value::Object(at(&deck, "pad-5-1").argument.unwrap()),
            json!({"deck": "a", "position": 0.0})
        );
        // Modifiers and page buttons are actions too, one per page shown.
        assert_eq!(at(&deck, "left-1").action, SHIFT_ACTION);
        assert_eq!(at(&deck, "left-2").action, CLICK_ACTION);
        assert_eq!(at(&deck, "left-4").action, DELETE_ACTION);
        assert_eq!(at(&deck, "right-1").action, "surface.page.deck");
        assert_eq!(at(&deck, "right-5").action, "surface.page.sampler");
        assert_eq!(at(&deck, "right-6").action, "surface.page.library");
        assert!(deck.iter().all(|r| r.control != "right-7"));
        // Hot cue 1 of A is a pink pad and the white CUE pad: only those two carry a color.
        assert_eq!(cue.color, Some(Color::Pink));
        assert_eq!(at(&deck, "pad-8-2").color, Some(Color::White));
        assert_eq!(at(&deck, "pad-2-4").color, None);
        // A column of pads is one state per pad.
        let mix = lp.routed(page(&alone, "mix"), &alone);
        let column: BTreeSet<String> = (1..=8)
            .map(|row| {
                Value::Object(at(&mix, &format!("pad-{row}-1")).argument.unwrap()).to_string()
            })
            .collect();
        assert_eq!(column.len(), 8);
        // With a mixer the right column names the pages shown then.
        let pads = lp.routed(page(&mixer, "pads"), &mixer);
        assert_eq!(at(&pads, "right-1").action, "surface.page.pads");
        assert_eq!(at(&pads, "bottom-1").action, "fx.beat_on");
        // The file reads back as a map of nu9ve-controller-map-v1 §3.
        let file = lp.map_file(page(&alone, "deck"), &alone, &[]);
        let read = MapFile::from_json(&file.to_string()).unwrap();
        let device = read.device("Launchpad Pro Standalone Port").unwrap();
        assert_eq!(device.profile.as_deref(), Some("novation-launchpad-pro"));
        let none = |m: &&Mapping| m.action == nu9ve_midi::NONE;
        assert_eq!(
            device.mappings.iter().filter(|m| !none(m)).count(),
            deck.len()
        );
        // With the class entries, the agent routes the page and nothing else on the grid.
        assert!(!read.classes.is_empty());
        let port = "Launchpad Pro Standalone Port";
        let r = nu9ve_midi::resolve(
            &read,
            port,
            &nu9ve_midi::bundled_profiles(),
            None,
            &crate::class::bundled().catalog,
        )
        .unwrap();
        let mut plain = r.device_map(port);
        let mut page_only = device.clone();
        page_only.mappings.retain(|m| !none(&m));
        plain.mappings.sort_by(|a, b| a.control.cmp(&b.control));
        page_only.mappings.sort_by(|a, b| a.control.cmp(&b.control));
        assert_eq!(plain, page_only);
    }

    #[test]
    fn the_catalog_has_every_page_and_the_person_s_copy_reads_like_the_bundled_one() {
        let lp = launchpad();
        let catalog = lp.catalog();
        for id in [
            "deck.hot_cue",
            "mixer.crossfader",
            "fx.beat_on",
            SHIFT_ACTION,
            CLICK_ACTION,
            "surface.page.mix",
            "surface.page.pads",
        ] {
            assert!(catalog.iter().any(|c| c == id), "{id}");
        }
        // Layers are curado's: the agent never sends them.
        assert!(!catalog.iter().any(|c| c == "deck.save_loop_cue"));
        let text = lp.bundled_text().unwrap();
        let copy = GridPreset::read(text).unwrap();
        assert_eq!(copy.pages.len(), lp.pages.len());
        assert!(
            GridPreset::read(&text.replacen("novation-launchpad-pro", "akai-apc40", 1)).is_err()
        );
    }

    #[test]
    fn a_grid_that_does_not_hold_together_is_refused() {
        let base = |pages: &str, mappings: &str| {
            format!(
                r#"{{"profile":"novation-launchpad-pro","modifiers":{{"shift":"left-1","delete":"left-4"}},
                "pageControls":["right-1","right-2"],"pages":{pages},"mappings":{mappings}}}"#
            )
        };
        let page = |id: &str, extra: &str, mappings: &str| {
            format!(r#"{{"id":"{id}","title":"{id}","color":"pink"{extra},"mappings":{mappings}}}"#)
        };
        let ok = base(&format!("[{}]", page("a", "", "[]")), "[]");
        assert!(GridPreset::from_json(NOVATION_LAUNCHPAD_PRO_V2, &ok).is_ok());
        let pad = |extra: &str| {
            format!(
                r#"{{"control":"pad-1-1","action":"deck.play_pause","argument":{{"deck":"a"}},"color":"green"{extra}}}"#
            )
        };
        for bad in [
            // No page at all with a mixer.
            base(
                &format!("[{}]", page("a", r#","unless":"mixer""#, "[]")),
                "[]",
            ),
            // A pad twice on one page.
            base(
                &format!("[{}]", page("a", "", &format!("[{}]", pad("")))),
                &format!("[{}]", pad("")),
            ),
            // An unknown capability, color or control.
            base(
                &format!("[{}]", page("a", r#","when":"lights""#, "[]")),
                "[]",
            ),
            base(
                &format!("[{}]", page("a", "", "[]")),
                &format!("[{}]", pad("").replace("green", "teal")),
            ),
            base(
                &format!("[{}]", page("a", "", "[]")),
                &format!("[{}]", pad("").replace("pad-1-1", "pad-9-9")),
            ),
            // A position on a button, or a button on a page control.
            base(
                &format!("[{}]", page("a", "", "[]")),
                &format!("[{}]", pad(r#","position":0.5"#)),
            ),
            base(
                &format!("[{}]", page("a", "", "[]")),
                &format!("[{}]", pad("").replace("pad-1-1", "right-1")),
            ),
        ] {
            assert!(
                GridPreset::from_json(NOVATION_LAUNCHPAD_PRO_V2, &bad).is_err(),
                "{bad}"
            );
        }
    }
}
