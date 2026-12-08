//! Pages for a grid controller (the Launchpad Pro), which change with what else is connected.
//! See docs/MIDI.md#grid-controllers.
//!
//! A grid preset names curado's commands like a [`crate::preset`] mapping does, and adds what a
//! grid needs: a color per pad, pages chosen with a column of buttons, a Shift and a Delete
//! layer, pads that set a fader's position, and conditions on what the rest of the set-up
//! provides. With a mixer connected (the DDJ-SB says `"provides": ["mixer"]`), the pages and
//! pads that duplicate it go away and others take their place.

use crate::preset::{commands, resolve, Argument, PresetAction};
use nu9ve_midi::profile::{Profile, NOVATION_LAUNCHPAD_PRO_V2};
use nu9ve_midi::Color;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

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
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    control: String,
    action: String,
    #[serde(default)]
    argument: Argument,
    color: String,
    /// For a continuous command: the position, 0–1 of its travel, a press sets.
    #[serde(default)]
    position: Option<f64>,
    #[serde(default)]
    shift: Option<Alternative>,
    #[serde(default)]
    delete: Option<Alternative>,
    #[serde(flatten)]
    condition: Condition,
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
}

/// One pad or button and what it does.
#[derive(Clone, Debug, PartialEq)]
pub struct GridMapping {
    pub control: String,
    pub action: PresetAction,
    pub color: Color,
    /// Set for a pad that puts a continuous command at this part of its travel.
    pub position: Option<f64>,
    /// With Shift held.
    pub shift: Option<PresetAction>,
    /// With Delete held.
    pub delete: Option<PresetAction>,
    pub condition: Condition,
}

impl GridMapping {
    /// What a press does with these modifiers held: Delete first, then Shift.
    pub fn pressed(&self, shift: bool, delete: bool) -> &PresetAction {
        if delete {
            if let Some(action) = &self.delete {
                return action;
            }
        }
        if shift {
            if let Some(action) = &self.shift {
                return action;
            }
        }
        &self.action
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
    pub page_controls: Vec<String>,
    pub pages: Vec<Page>,
    pub mappings: Vec<GridMapping>,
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
        let mapping = |entry: Entry| -> Result<GridMapping, String> {
            known(&entry.control)?;
            entry.condition.validate()?;
            let continuous = commands.get(&entry.action).is_some_and(|c| c.continuous);
            let mut action = resolve(&commands, &entry.action, &entry.argument)?;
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
            let alternative = |a: Option<Alternative>| {
                a.map(|a| resolve(&commands, &a.action, &a.argument))
                    .transpose()
            };
            Ok(GridMapping {
                control: entry.control,
                action,
                color: color(&entry.color)?,
                position: entry.position,
                shift: alternative(entry.shift)?,
                delete: alternative(entry.delete)?,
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
            .chain(&file.page_controls)
        {
            known(id)?;
        }
        let preset = Self {
            notes: profile.notes.iter().cloned().chain(file.notes).collect(),
            profile,
            shift: file.modifiers.shift,
            delete: file.modifiers.delete,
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
            .chain(self.page_controls.iter().map(String::as_str))
            .collect();
        if reserved.len() != self.page_controls.len() + 2 {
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
        assert_eq!(shown(&alone), ["deck"]);
        assert_eq!(shown(&mixer), ["pads"]);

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
        assert_eq!(cue.pressed(true, false).kind, "setCue");
        assert_eq!(cue.pressed(false, true).kind, "clearCue");
        assert_eq!(cue.pressed(true, true).kind, "clearCue");
        assert_eq!(cue.color, Color::Pink);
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
