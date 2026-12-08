//! What curado's tempo faders rely on from `nu9ve_midi::Pickups` (see `tempo_fader` in
//! src-tauri/src/midi.rs): capture returns the target unchanged, a new context starts over, and a
//! f32 tempo that rounds just past a range end still counts as that end.

use curado_midi::{default_tolerance, Pickups};

#[derive(Clone, Copy, PartialEq)]
struct Context {
    revision: u64,
}

#[test]
fn capture_returns_the_target_then_follows_the_fader() {
    let mut pickups = Pickups::new();
    let tolerance = default_tolerance(7);
    let at = Context { revision: 1 };
    assert_eq!(pickups.apply("a", at, 0.8, 0.5, tolerance), None);
    assert!(!pickups.captured(&"a"));
    assert_eq!(pickups.apply("a", at, 0.45, 0.5, tolerance), Some(0.5));
    assert_eq!(pickups.apply("a", at, 0.4, 0.5, tolerance), Some(0.4));
}

#[test]
fn a_new_revision_waits_for_the_fader_again() {
    let mut pickups = Pickups::new();
    let tolerance = default_tolerance(14);
    assert_eq!(
        pickups.apply("a", Context { revision: 1 }, 0.5, 0.5, tolerance),
        Some(0.5)
    );
    // The tempo moved elsewhere (keys, sync): the fader no longer drives it.
    assert_eq!(
        pickups.apply("a", Context { revision: 2 }, 0.5, 0.7, tolerance),
        None
    );
}

#[test]
fn a_target_rounding_past_the_end_is_the_end() {
    let mut pickups = Pickups::new();
    let target = 1.000_000_5;
    let caught = pickups.apply(
        "a",
        Context { revision: 1 },
        1.,
        target,
        default_tolerance(7),
    );
    assert_eq!(caught, Some(1.));
    // tempo_fader compares with the clamped target, so the capture sends no tempo.
    assert_eq!(caught, Some(target.clamp(0., 1.)));
}
