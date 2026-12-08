//! curado's controller presets and shared MIDI reader, independent of Tauri and the engine.

pub mod preset;

pub use nu9ve_midi::{
    default_tolerance, detect, input, message, Detected, Encoding, Explorer, Gate, Key, Kind,
    Message, Mode, Pickups, Seen,
};
