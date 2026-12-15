//! curado's controller presets and shared MIDI reader, independent of Tauri and the engine.

pub mod class;
pub mod grid;
pub mod preset;

pub use nu9ve_midi::map::{Argument as MapArgument, DeviceMap};
pub use nu9ve_midi::{
    default_tolerance, detect, input, message, Detected, Encoding, Explorer, Gate, Key, Kind,
    Message, Mode, Pickups, Seen,
};
pub use nu9ve_midi::{ActionState, Color, Light, LightBoard};
pub use nu9ve_midi::{DeviceClass, Discovery, ItemKind, Layer};
