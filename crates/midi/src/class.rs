//! curado's map by class of device (nu9ve-controller-map-v1 §7, ADR-054): any controller without a
//! preset still drives curado. `classes.json` holds curado's entry for each class (by role) and the
//! catalog the default logic walks; `nu9ve_midi::resolve` does the layers. The agent reads the same
//! entries from curado's map file; without the agent, curado's own MIDI resolves the chosen port here.

use crate::preset::{self, Argument, PresetAction};
use nu9ve_midi::map::{Argument as MapArgument, DeviceMap, MapFile, Mapping};
use nu9ve_midi::{
    bundled_profiles, resolve, CatalogArgument, CatalogItem, ClassEntry, Control, DeviceClass,
    ItemKind, Key, Layer, Mode, Profile, Resolution, NONE,
};
use serde::Deserialize;
use std::collections::BTreeSet;
use std::sync::OnceLock;

const CLASSES: &str = include_str!("../classes.json");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Item {
    id: String,
    #[serde(default)]
    arguments: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ClassesFile {
    #[serde(default)]
    #[allow(dead_code)]
    notes: Vec<String>,
    catalog: Vec<Item>,
    classes: Vec<ClassEntry>,
}

/// curado's classes and default catalog, read and checked once.
pub struct Classes {
    /// Every action the class layers may send, in curado's order: the default catalog, then the
    /// other actions the class entries name.
    pub catalog: Vec<CatalogItem>,
    pub classes: Vec<ClassEntry>,
}

impl Classes {
    fn read(text: &str) -> Result<Self, String> {
        let file: ClassesFile = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let commands = preset::commands()?;
        let item = |id: &str, arguments: Vec<CatalogArgument>| -> Result<CatalogItem, String> {
            let command = commands
                .get(id)
                .ok_or_else(|| format!("unknown command {id}"))?;
            Ok(CatalogItem {
                id: id.to_owned(),
                kind: if command.continuous {
                    ItemKind::Continuous
                } else {
                    ItemKind::Trigger
                },
                arguments,
            })
        };
        let mut catalog = Vec::new();
        let mut seen = BTreeSet::new();
        for i in &file.catalog {
            if !seen.insert(i.id.clone()) {
                return Err(format!("{} twice in the catalog", i.id));
            }
            let arguments = i
                .arguments
                .iter()
                .map(|a| CatalogArgument {
                    value: a.clone(),
                    title: None,
                })
                .collect::<Vec<_>>();
            let it = item(&i.id, arguments)?;
            if it.kind == ItemKind::Continuous && !it.arguments.is_empty() {
                return Err(format!(
                    "{}: the default logic gives a continuous action no argument",
                    i.id
                ));
            }
            for a in &it.arguments {
                action(&it.id, Some(&MapArgument::Text(a.value.clone())))?;
            }
            if it.arguments.is_empty() && it.kind == ItemKind::Trigger {
                action(&it.id, None)?;
            }
            catalog.push(it);
        }
        let mut classes = BTreeSet::new();
        for entry in &file.classes {
            if !classes.insert(entry.class) {
                return Err(format!("class {} twice", entry.class.name()));
            }
            for m in &entry.mappings {
                if m.action == NONE {
                    continue;
                }
                action(&m.action, m.argument.as_ref())
                    .map_err(|e| format!("{} {}: {e}", entry.class.name(), m.role))?;
                if seen.insert(m.action.clone()) {
                    catalog.push(item(&m.action, Vec::new())?);
                }
            }
        }
        Ok(Self {
            catalog,
            classes: file.classes,
        })
    }

    pub fn is_continuous(&self, id: &str) -> bool {
        self.catalog
            .iter()
            .any(|i| i.id == id && i.kind == ItemKind::Continuous)
    }
}

/// The bundled classes. A file that does not read is a bug the tests catch.
pub fn bundled() -> &'static Classes {
    static CELL: OnceLock<Classes> = OnceLock::new();
    CELL.get_or_init(|| Classes::read(CLASSES).expect("classes.json reads"))
}

/// The profiles curado knows: the core's bundled ones, the DDJ-SB's and the Launchpad's included.
pub fn profiles() -> &'static [Profile] {
    static CELL: OnceLock<Vec<Profile>> = OnceLock::new();
    CELL.get_or_init(bundled_profiles)
}

/// The engine action a command and its map argument are. A text argument is curado's short form
/// (see `classes.json`); an object is a preset's argument.
pub fn action(id: &str, argument: Option<&MapArgument>) -> Result<PresetAction, String> {
    let commands = preset::commands()?;
    let command = commands
        .get(id)
        .ok_or_else(|| format!("unknown command {id}"))?;
    let argument = match argument {
        None => Argument::default(),
        Some(MapArgument::Object(o)) => {
            serde_json::from_value(serde_json::Value::Object(o.clone()))
                .map_err(|e| format!("{id}: {e}"))?
        }
        Some(MapArgument::Text(text)) => short(command.target_name(), text)
            .ok_or_else(|| format!("{id}: the argument {text} does not fit"))?,
    };
    preset::resolve(&commands, id, &argument)
}

/// `a`, `b/1`, `master/1`, `3` or `-1`, as the command's target reads it.
fn short(target: &str, text: &str) -> Option<Argument> {
    let (who, value) = match text.split_once('/') {
        Some((who, value)) => (who, Some(value.parse::<f64>().ok()?)),
        None => (text, None),
    };
    let mut argument = Argument::default();
    match target {
        "deck" => argument.deck = Some(who.to_owned()),
        "unit" => argument.unit = Some(who.to_owned()),
        "sample" if value.is_none() => argument.sample = Some(who.parse().ok()?),
        "none" if value.is_none() => argument.value = Some(who.parse::<f64>().ok()?),
        _ => return None,
    }
    if value.is_some() {
        argument.value = value;
    }
    Some(argument)
}

/// curado's map file for the agent with its class entries: `devices` (the grid's page, the port
/// curado's own MIDI has open) stay above them.
pub fn map_file(devices: Vec<DeviceMap>) -> MapFile {
    MapFile {
        schema_version: MapFile::VERSION,
        enabled: true,
        devices,
        classes: bundled().classes.clone(),
    }
}

/// An entry that keeps the agent off controls curado's own MIDI already reads on that port: each
/// is mapped to `surface.none` (§7.5), so the class layers below leave it alone. A port with a
/// curado preset is a DJ controller, which the `dj` entry already leaves alone.
pub fn claimed(port: &str, keys: &BTreeSet<Key>) -> Option<DeviceMap> {
    if keys.is_empty() {
        return None;
    }
    let profile = profiles().iter().find(|p| p.matches(port));
    let mappings = keys
        .iter()
        .map(|key| {
            let control = profile.and_then(|p| p.control_by_key(*key));
            Mapping {
                control: control.map(|c| c.id.clone()),
                key: control.is_none().then_some(nu9ve_midi::Address {
                    kind: key.kind,
                    channel: key.channel + 1,
                    number: key.number,
                }),
                action: NONE.to_owned(),
                argument: None,
                color: None,
            }
        })
        .collect();
    Some(DeviceMap {
        matches: port.to_owned(),
        profile: profile.map(|p| p.id.clone()),
        mappings,
        zones: Vec::new(),
        modes: None,
    })
}

/// One control the class layers drive on the port curado's own MIDI has open (direct mode).
#[derive(Clone, Debug, PartialEq)]
pub struct ClassBinding {
    pub key: Key,
    pub lsb: Option<u8>,
    pub mode: Mode,
    pub deadband: Option<f64>,
    pub action: PresetAction,
    pub label: String,
    pub layer: Layer,
}

/// What the class layers give the port curado's own MIDI has open, when the agent does not serve
/// curado: the same `resolve` the agent runs (§7.5, direct mode). `taken` are the controls the
/// person's own bindings already read; they stay theirs. `discovered` is what the port has sent,
/// for a port no profile names. `None` when the port has a curado preset (a DJ controller).
pub fn direct(
    port: &str,
    taken: &BTreeSet<Key>,
    discovered: Option<&Profile>,
) -> Option<(DeviceClass, Vec<ClassBinding>)> {
    if preset::for_port(port).is_some() {
        return None;
    }
    let classes = bundled();
    let file = map_file(claimed(port, taken).into_iter().collect());
    let known = profiles().iter().find(|p| p.matches(port));
    let profile = known.or(discovered)?;
    let resolution: Resolution = resolve(
        &file,
        port,
        profiles(),
        discovered.filter(|_| known.is_none()),
        &classes.catalog,
    )?;
    let bindings = resolution
        .mappings
        .iter()
        .filter(|m| m.layer != Layer::Device && m.action != NONE)
        .filter_map(|m| {
            let control: &Control = match (&m.control, &m.key) {
                (Some(id), _) => profile.control(id)?,
                (None, Some(key)) => profile.control_by_key(key.key())?,
                (None, None) => return None,
            };
            let action = action(&m.action, m.argument.as_ref()).ok()?;
            Some(ClassBinding {
                key: control.key(),
                lsb: control.lsb,
                mode: control.mode,
                deadband: control.deadband,
                action,
                label: control.label.clone(),
                layer: m.layer,
            })
        })
        .collect();
    Some((resolution.class, bindings))
}

#[cfg(test)]
mod tests {
    use super::*;
    use nu9ve_midi::{Discovery, Kind, Message};

    fn engine(slot: usize, kind: &str, value: f64) -> PresetAction {
        PresetAction {
            slot,
            kind: kind.into(),
            value,
        }
    }

    #[test]
    fn the_bundled_classes_read_and_every_action_is_curados() {
        let c = bundled();
        assert!(c.catalog.len() > 20);
        let classes: Vec<_> = c.classes.iter().map(|e| e.class).collect();
        for class in [
            DeviceClass::Dj,
            DeviceClass::Mixer,
            DeviceClass::Keys,
            DeviceClass::Grid,
            DeviceClass::Generic,
        ] {
            assert!(classes.contains(&class), "{}", class.name());
        }
        let dj = c
            .classes
            .iter()
            .find(|e| e.class == DeviceClass::Dj)
            .unwrap();
        assert!(
            !dj.auto && dj.mappings.is_empty(),
            "a DJ controller is never mapped by class"
        );
        // The agent routes only what the catalog declares: every class action is in it.
        for entry in &c.classes {
            for m in entry.mappings.iter().filter(|m| m.action != NONE) {
                assert!(c.catalog.iter().any(|i| i.id == m.action), "{}", m.action);
            }
        }
    }

    #[test]
    fn short_arguments_read_as_the_preset_ones() {
        let text = |id: &str, t: &str| action(id, Some(&MapArgument::Text(t.into()))).unwrap();
        assert_eq!(text("deck.play_pause", "b"), engine(1, "toggle", 0.));
        assert_eq!(text("deck.hot_cue", "a/3"), engine(0, "cue", 3.));
        assert_eq!(text("sampler.trigger", "8"), engine(9, "trigger", 0.));
        assert_eq!(text("library.move", "-1"), engine(0, "listMove", -1.));
        assert_eq!(text("fx.beat_on", "master/1"), engine(2, "beatFxOn", 1.));
        assert_eq!(
            action("mix.play_pause", None).unwrap(),
            engine(0, "toggleBoth", 0.)
        );
        assert!(action("deck.play_pause", Some(&MapArgument::Text("c".into()))).is_err());
        assert!(
            action("mixer.volume", None).is_err(),
            "a deck action needs its deck"
        );
        assert!(action("deck.hot_cue", Some(&MapArgument::Text("a/x".into()))).is_err());
    }

    fn by_role<'a>(
        profile: &'a Profile,
        bindings: &'a [ClassBinding],
        role: &str,
    ) -> &'a ClassBinding {
        let key = profile.control_by_role(role).unwrap().key();
        bindings.iter().find(|b| b.key == key).unwrap()
    }

    #[test]
    fn a_nanokontrol2_mixes_two_decks_by_its_roles() {
        let (class, bindings) = direct("nanoKONTROL2 SLIDER/KNOB", &BTreeSet::new(), None).unwrap();
        assert_eq!(class, DeviceClass::Mixer);
        let p = profiles()
            .iter()
            .find(|p| p.id == "korg-nanokontrol2")
            .unwrap();
        assert_eq!(
            by_role(p, &bindings, "fader-1").action,
            engine(0, "gain", 0.)
        );
        assert_eq!(
            by_role(p, &bindings, "fader-3").action,
            engine(0, "crossfader", 0.)
        );
        assert_eq!(
            by_role(p, &bindings, "knob-8").action,
            engine(1, "color", 0.)
        );
        assert_eq!(
            by_role(p, &bindings, "solo-2").action,
            engine(1, "channelCue", 1.)
        );
        assert_eq!(by_role(p, &bindings, "fader-1").layer, Layer::Class);
        // What the class leaves (strips 3–8) the default logic fills with curado's triggers.
        let auto = by_role(p, &bindings, "solo-3");
        assert_eq!(auto.layer, Layer::Auto);
        let p_record = p.control_by_role("record").unwrap().key();
        assert!(
            bindings.iter().all(|b| b.key != p_record),
            "record stays free"
        );
    }

    #[test]
    fn what_the_person_bound_stays_theirs() {
        let p = profiles()
            .iter()
            .find(|p| p.id == "korg-nanokontrol2")
            .unwrap();
        let fader = p.control_by_role("fader-1").unwrap().key();
        let (_, bindings) =
            direct("nanoKONTROL2 SLIDER/KNOB", &BTreeSet::from([fader]), None).unwrap();
        assert!(bindings.iter().all(|b| b.key != fader));
        // Its action is free again for the default logic, which never gives a deck action
        // without its deck: deck A's volume is simply left to the person.
        assert!(bindings
            .iter()
            .all(|b| !(b.action.kind == "gain" && b.action.slot == 0)));
    }

    #[test]
    fn an_apc_mini_and_an_mpk_mini_get_their_class() {
        let (class, apc) = direct("APC MINI", &BTreeSet::new(), None).unwrap();
        assert_eq!(class, DeviceClass::Grid);
        let p = profiles().iter().find(|p| p.id == "akai-apc-mini").unwrap();
        assert_eq!(
            by_role(p, &apc, "fader-9").action,
            engine(0, "crossfader", 0.)
        );
        // The pads first, in curado's order: deck A play, deck B play.
        assert_eq!(by_role(p, &apc, "pad-1-1").action, engine(0, "toggle", 0.));
        assert_eq!(by_role(p, &apc, "pad-1-2").action, engine(1, "toggle", 0.));
        let (class, mpk) = direct("MPK mini 3", &BTreeSet::new(), None).unwrap();
        assert_eq!(class, DeviceClass::Keys);
        let p = profiles()
            .iter()
            .find(|p| p.id == "akai-mpk-mini-mk3")
            .unwrap();
        assert_eq!(by_role(p, &mpk, "pad-1").action, engine(2, "trigger", 0.));
        let bend = p.control_by_role("pitch-bend").unwrap().key();
        assert!(
            mpk.iter().all(|b| b.key != bend),
            "a wheel that springs back drives nothing"
        );
    }

    #[test]
    fn a_dj_controller_and_the_grid_are_never_read_by_class() {
        assert!(direct("PIONEER DDJ-SB", &BTreeSet::new(), None).is_none());
        let file = map_file(Vec::new());
        let r = resolve(
            &file,
            "PIONEER DDJ-SB",
            profiles(),
            None,
            &bundled().catalog,
        )
        .unwrap();
        assert!(
            r.mappings.is_empty(),
            "the agent maps nothing on a DJ controller"
        );
    }

    #[test]
    fn an_unknown_device_is_mapped_as_it_is_touched() {
        let mut d = Discovery::new();
        for bytes in [
            [0xB0, 7, 0],
            [0xB0, 7, 30],
            [0xB0, 7, 90],
            [0x90, 36, 100],
            [0x80, 36, 0],
        ] {
            d.feed(Message::parse(&bytes).unwrap());
        }
        let found = d.profile();
        let (class, bindings) = direct("Some Box", &BTreeSet::new(), Some(&found)).unwrap();
        assert_eq!(class, DeviceClass::Generic);
        let at = |kind, number| {
            bindings
                .iter()
                .find(|b| {
                    b.key
                        == Key {
                            kind,
                            channel: 0,
                            number,
                        }
                })
                .unwrap()
                .action
                .clone()
        };
        assert_eq!(at(Kind::Cc, 7), engine(0, "crossfader", 0.));
        assert_eq!(at(Kind::Note, 36), engine(0, "toggle", 0.));
        assert!(direct("Some Box", &BTreeSet::new(), None).is_none());
    }

    #[test]
    fn claimed_controls_are_kept_from_the_class_layers() {
        let p = profiles()
            .iter()
            .find(|p| p.id == "korg-nanokontrol2")
            .unwrap();
        let fader = p.control_by_role("fader-1").unwrap().key();
        let raw = Key {
            kind: Kind::Cc,
            channel: 9,
            number: 99,
        };
        let entry = claimed("nanoKONTROL2 SLIDER/KNOB", &BTreeSet::from([fader, raw])).unwrap();
        assert_eq!(entry.profile.as_deref(), Some("korg-nanokontrol2"));
        assert!(entry.mappings.iter().all(|m| m.action == NONE));
        assert!(entry
            .mappings
            .iter()
            .any(|m| m.control.as_deref() == Some("fader-1")));
        assert!(entry
            .mappings
            .iter()
            .any(|m| m.key.is_some_and(|k| k.key() == raw)));
        assert!(claimed("x", &BTreeSet::new()).is_none());
    }
}
