//! The core's class vectors (vendor/nu9ve-core/data/midi/class-vectors-v1.json, controller-map §7) pass
//! through the pinned `nu9ve-midi` curado builds with, and curado's own classes hold up against the same
//! profiles: the layers curado's map file gives the agent are the ones its direct mode resolves.

use curado_midi::class;
use nu9ve_midi::{
    bundled_profiles, resolve, CatalogItem, DeviceClass, Discovery, Layer, MapFile, Message,
    Profile, NONE,
};
use serde_json::{json, Value};
use std::path::PathBuf;

fn core(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../vendor/nu9ve-core/data/midi")
        .join(path)
}

fn message(hex: &str) -> Message {
    let bytes: Vec<u8> = hex
        .split_whitespace()
        .map(|b| u8::from_str_radix(b, 16).unwrap())
        .collect();
    Message::parse(&bytes).unwrap()
}

fn discover(messages: &Value) -> Profile {
    let mut d = Discovery::new();
    for m in messages.as_array().unwrap() {
        d.feed(message(m.as_str().unwrap()));
    }
    d.profile()
}

#[test]
fn the_core_class_vectors_pass() {
    let v: Value =
        serde_json::from_str(&std::fs::read_to_string(core("class-vectors-v1.json")).unwrap())
            .unwrap();
    let profiles = bundled_profiles();
    let mut failures = Vec::new();
    let mut check = |name: String, expected: &Value, got: Value| {
        if *expected != got {
            failures.push(format!("{name}: expected {expected}\n got {got}"));
        }
    };
    for case in v["detect"].as_array().unwrap() {
        let text =
            std::fs::read_to_string(core(&format!("{}.json", case["profile"].as_str().unwrap())))
                .unwrap();
        let profile = Profile::from_json(&text).unwrap();
        let mut bare = profile.clone();
        bare.class = None;
        check(
            case["profile"].to_string(),
            &case["expected"],
            json!({"class": profile.device_class(), "detected": bare.device_class()}),
        );
    }
    for (i, case) in v["discovery"].as_array().unwrap().iter().enumerate() {
        let p = discover(&case["messages"]);
        let controls: Vec<Value> = p
            .controls
            .iter()
            .map(|c| json!({"id": c.id, "label": c.label, "mode": c.mode}))
            .collect();
        check(
            format!("discovery {i}"),
            &case["expected"],
            json!({"class": p.class, "controls": controls}),
        );
    }
    let resolved = v["resolve"].as_array().unwrap();
    assert!(resolved.len() >= 7, "the pinned vectors cover every layer");
    for (i, case) in resolved.iter().enumerate() {
        let file: MapFile = serde_json::from_value(case["map"].clone()).unwrap();
        let catalog: Vec<CatalogItem> = serde_json::from_value(case["catalog"].clone()).unwrap();
        let discovered = case.get("discovered").map(discover);
        let port = case["port"].as_str().unwrap();
        let got = match resolve(&file, port, &profiles, discovered.as_ref(), &catalog) {
            None => Value::Null,
            Some(r) => json!({
                "class": r.class,
                "profile": r.profile,
                "mappings": r.mappings,
                "deviceMap": r.device_map(port),
            }),
        };
        let name = case
            .get("name")
            .map_or(format!("resolve {i}"), Value::to_string);
        check(name, &case["expected"], got);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Every class profile the core ships gets something from curado's entries, never a DJ
/// controller, and each layer it gives reads into one of curado's engine actions.
#[test]
fn curados_classes_drive_every_class_profile_of_the_core() {
    let classes = class::bundled();
    let file = class::map_file(Vec::new());
    for profile in bundled_profiles() {
        let port = profile.ports.first().unwrap().clone();
        let r = resolve(&file, &port, &bundled_profiles(), None, &classes.catalog).unwrap();
        assert_eq!(r.class, profile.device_class(), "{}", profile.id);
        if r.class == DeviceClass::Dj {
            assert!(r.mappings.is_empty(), "{}", profile.id);
            continue;
        }
        assert!(
            r.mappings.iter().any(|m| m.layer == Layer::Auto),
            "{}: the default logic fills what the class leaves",
            profile.id
        );
        for m in r.mappings.iter().filter(|m| m.action != NONE) {
            // A continuous action the default logic gives with no deck is left free by curado.
            let read = class::action(&m.action, m.argument.as_ref());
            assert!(
                read.is_ok() || (m.layer == Layer::Auto && m.argument.is_none()),
                "{} {:?}: {:?}",
                profile.id,
                m.control,
                read
            );
        }
    }
}
