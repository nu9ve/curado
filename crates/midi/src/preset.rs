//! curado's action mappings for shared hardware profiles. See docs/MIDI.md.
//!
//! A preset names its actions by command id with an argument, as `nu9ve-controller-map-v1` §3
//! asks (ADR-046), and reads them into the engine's `{slot, kind, value}` with the table that
//! the catalog in `src/lib/commands.ts` is built from.

use nu9ve_midi::profile::{Control, Profile, PIONEER_DDJ_SB_V1};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// An action as the engine and the bindings take it.
#[derive(Clone, Debug, PartialEq)]
pub struct PresetAction {
    pub slot: usize,
    pub kind: String,
    pub value: f64,
}

#[derive(Clone, Debug)]
pub struct Mapping {
    control: String,
    pub action: PresetAction,
    pub invert: bool,
    /// Seconds per jog step, rows per browse step, or normalized travel per step.
    pub scale: Option<f64>,
    /// Override the hardware profile's normalized deadband.
    pub deadband: Option<f64>,
    /// Tempo: ± around 1, from the file's `[min, max]`.
    pub range: Option<f64>,
}

/// A command and its argument, as a preset's `init` and a stored binding write them.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Named {
    pub action: String,
    #[serde(default)]
    pub argument: Argument,
}

/// A command's input as the catalog's `input_schema` describes it (ADR-046).
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Argument {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deck: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sample: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
}

/// Why a stored binding cannot act (ADR-055). It is kept with what it was, never dropped.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Unavailable {
    /// The old action's kind is in no row of `commands.json`.
    UnknownKind,
    /// The old action's slot is no deck, unit or sample its command takes.
    NoSuchTarget,
    /// The old action carries a value its command does not take, so dropping it could change
    /// what the control does.
    ValueNotTaken,
    /// The old action's value is not a finite number.
    ValueNotFinite,
    /// No command has this id.
    UnknownCommand,
    /// The argument does not fit the command.
    ArgumentDoesNotFit,
    /// The stored mapping has no action curado can read.
    Unreadable,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MappingEntry {
    control: String,
    action: String,
    #[serde(default)]
    argument: Argument,
    #[serde(default)]
    invert: bool,
    scale: Option<f64>,
    deadband: Option<f64>,
    range: Option<[f64; 2]>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MappingFile {
    profile: String,
    #[serde(default)]
    notes: Vec<String>,
    /// What this controller brings to a set-up, so a grid controller can leave it alone:
    /// `mixer` for faders, EQ and a crossfader.
    #[serde(default)]
    provides: Vec<String>,
    #[serde(default)]
    init: Vec<Named>,
    mappings: Vec<MappingEntry>,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Target {
    Deck,
    Unit,
    Sample,
    None,
}

#[derive(Deserialize)]
pub(crate) struct Command {
    kind: String,
    id: String,
    target: Target,
    #[serde(default)]
    value: bool,
    #[serde(default)]
    pub(crate) continuous: bool,
}

impl Command {
    /// `deck`, `unit`, `sample` or `none`: what its argument names.
    pub(crate) fn target_name(&self) -> &'static str {
        match self.target {
            Target::Deck => "deck",
            Target::Unit => "unit",
            Target::Sample => "sample",
            Target::None => "none",
        }
    }
}

#[derive(Deserialize)]
struct CommandTable {
    commands: Vec<Command>,
}

const COMMANDS: &str = include_str!("../commands.json");
const SAMPLES: usize = 8;

/// Every command id with its kind, target and whether its value matters.
pub(crate) fn commands() -> Result<BTreeMap<String, Command>, String> {
    let table: CommandTable = serde_json::from_str(COMMANDS).map_err(|e| e.to_string())?;
    let mut by_id = BTreeMap::new();
    let mut kinds = BTreeSet::new();
    for command in table.commands {
        if !kinds.insert(command.kind.clone()) {
            return Err(format!("kind {} twice", command.kind));
        }
        if let Some(twice) = by_id.insert(command.id.clone(), command) {
            return Err(format!("command {} twice", twice.id));
        }
    }
    Ok(by_id)
}

/// The engine action a command and its argument are, as `toAction` in `commands.ts` reads them.
/// A continuous command takes its value from the control, so the file leaves it out.
pub(crate) fn resolve(
    commands: &BTreeMap<String, Command>,
    action: &str,
    argument: &Argument,
) -> Result<PresetAction, String> {
    resolve_as(commands, action, argument, false)
}

/// As [`resolve`]; a stored binding (`stored`) may also give a continuous command its value,
/// which a button learned on that command sends as it is (ADR-055).
fn resolve_as(
    commands: &BTreeMap<String, Command>,
    action: &str,
    argument: &Argument,
    stored: bool,
) -> Result<PresetAction, String> {
    let command = commands
        .get(action)
        .ok_or_else(|| format!("unknown command {action}"))?;
    let wrong = || format!("{action}: the argument does not fit");
    let index = |name: &Option<String>, names: &[&str]| {
        name.as_deref()
            .and_then(|n| names.iter().position(|x| *x == n))
            .ok_or_else(wrong)
    };
    let slot = match command.target {
        Target::Deck => index(&argument.deck, &["a", "b"])?,
        Target::Unit => index(&argument.unit, &["a", "b", "master"])?,
        Target::Sample => match argument.sample {
            Some(n @ 1..=SAMPLES) => n + 1,
            _ => return Err(wrong()),
        },
        Target::None => 0,
    };
    let extra = |given: bool, wanted: bool| given && !wanted;
    if extra(argument.deck.is_some(), command.target == Target::Deck)
        || extra(argument.unit.is_some(), command.target == Target::Unit)
        || extra(argument.sample.is_some(), command.target == Target::Sample)
    {
        return Err(wrong());
    }
    let value = match (argument.value, command.continuous, command.value) {
        (None, true, _) | (None, false, false) => 0.,
        (Some(v), false, true) if v.is_finite() => v,
        (Some(v), true, _) if stored && v.is_finite() => v,
        _ => return Err(wrong()),
    };
    Ok(PresetAction {
        slot,
        kind: command.kind.clone(),
        value,
    })
}

/// The command a stored `{slot, kind, value}` binding is, or why none is (ADR-055).
///
/// The conversion is exact: [`binding_action`] gives back the same action, except that an
/// action without a target goes on slot 0, whose slot the engine ignores (ADR-045). A value
/// that a command without one would drop makes the binding unavailable rather than changed.
/// A continuous command keeps its value: a button learned on it sends that value.
pub fn binding_command(action: &PresetAction) -> Result<Named, Unavailable> {
    let commands = commands().map_err(|_| Unavailable::UnknownKind)?;
    let command = commands
        .values()
        .find(|c| c.kind == action.kind)
        .ok_or(Unavailable::UnknownKind)?;
    if !action.value.is_finite() {
        return Err(Unavailable::ValueNotFinite);
    }
    let name = |names: &[&str]| {
        names
            .get(action.slot)
            .map(|n| n.to_string())
            .ok_or(Unavailable::NoSuchTarget)
    };
    let mut argument = Argument::default();
    match command.target {
        Target::Deck => argument.deck = Some(name(&["a", "b"])?),
        Target::Unit => argument.unit = Some(name(&["a", "b", "master"])?),
        Target::Sample => match action.slot {
            n if (2..=SAMPLES + 1).contains(&n) => argument.sample = Some(n - 1),
            _ => return Err(Unavailable::NoSuchTarget),
        },
        Target::None => {}
    }
    if command.value || command.continuous {
        argument.value = Some(action.value);
    } else if action.value != 0. {
        return Err(Unavailable::ValueNotTaken);
    }
    Ok(Named {
        action: command.id.clone(),
        argument,
    })
}

/// The engine action a stored binding's command and argument send.
pub fn binding_action(named: &Named) -> Result<PresetAction, Unavailable> {
    let commands = commands().map_err(|_| Unavailable::UnknownCommand)?;
    if !commands.contains_key(&named.action) {
        return Err(Unavailable::UnknownCommand);
    }
    resolve_as(&commands, &named.action, &named.argument, true)
        .map_err(|_| Unavailable::ArgumentDoesNotFit)
}

#[derive(Clone, Debug)]
pub struct Preset {
    pub profile: Profile,
    pub notes: Vec<String>,
    /// What the controller brings to a set-up (`mixer`); see [`crate::grid`].
    pub provides: Vec<String>,
    /// Applied when the audio output and session mode allow each action.
    pub init: Vec<PresetAction>,
    mappings: Vec<Mapping>,
}

impl Preset {
    fn from_json(profile: &str, mappings: &str) -> Result<Self, String> {
        let profile = Profile::from_json(profile)?;
        let file: MappingFile = serde_json::from_str(mappings).map_err(|e| e.to_string())?;
        let commands = commands()?;
        if file.profile != profile.id {
            return Err(format!("{} mappings refer to {}", profile.id, file.profile));
        }
        let mut ids = BTreeSet::new();
        for mapping in &file.mappings {
            if !ids.insert(&mapping.control) || profile.control(&mapping.control).is_none() {
                return Err(format!(
                    "{}: unknown or duplicate control {}",
                    profile.id, mapping.control
                ));
            }
        }
        let init = file
            .init
            .iter()
            .map(|n| resolve(&commands, &n.action, &n.argument))
            .collect::<Result<_, _>>()?;
        let mappings = file
            .mappings
            .into_iter()
            .map(|entry| {
                let action = resolve(&commands, &entry.action, &entry.argument)?;
                let range = match entry.range {
                    None => None,
                    // Only the tempo takes a range, and the engine's is symmetric around 1.
                    Some([min, max]) if action.kind == "rate" && min < 1. && max > 1. => {
                        // Rounded: 1.1 − 0.9 is not quite 0.2 in binary.
                        let half = ((max - min) / 2. * 1e6).round() / 1e6;
                        if ((min + max) / 2. - 1.).abs() > 1e-9 {
                            return Err(format!(
                                "{}: a tempo range is centred on 1",
                                entry.control
                            ));
                        }
                        Some(half)
                    }
                    Some(_) => return Err(format!("{}: range only fits the tempo", entry.control)),
                };
                Ok(Mapping {
                    control: entry.control,
                    action,
                    invert: entry.invert,
                    scale: entry.scale,
                    deadband: entry.deadband,
                    range,
                })
            })
            .collect::<Result<_, String>>()?;
        let mut notes = profile.notes.clone();
        notes.extend(file.notes);
        for capability in &file.provides {
            if !crate::grid::CAPABILITIES.contains(&capability.as_str()) {
                return Err(format!("{}: unknown capability {capability}", profile.id));
            }
        }
        Ok(Self {
            profile,
            notes,
            provides: file.provides,
            init,
            mappings,
        })
    }

    /// The physical controls curado acts on, in mapping order.
    pub fn mapped(&self) -> impl Iterator<Item = (&Control, &Mapping)> {
        self.mappings.iter().map(|mapping| {
            let control = self
                .profile
                .control(&mapping.control)
                .expect("validated mapping");
            (control, mapping)
        })
    }
}

const BUNDLED: &[(&str, &str)] = &[(
    PIONEER_DDJ_SB_V1,
    include_str!("../presets/pioneer-ddj-sb.json"),
)];

/// Every preset shipped with curado. A file that does not read is a bug the tests catch.
pub fn bundled() -> Vec<Preset> {
    BUNDLED
        .iter()
        .filter_map(|(profile, mappings)| Preset::from_json(profile, mappings).ok())
        .collect()
}

pub fn for_port(port: &str) -> Option<Preset> {
    bundled().into_iter().find(|p| p.profile.matches(port))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Mode;

    #[test]
    fn every_bundled_preset_reads_and_holds_together() {
        assert_eq!(bundled().len(), BUNDLED.len());
        for preset in bundled() {
            for (control, mapping) in preset.mapped() {
                if let Mode::Relative { .. } = control.mode {
                    assert!(mapping.scale.is_some(), "{}", control.label);
                }
            }
        }
    }

    #[test]
    fn the_ddj_sb_is_found_by_its_port() {
        let preset = for_port("DDJ-SB MIDI").unwrap();
        assert_eq!(preset.profile.id, "pioneer-ddj-sb");
        assert_eq!(preset.profile.controls.len(), 125);
        assert_eq!(preset.mapped().count(), 95);
        assert_eq!(preset.provides, ["mixer"]);
        assert!(for_port("Some Keyboard").is_none());
    }

    fn read(action: &str, argument: &str) -> Result<PresetAction, String> {
        let argument: Argument = serde_json::from_str(argument).map_err(|e| e.to_string())?;
        resolve(&commands()?, action, &argument)
    }

    fn action(slot: usize, kind: &str, value: f64) -> PresetAction {
        PresetAction {
            slot,
            kind: kind.into(),
            value,
        }
    }

    #[test]
    fn a_command_and_its_argument_are_the_engine_action() {
        assert_eq!(
            read("deck.play_pause", r#"{"deck":"b"}"#),
            Ok(action(1, "toggle", 0.))
        );
        assert_eq!(
            read("deck.hot_cue", r#"{"deck":"a","value":3}"#),
            Ok(action(0, "cue", 3.))
        );
        assert_eq!(
            read("sampler.trigger", r#"{"sample":1}"#),
            Ok(action(2, "trigger", 0.))
        );
        assert_eq!(
            read("fx.beat_on", r#"{"unit":"master","value":1}"#),
            Ok(action(2, "beatFxOn", 1.))
        );
        assert_eq!(
            read("mixer.crossfader", "{}"),
            Ok(action(0, "crossfader", 0.))
        );
        // A continuous command takes its value from the control.
        assert_eq!(
            read("deck.speed", r#"{"deck":"a"}"#),
            Ok(action(0, "rate", 0.))
        );
    }

    #[test]
    fn an_argument_that_does_not_fit_is_refused() {
        for (action, argument) in [
            ("deck.nope", r#"{"deck":"a"}"#),
            ("deck.play_pause", "{}"),
            ("deck.play_pause", r#"{"deck":"c"}"#),
            ("deck.play_pause", r#"{"deck":"a","value":1}"#),
            ("deck.play_pause", r#"{"deck":"a","sample":1}"#),
            ("deck.hot_cue", r#"{"deck":"a"}"#),
            ("deck.speed", r#"{"deck":"a","value":1}"#),
            ("sampler.trigger", r#"{"sample":9}"#),
            ("sampler.trigger", r#"{"sample":0}"#),
            ("mixer.crossfader", r#"{"deck":"a"}"#),
        ] {
            assert!(read(action, argument).is_err(), "{action} {argument}");
        }
        assert!(read("deck.play_pause", r#"{"deck":"a","slot":0}"#).is_err());
    }

    #[test]
    fn the_tempo_range_is_read_from_min_and_max() {
        let profile = PIONEER_DDJ_SB_V1;
        let file = |range: &str| {
            format!(
                r#"{{"profile":"pioneer-ddj-sb","mappings":[{{"control":"deck-1-tempo","action":"deck.speed","argument":{{"deck":"a"}},"range":{range}}}]}}"#
            )
        };
        let tempo = Preset::from_json(profile, &file("[0.92, 1.08]")).unwrap();
        let (_, mapping) = tempo.mapped().next().unwrap();
        assert_eq!(mapping.range, Some(0.08));
        assert!(Preset::from_json(profile, &file("[0.9, 1.2]")).is_err());
        assert!(Preset::from_json(profile, &file("[1.1, 0.9]")).is_err());
    }

    #[test]
    fn a_stored_action_becomes_its_command_and_back_unchanged() {
        let table = commands().unwrap();
        let mut checked = 0;
        for command in table.values() {
            for slot in 0..12 {
                for value in [0., 1., -2.5, 0.75] {
                    let before = action(slot, &command.kind, value);
                    let Ok(named) = binding_command(&before) else {
                        continue;
                    };
                    let after = binding_action(&named).unwrap();
                    let slot = if command.target == Target::None {
                        0
                    } else {
                        slot
                    };
                    assert_eq!(after, action(slot, &command.kind, value), "{named:?}");
                    checked += 1;
                }
            }
        }
        assert!(checked > 300, "{checked}");
    }

    #[test]
    fn what_no_command_fits_says_why() {
        let unavailable = |slot, kind: &str, value| binding_command(&action(slot, kind, value));
        assert_eq!(unavailable(0, "warp", 0.), Err(Unavailable::UnknownKind));
        assert_eq!(unavailable(2, "toggle", 0.), Err(Unavailable::NoSuchTarget));
        assert_eq!(
            unavailable(3, "beatFxOn", 1.),
            Err(Unavailable::NoSuchTarget)
        );
        assert_eq!(
            unavailable(1, "trigger", 0.),
            Err(Unavailable::NoSuchTarget)
        );
        assert_eq!(
            unavailable(10, "trigger", 0.),
            Err(Unavailable::NoSuchTarget)
        );
        assert_eq!(
            unavailable(0, "toggle", 1.),
            Err(Unavailable::ValueNotTaken)
        );
        assert_eq!(
            unavailable(0, "cue", f64::NAN),
            Err(Unavailable::ValueNotFinite)
        );
        let named = |action: &str, argument: &str| Named {
            action: action.into(),
            argument: serde_json::from_str(argument).unwrap(),
        };
        assert_eq!(
            binding_action(&named("deck.nope", "{}")),
            Err(Unavailable::UnknownCommand)
        );
        assert_eq!(
            binding_action(&named("deck.play_pause", r#"{"deck":"c"}"#)),
            Err(Unavailable::ArgumentDoesNotFit)
        );
        // A stored continuous command keeps its value, or takes 0 as a preset's does.
        assert_eq!(
            binding_action(&named("deck.speed", r#"{"deck":"b","value":1}"#)),
            Ok(action(1, "rate", 1.))
        );
        assert_eq!(
            binding_action(&named("deck.speed", r#"{"deck":"b"}"#)),
            Ok(action(1, "rate", 0.))
        );
    }
}
