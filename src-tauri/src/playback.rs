use crate::AppState;
use curado_audio::{decode::Clip, Control, Snapshot};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Decode the next track this many seconds before the current one ends.
pub const PREFETCH_SECONDS: f64 = 15.;

#[derive(Default)]
pub struct Queue {
    pub ids: Vec<u64>,
    pub index: usize,
    pub repeat: String,
    pub enabled: bool,
    armed: bool,
    advancing: bool,
    pub cancellations: u64,
    // A submitted transition has not advanced the queue until the renderer publishes this ticket.
    pending: Option<(u64, usize)>,
    pub error: Option<String>,
    /// At most one decoded clip waiting for the transition, inside the shared memory limit.
    prefetched: Option<(u64, Arc<Clip>)>,
    revision: u64,
    failed_prefetch: Option<u64>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PrefetchRequest {
    revision: u64,
    id: u64,
}
#[derive(Clone, Serialize)]
pub struct Status {
    pub revision: u64,
    pub busy: bool,
    pub count: usize,
    pub index: usize,
    pub active: bool,
    pub repeat: String,
    pub error: Option<String>,
}
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum Edit {
    Move { from: usize, to: usize },
    Remove { index: usize },
    Shuffle,
    Repeat { value: String },
    Stop,
    Previous,
    Next,
}

pub fn valid_repeat(value: &str) -> bool {
    matches!(value, "off" | "one" | "all")
}

const STALE: &str = "La cola cambió. Vuelve a intentarlo.";

/// What the playback worker must do after observing a snapshot.
#[derive(Debug, PartialEq)]
pub enum Step {
    /// Load and start this track (prefetched clip when available).
    Next(u64),
    /// Repeat-one: the same clip is still loaded; seek to zero instead of decoding again.
    Restart,
}
impl Queue {
    pub fn status(&self) -> Status {
        Status {
            revision: self.revision,
            busy: self.enabled && (self.pending.is_some() || self.advancing),
            count: self.ids.len(),
            index: self.index,
            active: self.enabled,
            repeat: self.repeat.clone(),
            error: self.error.clone(),
        }
    }
    pub fn set(&mut self, ids: Vec<u64>, repeat: String) {
        let revision = self.revision.wrapping_add(1);
        *self = Self {
            ids,
            repeat,
            enabled: true,
            cancellations: self.cancellations,
            revision,
            ..Default::default()
        };
    }
    pub fn cancel(&mut self) {
        self.cancellations = self.cancellations.wrapping_add(1);
        self.enabled = false;
        self.pending = None;
        self.advancing = false;
        self.armed = false;
        self.error = None;
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn entries(&self, revision: u64) -> Result<Vec<u64>, String> {
        if !self.enabled || self.revision != revision {
            return Err(STALE.into());
        }
        Ok(self.ids.clone())
    }

    /// Read the index of this complete block without committing a transition on the
    /// autosave thread. The same ID can occur on both sides of a pending load.
    pub fn confirmed_index(&self, snap: &Snapshot) -> Option<usize> {
        let a = &snap.slots[0];
        let index = match self.pending {
            Some((ticket, index)) if a.load_ticket == ticket => index,
            Some(_) => return None,
            None => self.index,
        };
        (self.enabled && a.load_ticket != 0 && self.ids.get(index) == Some(&a.id)).then_some(index)
    }

    fn check_edit(&self, revision: u64) -> Result<(), String> {
        if !self.enabled || self.revision != revision || self.advancing || self.pending.is_some() {
            return Err(STALE.into());
        }
        Ok(())
    }

    fn edit(&mut self, revision: u64, edit: Edit) -> Result<(), String> {
        self.check_edit(revision)?;
        let upcoming = self.index + 1..self.ids.len();
        match edit {
            Edit::Move { from, to } if upcoming.contains(&from) && upcoming.contains(&to) => {
                let id = self.ids.remove(from);
                self.ids.insert(to, id);
            }
            Edit::Remove { index } if upcoming.contains(&index) => {
                self.ids.remove(index);
            }
            Edit::Shuffle if upcoming.len() >= 2 => {
                let tail = &mut self.ids[upcoming];
                let before = tail.to_vec();
                crate::suite::shuffle_tracks(tail, crate::suite::seed());
                if tail == before {
                    tail.rotate_left(1);
                }
            }
            Edit::Repeat { value } if valid_repeat(&value) => self.repeat = value,
            Edit::Stop => {
                self.cancel();
                return Ok(());
            }
            _ => return Err("Edición de cola inválida".into()),
        }
        self.revision = self.revision.wrapping_add(1);
        self.prefetched = None;
        self.failed_prefetch = None;
        self.error = None;
        Ok(())
    }

    pub(crate) fn neighbor(&self, revision: u64, forward: bool) -> Result<usize, String> {
        self.check_edit(revision)?;
        let len = self.ids.len();
        match (forward, self.index) {
            (true, i) if i + 1 < len => Ok(i + 1),
            (false, i) if i > 0 => Ok(i - 1),
            (true, _) if self.repeat == "all" => Ok(0),
            (false, _) if self.repeat == "all" => Ok(len - 1),
            _ => Err("Llegaste al límite de la cola".into()),
        }
    }

    pub fn submitted(&mut self, ticket: u64, index: usize) {
        self.pending = Some((ticket, index));
        self.armed = false;
    }
    fn acknowledge(&mut self, snap: &Snapshot) {
        if let Some((ticket, index)) = self.pending {
            let slot = &snap.slots[0];
            if ticket == slot.load_ticket && self.ids.get(index) == Some(&slot.id) {
                self.index = index;
                self.revision = self.revision.wrapping_add(1);
                self.pending = None;
                self.prefetched = None;
                self.failed_prefetch = None;
                self.error = None;
            }
        }
    }
    /// Invalidate a tick taken from the previous stream, keeping a valid decoded successor.
    pub fn handoff(&mut self, snap: &Snapshot) {
        self.acknowledge(snap);
        let rejected_first = self.pending.is_some_and(|(_, index)| index == self.index);
        self.pending = None;
        self.advancing = false;
        self.armed = false;
        self.revision = self.revision.wrapping_add(1);
        if self.enabled && (rejected_first || self.ids.get(self.index) != Some(&snap.slots[0].id)) {
            self.enabled = false;
            self.error =
                Some("La pista de la cola no llegó a cargarse. Inicia la cola de nuevo.".into());
        }
    }
    fn upcoming(&self) -> Option<u64> {
        if self.repeat == "one" {
            return None;
        }
        match self.ids.get(self.index + 1) {
            Some(id) => Some(*id),
            None if self.repeat == "all" => self.ids.first().copied(),
            None => None,
        }
    }
    /// The track worth decoding now, if the current one is close to its end.
    pub fn wants_prefetch(&self, snap: &Snapshot) -> Option<PrefetchRequest> {
        let a = &snap.slots[0];
        let next = self.upcoming()?;
        let near_end = a.playing && a.duration > 0. && a.duration - a.position < PREFETCH_SECONDS;
        let current = self.ids.get(self.index).copied() == Some(a.id);
        let pending = self.prefetched.as_ref().map(|(id, _)| *id);
        (self.enabled
            && !snap.stream_error
            && self.pending.is_none()
            && current
            && near_end
            && pending != Some(next)
            && self.failed_prefetch != Some(next))
        .then_some(PrefetchRequest {
            revision: self.revision,
            id: next,
        })
    }
    pub fn finish_prefetch(&mut self, request: PrefetchRequest, result: Result<Arc<Clip>, String>) {
        if self.enabled && self.revision == request.revision && self.upcoming() == Some(request.id)
        {
            match result {
                Ok(clip) => {
                    self.prefetched = Some((request.id, clip));
                    self.error = None;
                }
                Err(error) => {
                    // Do not repeatedly decode a missing/corrupt file at every 50 ms tick.
                    // A new queue session resets this; advance still gets one final attempt.
                    self.failed_prefetch = Some(request.id);
                    self.error = Some(error);
                }
            }
        }
    }
    fn prefetched(&self, id: u64) -> Option<Arc<Clip>> {
        self.prefetched
            .as_ref()
            .filter(|(pending, _)| *pending == id)
            .map(|(_, clip)| clip.clone())
    }

    /// Disabled queues release their decoded clip on the worker, never in the callback.
    pub fn release_if_idle(&mut self) -> Option<Arc<Clip>> {
        if self.enabled {
            None
        } else {
            self.prefetched.take().map(|(_, clip)| clip)
        }
    }
    pub fn finished(&mut self, snap: &Snapshot) -> Option<Step> {
        if !self.enabled || snap.stream_error {
            return None;
        }
        self.acknowledge(snap);
        if self.pending.is_some() {
            return None;
        }
        let a = &snap.slots[0];
        if self.ids.get(self.index).copied() != Some(a.id) {
            return None;
        }
        if a.playing {
            self.armed = true;
            return None;
        }
        if self.armed && a.duration > 0. && a.position >= a.duration - 0.0001 {
            self.armed = false;
            if self.repeat == "one" {
                return Some(Step::Restart);
            }
            if let Some(id) = self.upcoming() {
                return Some(Step::Next(id));
            }
            self.enabled = false;
        }
        None
    }
}
pub fn tick(app: &AppState) {
    let (revision, step, prefetch, idle) = {
        let mut queue = app.queue.lock().unwrap();
        let Some(snapshot) = app
            .output
            .lock()
            .unwrap()
            .as_ref()
            .and_then(|o| o.handle.complete_block())
        else {
            return;
        };

        let step = queue.finished(&snapshot);
        queue.advancing = step.is_some();
        let prefetch = queue.wants_prefetch(&snapshot);
        (queue.revision, step, prefetch, queue.release_if_idle())
    };
    drop(idle);
    let result = match step {
        Some(Step::Restart) => (|| {
            let queue = app.queue.lock().unwrap();
            if !queue.enabled || queue.revision != revision {
                return Ok(());
            }
            let output = app.output.lock().unwrap();
            let handle = &output.as_ref().ok_or(crate::NO_ENGINE)?.handle;
            if handle.failed() {
                return Ok(());
            }
            handle.control(0, Control::Trigger)
        })(),
        Some(Step::Next(id)) => advance(app, revision, id),
        None => {
            if let Some(request) = prefetch {
                // Decode without holding queue/output; a manual load may cancel the queue meanwhile.
                let decoded = {
                    let _decode = app.decode_gate.lock().unwrap();
                    {
                        let queue = app.queue.lock().unwrap();
                        if !queue.enabled
                            || queue.revision != request.revision
                            || queue.upcoming() != Some(request.id)
                        {
                            return;
                        }
                    }
                    app.decode_track(request.id)
                };
                app.queue.lock().unwrap().finish_prefetch(request, decoded);
            }
            Ok(())
        }
    };
    let mut q = app.queue.lock().unwrap();
    if q.revision == revision {
        q.advancing = false;
    }
    if let Err(e) = result {
        if q.revision == revision
            && q.enabled
            && !app
                .output
                .lock()
                .unwrap()
                .as_ref()
                .is_some_and(|o| o.handle.failed())
        {
            q.error = Some(e);
            q.enabled = false;
        }
    }
}
pub fn edit_queue(app: &AppState, revision: u64, edit: Edit) -> Result<(), String> {
    let forward = match edit {
        Edit::Next => true,
        Edit::Previous => false,
        other => return app.queue.lock().unwrap().edit(revision, other),
    };
    let _decode = app.decode_gate.lock().unwrap();
    let (index, id, ready) = {
        let q = app.queue.lock().unwrap();
        let index = q.neighbor(revision, forward)?;
        let id = q.ids[index];
        (index, id, q.prefetched(id))
    };
    let clip = match ready {
        Some(clip) => clip,
        None => app.decode_track(id)?,
    };
    let mut q = app.queue.lock().unwrap();
    q.check_edit(revision)?;
    let mut output = app.output.lock().unwrap();
    let ticket = output.as_mut().ok_or(crate::NO_ENGINE)?.load_with(
        0,
        clip,
        curado_audio::LoadStart::Follow,
    )?;
    q.submitted(ticket, index);
    Ok(())
}

fn advance(app: &AppState, revision: u64, id: u64) -> Result<(), String> {
    let _decode = app.decode_gate.lock().unwrap();
    let ready = {
        let queue = app.queue.lock().unwrap();
        if !queue.enabled || queue.revision != revision || queue.upcoming() != Some(id) {
            return Ok(());
        }
        queue.prefetched(id)
    };
    let clip = match ready {
        Some(clip) => clip,
        None => app.decode_track(id)?,
    };
    // A manual load may cancel the queue while the background decode runs.
    let mut queue = app.queue.lock().unwrap();
    if !queue.enabled || queue.revision != revision || queue.upcoming() != Some(id) {
        return Ok(());
    }
    let mut output = app.output.lock().unwrap();
    let output = output.as_mut().ok_or(crate::NO_ENGINE)?;
    if output.handle.failed() {
        return Ok(());
    }
    let ticket = output.load(0, clip, true)?;
    let index = (queue.index + 1) % queue.ids.len();
    queue.submitted(ticket, index);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn clip(id: u64) -> Arc<Clip> {
        Arc::new(Clip {
            stems: None,
            loudness: None,
            beats: None,
            id,
            cues: Default::default(),
            samples: vec![],
            sample_rate: 48000,
            waveform: vec![],
            title: None,
            artist: None,
            music: Default::default(),
        })
    }
    #[test]
    fn editing_the_tail_preserves_the_current_occurrence_and_rejects_old_work() {
        let (h, _) = curado_audio::engine(48000);
        let mut snap = h.snapshot();
        snap.slots[0].id = 8;
        snap.slots[0].duration = 5.;
        snap.slots[0].playing = true;
        let mut q = Queue::default();
        q.set(vec![8, 8, 9, 10, 11, 12], "all".into());
        q.index = 1;
        q.finished(&snap);
        let old = q.wants_prefetch(&snap).unwrap();
        q.finish_prefetch(old, Ok(clip(9)));
        q.edit(old.revision, Edit::Move { from: 5, to: 2 }).unwrap();
        assert_eq!(q.ids, [8, 8, 12, 9, 10, 11]);
        assert!(q.entries(old.revision).is_err());
        assert!(q.edit(old.revision, Edit::Remove { index: 2 }).is_err());
        assert!(q.edit(q.revision, Edit::Remove { index: 1 }).is_err());
        assert!(q.edit(q.revision, Edit::Move { from: 0, to: 3 }).is_err());
        q.edit(q.revision, Edit::Remove { index: 2 }).unwrap();
        assert_eq!(q.upcoming(), Some(9));
        q.finish_prefetch(old, Err("late".into()));
        q.finish_prefetch(old, Ok(clip(9)));
        assert!(q.prefetched.is_none() && q.error.is_none());
        let request = q.wants_prefetch(&snap).unwrap();
        q.edit(q.revision, Edit::Shuffle).unwrap();
        q.finish_prefetch(request, Ok(clip(9)));
        assert!(q.prefetched.is_none());
        assert!(q.armed && q.enabled);
        assert_eq!(&q.ids[..2], &[8, 8]);
        assert_ne!(&q.ids[2..], &[9, 10, 11]);
        let mut sorted = q.ids.clone();
        sorted.sort();
        assert_eq!(sorted, [8, 8, 9, 10, 11]);
        snap.slots[0].playing = false;
        snap.slots[0].position = 5.;
        assert_eq!(q.finished(&snap), Some(Step::Next(q.ids[2])));
    }

    #[test]
    fn queue_navigation_respects_repeat_and_load_tickets() {
        let mut q = Queue::default();
        q.set(vec![1, 2, 3], "off".into());
        assert!(q.neighbor(q.revision, false).is_err());
        assert!(q
            .edit(
                q.revision,
                Edit::Repeat {
                    value: "bad".into()
                }
            )
            .is_err());
        q.edit(
            q.revision,
            Edit::Repeat {
                value: "all".into(),
            },
        )
        .unwrap();
        assert_eq!(q.neighbor(q.revision, false), Ok(2));
        q.index = 2;
        assert_eq!(q.neighbor(q.revision, true), Ok(0));
        q.edit(
            q.revision,
            Edit::Repeat {
                value: "one".into(),
            },
        )
        .unwrap();
        assert!(q.neighbor(q.revision, true).is_err());
        assert_eq!(q.neighbor(q.revision, false), Ok(1));
        assert_eq!(q.upcoming(), None);
        q.submitted(7, 1);
        assert!(q.neighbor(q.revision, false).is_err());
        assert!(q.edit(q.revision, Edit::Stop).is_err());
        q.cancel();
        assert!(q.pending.is_none() && !q.enabled);
    }

    #[test]
    fn integrated_levels_match_the_shared_planar_recordings() {
        use std::{fs, path::Path};
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../vendor/nu9ve-core/data/audio");
        let vectors: serde_json::Value =
            serde_json::from_slice(&fs::read(data.join("loudness-vectors-v1.json")).unwrap())
                .unwrap();
        let goldens = &vectors["goldens"];
        let rate = goldens["sample_rate"].as_u64().unwrap() as u32;
        let tolerance = goldens["tolerance_lu"].as_f64().unwrap();
        let dir = data.join(goldens["folder"].as_str().unwrap());
        let cases = goldens["cases"].as_array().unwrap();
        assert_eq!(cases.len(), 23);
        for case in cases {
            let file = case["file"].as_str().unwrap();
            let frames = case["frames"].as_u64().unwrap() as usize;
            let channels = case["channels"].as_u64().unwrap() as usize;
            let bytes = fs::read(dir.join(file)).unwrap();
            assert_eq!(bytes.len(), 4 * frames * channels);
            assert!((1..=2).contains(&channels));
            // Leave the second channel silent for mono to preserve the reference energy.
            let mut stereo = vec![[0.; 2]; frames];
            for (i, sample) in bytes.as_chunks::<4>().0.iter().enumerate() {
                stereo[i % frames][i / frames] = f32::from_le_bytes(*sample);
            }
            let actual = curado_audio::loudness::integrated(&stereo, rate).unwrap() as f64;
            let expected = case["integrated_lufs"].as_f64().unwrap();
            assert!(
                (actual - expected).abs() <= tolerance,
                "{file}: {actual} LUFS, expected {expected}"
            );
        }
    }
    #[test]
    fn rejected_output_change_preserves_playback_and_the_prefetched_transition() {
        use std::sync::{
            atomic::{AtomicU64, Ordering},
            Mutex,
        };
        let (mut old, mut renderer) = crate::Output::offline(48000, None).unwrap();
        let mut live = clip(20);
        Arc::get_mut(&mut live).unwrap().samples = vec![[0.1; 2]; 1024];
        old.load(0, live, true).unwrap();
        renderer.render(&mut [0_f32; 256], 2);
        let snap = old.handle.snapshot();
        let mut q = Queue::default();
        q.set(vec![10, 20, 30], "all".into());
        q.index = 1;
        assert_eq!(q.finished(&snap), None);
        let request = q.wants_prefetch(&snap).unwrap();
        let next = clip(30);
        q.finish_prefetch(request, Ok(next.clone()));
        let current = Mutex::new(Some(old));
        let queue = Mutex::new(q);
        let generation = AtomicU64::new(7);
        let running = std::sync::atomic::AtomicBool::new(true);
        let mode = Mutex::default();
        let switch = crate::OutputSwitch {
            current: &current,
            queue: &queue,
            mode: &mode,
            generation: &generation,
            running: &running,
        };
        for reason in ["missing device", "invalid buffer"] {
            let result = switch.replace(false, |_| Err(reason.into()));
            assert_eq!(result, Err(reason.into()));
            assert_eq!(generation.load(Ordering::Acquire), 7);
            let q = queue.lock().unwrap();
            assert!(q.enabled && q.armed);
            assert_eq!(q.index, 1);
            assert_eq!(q.repeat, "all");
            assert!(Arc::ptr_eq(&q.prefetched.as_ref().unwrap().1, &next));
        }
        renderer.render(&mut [0_f32; 2048], 2);
        let snap = current.lock().unwrap().as_ref().unwrap().handle.snapshot();
        let mut q = queue.lock().unwrap();
        assert_eq!(q.finished(&snap), Some(Step::Next(30)));
        assert!(Arc::ptr_eq(&q.prefetched(30).unwrap(), &next));
    }

    #[test]
    fn output_change_needs_a_live_candidate_and_playback_requires_a_new_command() {
        for lost in [false, true] {
            check_output_change(lost);
        }
    }
    fn check_output_change(lost: bool) {
        use curado_audio::output::{start_from, Output};
        use std::sync::{
            atomic::{AtomicBool, AtomicU64, Ordering},
            Mutex,
        };
        let (mut out, mut renderer) = Output::offline(48000, None).unwrap();
        let mut live = clip(20);
        Arc::get_mut(&mut live).unwrap().samples = vec![[0.1; 2]; 1024];
        out.load(0, live, true).unwrap();
        let old = out.handle.clone();
        renderer.render(&mut [0_f32; 256], 2);
        let before = old.snapshot();
        let mut q = Queue::default();
        q.set(vec![10, 20, 30], "all".into());
        q.index = 1;
        q.finished(&before);
        let next = clip(30);
        let request = q.wants_prefetch(&before).unwrap();
        q.finish_prefetch(request, Ok(next.clone()));
        let queue = Mutex::new(q);
        let current = Mutex::new(Some(out));
        let generation = AtomicU64::new(7);
        let running = AtomicBool::new(true);
        let mode = Mutex::default();
        let switch = crate::OutputSwitch {
            current: &current,
            queue: &queue,
            generation: &generation,
            running: &running,
            mode: &mode,
        };
        assert!(switch
            .replace(false, |prev| start_from(None, Some(0), prev))
            .is_err());
        assert!(switch
            .replace(false, |prev| Ok(Output::offline(44100, prev)?.0))
            .is_err());
        assert!(switch
            .replace(false, |prev| {
                let (output, mut candidate) = Output::offline(44100, prev)?;
                candidate.render(&mut [0_f32; 256], 2);
                old.control(0, Control::Master(0.4))?;
                Ok(output)
            })
            .is_err());
        assert_eq!(generation.load(Ordering::Acquire), 7);
        assert!(!old.failed());
        renderer.render(&mut [0_f32; 256], 2);
        let position = old.snapshot().slots[0].position;
        if lost {
            old.fail();
        }
        assert_eq!(
            switch.replace(true, |_| panic!("no implicit replacement")),
            Ok(false)
        );
        let mut installed = None;
        assert_eq!(
            switch.replace(false, |prev| {
                let (output, mut candidate) = Output::offline(44100, prev)?;
                candidate.render(&mut [0_f32; 256], 2);
                installed = Some(candidate);
                Ok(output)
            }),
            Ok(true)
        );
        assert!(old.failed());
        assert_eq!(generation.load(Ordering::Acquire), 8);
        let handle = current.lock().unwrap().as_ref().unwrap().handle.clone();
        let snap = handle.snapshot();
        assert_eq!(snap.slots[0].position, position);
        assert_eq!(snap.master, 0.4);
        assert!(!snap.slots[0].playing);
        let mut q = queue.lock().unwrap();
        assert!(q.enabled && !q.armed);
        assert_eq!((q.index, q.repeat.as_str()), (1, "all"));
        assert_eq!(q.finished(&snap), None);
        assert!(Arc::ptr_eq(&q.prefetched(30).unwrap(), &next));
        let mut installed = installed.unwrap();
        handle.control(0, Control::Play).unwrap();
        installed.render(&mut [0_f32; 256], 2);
        assert_eq!(q.finished(&handle.snapshot()), None);
        installed.render(&mut [0_f32; 2048], 2);
        assert_eq!(q.finished(&handle.snapshot()), Some(Step::Next(30)));
        drop(q);
        assert_eq!(
            switch.replace(false, |prev| {
                let (output, mut candidate) = Output::offline(48000, prev)?;
                candidate.render(&mut [0_f32; 256], 2);
                running.store(false, Ordering::Release);
                Ok(output)
            }),
            Ok(false)
        );
        assert_eq!(generation.load(Ordering::Acquire), 8);
        assert!(!handle.failed());
    }

    #[test]
    fn only_a_confirmed_ticket_advances_duplicate_ids_after_loss() {
        let (h, _) = curado_audio::engine(48000);
        for confirmed in [false, true] {
            let mut q = Queue::default();
            q.set(vec![42, 42], "off".into());
            let mut snap = h.snapshot();
            snap.slots[0].id = 42;
            snap.slots[0].load_ticket = 1;
            q.prefetched = Some((42, clip(42)));
            q.submitted(2, 1);
            assert_eq!(q.finished(&snap), None);
            assert_eq!(q.index, 0);
            snap.stream_error = true;
            snap.slots[0].load_ticket = 2;
            assert_eq!(q.finished(&snap), None);
            assert_eq!(q.index, 0);
            snap.stream_error = false;
            if !confirmed {
                snap.slots[0].load_ticket = 1;
            }
            q.handoff(&snap);
            assert_eq!(q.index, usize::from(confirmed));
            assert_eq!(q.prefetched.is_none(), confirmed);
            assert!(q.enabled && !q.armed && q.pending.is_none());
        }
    }
    #[test]
    fn advances_only_after_playback_reaches_end() {
        let (handle, _) = curado_audio::engine(48000);
        let mut snap = handle.snapshot();
        let mut q = Queue::default();
        q.set(vec![10, 20], "off".into());
        snap.slots[0].id = 10;
        snap.slots[0].duration = 5.;
        assert!(q.finished(&snap).is_none());
        snap.slots[0].playing = true;
        q.finished(&snap);
        snap.slots[0].playing = false;
        snap.slots[0].position = 2.;
        assert!(q.finished(&snap).is_none());
        snap.slots[0].position = 5.;
        assert_eq!(q.finished(&snap), Some(Step::Next(20)));
        assert!(q.finished(&snap).is_none());
    }
    #[test]
    fn repeat_policies_do_not_advance_paused_tracks() {
        let (h, _) = curado_audio::engine(48000);
        let mut snap = h.snapshot();
        snap.slots[0].id = 1;
        snap.slots[0].duration = 1.;
        for (policy, expected, active) in [
            ("off", None, false),
            ("one", Some(Step::Restart), true),
            ("all", Some(Step::Next(1)), true),
        ] {
            let mut q = Queue::default();
            q.set(vec![1], policy.into());
            snap.slots[0].playing = true;
            q.finished(&snap);
            snap.slots[0].playing = false;
            snap.slots[0].position = 1.;
            assert_eq!(q.finished(&snap), expected);
            assert_eq!(q.enabled, active);
        }
    }
    #[test]
    fn prefetches_next_track_near_the_end_and_releases_when_stopped() {
        let (h, _) = curado_audio::engine(48000);
        let mut snap = h.snapshot();
        let mut q = Queue::default();
        q.set(vec![1, 2], "off".into());
        snap.slots[0].id = 1;
        snap.slots[0].duration = 100.;
        snap.slots[0].playing = true;
        snap.slots[0].position = 10.;
        assert_eq!(q.wants_prefetch(&snap), None, "too early");
        snap.slots[0].position = 90.;
        let request = q.wants_prefetch(&snap).unwrap();
        assert_eq!(request.id, 2);
        q.finish_prefetch(PrefetchRequest { id: 7, ..request }, Ok(clip(7)));
        assert_eq!(q.wants_prefetch(&snap), Some(request), "ignores stale ids");
        q.finish_prefetch(request, Ok(clip(2)));
        assert_eq!(q.wants_prefetch(&snap), None, "already decoded");
        assert!(q.prefetched(3).is_none(), "mismatch cannot take the clip");
        q.finish_prefetch(request, Ok(clip(2)));
        assert_eq!(q.prefetched(2).map(|c| c.id), Some(2));
        q.finish_prefetch(request, Ok(clip(2)));
        q.enabled = false;
        assert!(q.release_if_idle().is_some());
        let mut one = Queue::default();
        one.set(vec![1], "one".into());
        assert_eq!(
            one.wants_prefetch(&snap),
            None,
            "repeat one reuses the loaded clip"
        );
    }
    #[test]
    fn failed_prefetch_is_bounded_and_old_results_cannot_modify_a_new_queue() {
        let (h, _) = curado_audio::engine(48000);
        let mut snap = h.snapshot();
        snap.slots[0].id = 1;
        snap.slots[0].duration = 100.;
        snap.slots[0].position = 90.;
        snap.slots[0].playing = true;
        let mut q = Queue::default();
        q.set(vec![1, 2], "off".into());
        let old = q.wants_prefetch(&snap).unwrap();
        q.finish_prefetch(old, Err("missing file".into()));
        assert_eq!(q.error.as_deref(), Some("missing file"));
        for _ in 0..100 {
            assert!(q.wants_prefetch(&snap).is_none());
        }
        assert!(q.enabled, "the current track can still finish");
        q.set(vec![1, 2], "off".into());
        let current = q.wants_prefetch(&snap).unwrap();
        assert_ne!(
            current, old,
            "same track IDs do not imply the same queue session"
        );
        q.finish_prefetch(old, Err("late error".into()));
        q.finish_prefetch(old, Ok(clip(2)));
        assert!(q.error.is_none());
        assert!(q.prefetched.is_none());
        q.finish_prefetch(current, Ok(clip(2)));
        assert_eq!(q.prefetched(2).unwrap().id, 2);
        q.enabled = false;
        q.finish_prefetch(current, Err("cancelled".into()));
        assert!(q.error.is_none());
    }
}
