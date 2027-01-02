//! One in-memory handoff between outputs. No paths, decoder or lock on the audio thread.
use crate::{decode::Clip, dsp, EngineHandle, Renderer, Snapshot, PREVIEW_SLOT};
use std::sync::{atomic::Ordering, Arc};

#[derive(Clone)]
pub(super) struct Load {
    pub slot: usize,
    pub ticket: u64,
    pub clip: Arc<Clip>,
}

/// Only the device worker reads this. A load that never reached the meters cannot
/// displace the last playable clip, even if the device disappeared during decoding.
pub struct Recovery {
    pub(super) handle: EngineHandle,
    pub(super) loads: Vec<Load>,
}

impl Recovery {
    fn snapshot(&self) -> Result<Snapshot, String> {
        for _ in 0..50 {
            let processed = self.handle.0.processed.load(Ordering::Relaxed);
            if self.handle.failed() || processed == self.handle.command_revision() {
                if let Some(block) = self.handle.complete_block() {
                    return Ok(block);
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        Err("El motor está cambiando de estado. Vuelve a intentar.".into())
    }

    /// Apply the last complete block to a fresh renderer before the driver can see it.
    /// Positions and loop boundaries are in source frames, independent of the new DAC.
    pub(super) fn restore(self, renderer: &mut Renderer) -> Result<Vec<Load>, String> {
        let state = self.snapshot()?;
        let mut loads = self.loads;
        loads.retain(|load| {
            let slot = &state.slots[load.slot];
            load.slot != PREVIEW_SLOT && slot.id == load.clip.id && slot.load_ticket == load.ticket
        });
        if state.callbacks == 0 {
            return Ok(loads);
        }
        renderer.master_target = state.master;
        renderer.master_deck = state.master_deck;
        renderer.crossfader = state.crossfader;
        renderer.crossfader_curve = state.crossfader_curve;
        renderer.mix = dsp::crossfade(state.crossfader, state.crossfader_curve);
        renderer.sampler = state.sampler;
        renderer.sampler_level = state.sampler;
        renderer.auto_gain = state.auto_gain;
        renderer.cue_master = state.cue_master;
        renderer.cue_mix = state.cue_mix;
        renderer.cue_level = state.cue_level;
        for (i, slot) in state.slots.iter().take(PREVIEW_SLOT).enumerate() {
            let deck = &mut renderer.decks[i];
            deck.params.gain = slot.gain;
            deck.effects.snap_gain(slot.gain);
            deck.params.trim = slot.trim;
            deck.params.low = slot.low;
            deck.params.mid = slot.mid;
            deck.params.high = slot.high;
            deck.params.filter = slot.filter;
            deck.effects.set_filter(slot.filter);
            deck.params.high_pass = slot.high_pass;
            deck.effects.set_highpass(slot.high_pass);
            deck.cue = slot.cue;
            deck.quantize = slot.quantize;
            deck.loop_beats = slot.loop_beats;
            if slot.load_ticket == 0 {
                continue;
            }
            let load = loads.iter().find(|l| l.slot == i).ok_or(
                "No se pudo recuperar la pista confirmada. Se conserva la salida anterior.",
            )?;
            let frames = |seconds: f64| {
                (seconds * load.clip.sample_rate as f64).clamp(0., load.clip.samples.len() as f64)
            };
            deck.clip = Some(load.clip.clone());
            deck.load_ticket = load.ticket;
            if let Some(mask) = slot.stem_mask {
                deck.stems.select(mask, 0);
                deck.stems.tick();
            }
            deck.music = slot.music;
            deck.position = frames(slot.real.unwrap_or(slot.position));
            if !slot.rolling {
                deck.loop_in = frames(slot.loop_in);
                deck.loop_out = frames(slot.loop_out);
                deck.looping = slot.looping && deck.loop_out > deck.loop_in;
            }
            deck.apply_tuning(slot.tuning, renderer.sample_rate);
            deck.params.rate = slot.rate;
        }
        renderer.shared.next_load.store(
            self.handle.0.next_load.load(Ordering::Relaxed),
            Ordering::Relaxed,
        );
        Ok(loads)
    }
}
