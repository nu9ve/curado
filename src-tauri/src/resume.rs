//! Durable transport state. PCM, device state and play intent never cross a restart.
use crate::{playback::Queue, session::Mode, AppState, Database};
use curado_audio::{LoadStart, SlotSnapshot, Snapshot};
use serde::{Deserialize, Serialize};
use std::{sync::atomic::Ordering, time::Duration};

const KEY: &str = "playback-session-v1";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Deck {
    id: u64,
    position: f64,
    region: Option<(f64, f64, bool)>,
}

impl Deck {
    fn capture(slot: &SlotSnapshot) -> Option<Self> {
        if slot.load_ticket == 0 || slot.id == 0 {
            return None;
        }
        Some(Self {
            id: slot.id,
            position: slot.real.unwrap_or(slot.position).max(0.),
            region: (!slot.rolling && slot.loop_out > slot.loop_in).then_some((
                slot.loop_in,
                slot.loop_out,
                slot.looping,
            )),
        })
    }

    fn start(&self) -> LoadStart {
        LoadStart::Resume {
            position: self.position,
            region: self.region,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Order {
    ids: Vec<u64>,
    index: usize,
    repeat: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Session {
    decks: [Option<Deck>; 2],
    queue: Option<Order>,
}

fn valid_id(id: u64) -> bool {
    (1..=i64::MAX as u64).contains(&id)
}

impl Session {
    fn validate(&mut self) {
        for deck in &mut self.decks {
            if let Some(d) = deck {
                if !valid_id(d.id) || !d.position.is_finite() || d.position < 0. {
                    *deck = None;
                } else {
                    d.region = d
                        .region
                        .filter(|&(a, b, _)| a.is_finite() && b.is_finite() && a >= 0. && b > a);
                }
            }
        }
        self.queue = self.queue.take().filter(|q| {
            q.ids.len() <= crate::suite::MAX_QUEUE
                && q.ids.iter().copied().all(valid_id)
                && crate::playback::valid_repeat(&q.repeat)
                && self.decks[0]
                    .as_ref()
                    .is_some_and(|d| q.ids.get(q.index) == Some(&d.id))
        });
    }

    // A removed registration is gone. An offline volume still has an ID and can return.
    fn prune(&mut self, db: &Database) -> rusqlite::Result<()> {
        let mut known = db.connection.prepare("SELECT 1 FROM tracks WHERE id=?")?;
        for deck in &mut self.decks {
            if let Some(d) = deck {
                if !known.exists([d.id])? {
                    *deck = None;
                }
            }
        }
        if self.decks[0].is_none() {
            self.queue = None;
        }
        if let Some(order) = &mut self.queue {
            let mut ids = Vec::with_capacity(order.ids.len());
            let mut index = 0;
            for (n, &id) in order.ids.iter().enumerate() {
                if known.exists([id])? {
                    index += usize::from(n < order.index);
                    ids.push(id);
                }
            }
            order.ids = ids;
            order.index = index;
        }
        Ok(())
    }

    fn capture(&self, snapshot: &Snapshot, mode: Mode, q: &Queue) -> Option<Self> {
        if snapshot.callbacks == 0 {
            return None;
        }
        let decks: [_; 2] = std::array::from_fn(|i| Deck::capture(&snapshot.slots[i]));
        let queue = if mode != Mode::Player {
            None
        } else if q.enabled {
            Some(Order {
                ids: q.ids.clone(),
                index: q.confirmed_index(snapshot)?,
                repeat: q.repeat.clone(),
            })
        } else if decks[0].is_none() && q.cancellations == 0 {
            self.queue.clone()
        } else {
            None
        };
        // An empty slot after a failed decode must not erase an offline drive's bookmark.
        Some(Self {
            decks: std::array::from_fn(|i| decks[i].clone().or_else(|| self.decks[i].clone())),
            queue,
        })
    }

    fn attach_queue(&self, q: &mut Queue, mode: Mode, ticket: u64) {
        if let (Mode::Player, Some(order)) = (mode, &self.queue) {
            q.set(order.ids.clone(), order.repeat.clone());
            q.index = order.index;
            q.submitted(ticket, order.index);
        }
    }
}

pub struct Store {
    last: Session,
    ready: bool,
    dirty: bool,
    write_failed: bool,
}

impl Store {
    pub fn read(db: &Database) -> Self {
        // Even 2,000 maximal decimal IDs fit. Bound malformed input before parsing.
        let mut last: Session = db
            .connection
            .query_row(
                "SELECT value FROM settings WHERE key=? AND length(CAST(value AS BLOB))<=65536",
                [KEY],
                |r| r.get::<_, String>(0),
            )
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        last.validate();
        Self {
            ready: last.decks.iter().all(Option::is_none),
            last,
            dirty: false,
            write_failed: false,
        }
    }

    fn write(&mut self, db: &Database, next: Session) -> Result<(), String> {
        db.save(KEY, &next)?;
        self.last = next;
        self.dirty = false;
        Ok(())
    }
}

/// The playback worker runs this once. Never block startup, cue saving or exit on file reads.
pub fn restore(app: &AppState) {
    let mut saved = {
        let store = app.resume.lock().unwrap();
        if store.ready {
            return;
        }
        store.last.clone()
    };
    while app.require_output().is_err() {
        if !app.running.load(Ordering::Acquire) {
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let _decode = app.decode_gate.lock().unwrap();
    let original = saved.clone();
    if let Err(error) = saved.prune(&app.db.lock().unwrap()) {
        *app.resume_notice.lock().unwrap() = Some(format!("No se pudo leer la sesión. {error}"));
        app.resume.lock().unwrap().ready = true;
        return;
    }
    let mut notices = Vec::new();
    if original != saved {
        notices.push("Se omitieron pistas eliminadas de la biblioteca.".to_string());
    }
    for (slot, deck) in saved.decks.iter().enumerate() {
        let Some(deck) = deck else { continue };
        let replaced = || app.load_requests[slot].load(Ordering::SeqCst) != 0;
        if replaced() || (slot == 0 && app.queue.lock().unwrap().enabled) {
            continue;
        }
        let result = (|| {
            let clip = app.decode_track_unless(deck.id, &replaced)?;
            let mode = app.mode.lock().unwrap();
            let mut q = app.queue.lock().unwrap();
            let mut out = app.output.lock().unwrap();
            if replaced() || !app.running.load(Ordering::Acquire) {
                return Ok(());
            }
            let ticket =
                out.as_mut()
                    .ok_or(crate::NO_ENGINE)?
                    .load_with(slot, clip, deck.start())?;
            if slot == 0 && q.cancellations == 0 {
                saved.attach_queue(&mut q, *mode, ticket);
            }
            Ok::<_, String>(())
        })();
        if let Err(error) = result {
            if !replaced() {
                notices.push(format!("Deck {} · {error}", ["A", "B"][slot]));
            }
        }
    }
    if !notices.is_empty() {
        *app.resume_notice.lock().unwrap() = Some(notices.join(" "));
    }
    let mut store = app.resume.lock().unwrap();
    store.ready = true;
    // Keep only registered bookmarks when preserving unavailable slots.
    store.dirty = original != saved;
    store.last = saved;
}

fn capture(app: &AppState, previous: &Session) -> Option<Session> {
    let mode = app.mode.lock().unwrap();
    let q = app.queue.lock().unwrap();
    let out = app.output.lock().unwrap();
    let handle = &out.as_ref()?.handle;
    let snapshot = if handle.failed() {
        handle.complete_block()?
    } else {
        handle.settled_block()?
    };
    previous.capture(&snapshot, *mode, &q)
}

/// Serialize the final write with periodic checkpoints. No mode, queue or device
/// lock spans a SQLite write or a wait for the last audio command.
pub fn save(app: &AppState, exiting: bool) {
    let mut store = app.resume.lock().unwrap();
    if !store.ready || (!exiting && !app.running.load(Ordering::Acquire)) {
        return;
    }
    let mut next = capture(app, &store.last);
    if exiting && app.output.lock().unwrap().is_some() {
        for _ in 0..50 {
            if next.is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(2));
            next = capture(app, &store.last);
        }
    }
    let Some(next) = next else { return };
    if next == store.last && !store.dirty && !store.write_failed {
        return;
    }
    if let Err(error) = store.write(&app.db.lock().unwrap(), next) {
        *app.resume_notice.lock().unwrap() = Some(format!("No se pudo guardar la sesión. {error}"));
        store.write_failed = true;
    } else if store.write_failed {
        *app.resume_notice.lock().unwrap() = None;
        store.write_failed = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        playback::{self, Edit},
        test_player::open,
    };
    use curado_audio::{Action, Control};
    use std::path::Path;

    #[test]
    fn reopen_paused_at_an_acknowledged_duplicate_then_navigate_mix_and_panic() {
        let dir = std::env::temp_dir().join(format!(
            "curado-resume-{}-{}",
            std::process::id(),
            crate::suite::seed()
        ));
        std::fs::create_dir(&dir).unwrap();
        let files = crate::demo::create(&dir).unwrap();
        let mut block = [0_f32; 512];
        let a;
        let b;
        let before;
        {
            let (app, mut r) = open(&dir, 48000);
            let register = |i: usize| {
                app.db
                    .lock()
                    .unwrap()
                    .register_reference(&files[i], "test", "", 1.)
                    .unwrap()
            };
            a = register(2);
            b = register(3);
            restore(&app);
            app.start_queue(vec![a, a, b, a], "all".into()).unwrap();
            save(&app, false);
            assert!(app.db.lock().unwrap().setting::<Session>(KEY).is_none());
            r.render(&mut block, 2);
            playback::tick(&app);
            let rev = app.queue.lock().unwrap().status().revision;
            playback::edit_queue(&app, rev, Edit::Next).unwrap();
            let clip = app.decode_track(b).unwrap();
            let mut output = app.output.lock().unwrap();
            let out = output.as_mut().unwrap();
            out.load(1, clip, true).unwrap();
            for cmd in [
                Control::Seek(0.1),
                Control::LoopIn,
                Control::Seek(0.8),
                Control::LoopOut,
                Control::Seek(0.3),
            ] {
                out.handle.control(0, cmd).unwrap();
            }
            drop(output);
            r.render(&mut block, 2);
            before = app.snapshot().unwrap();
            assert!(before.slots[0].playing && before.slots[1].playing && before.slots[0].looping);
            // Quit between the callback and the next queue worker tick.
            app.running.store(false, Ordering::Release);
            save(&app, true);
            let session = app.db.lock().unwrap().setting::<Session>(KEY).unwrap();
            assert_eq!(session.queue.unwrap().index, 1);
        }
        {
            let (app, mut r) = open(&dir, 44100);
            save(&app, false);
            restore(&app);
            assert!(app.resume_notice.lock().unwrap().is_none());
            r.render(&mut block, 2);
            assert!(block.iter().all(|&s| s == 0.));
            playback::tick(&app);
            let now = app.snapshot().unwrap();
            for i in 0..2 {
                let (x, y) = (&before.slots[i], &now.slots[i]);
                assert_eq!(x.id, y.id);
                assert!(!y.playing);
                assert!((x.position - y.position).abs() < 1e-8);
                assert_eq!(
                    (x.loop_in, x.loop_out, x.looping),
                    (y.loop_in, y.loop_out, y.looping)
                );
            }
            let status = app.queue.lock().unwrap().status();
            assert!(status.active && !status.busy);
            assert_eq!((status.index, status.repeat.as_str()), (1, "all"));
            playback::edit_queue(&app, status.revision, Edit::Next).unwrap();
            r.render(&mut block, 2);
            playback::tick(&app);
            assert_eq!(app.snapshot().unwrap().slots[0].id, b);
            assert!(!app.snapshot().unwrap().slots[0].playing);
            assert_eq!(app.queue.lock().unwrap().index, 2);
            let rev = app.queue.lock().unwrap().status().revision;
            playback::edit_queue(&app, rev, Edit::Remove { index: 3 }).unwrap();
            app.db
                .lock()
                .unwrap()
                .connection
                .execute_batch("PRAGMA query_only=ON")
                .unwrap();
            save(&app, false);
            assert!(app.resume.lock().unwrap().write_failed);
            app.db
                .lock()
                .unwrap()
                .connection
                .execute_batch("PRAGMA query_only=OFF")
                .unwrap();
            save(&app, false);
            assert!(app.resume_notice.lock().unwrap().is_none());
            let edited = app
                .db
                .lock()
                .unwrap()
                .setting::<Session>(KEY)
                .unwrap()
                .queue
                .unwrap();
            assert_eq!((edited.index, edited.ids), (2, vec![a, a, b]));
            let writes = app.db.lock().unwrap().connection.total_changes();
            save(&app, false);
            assert_eq!(app.db.lock().unwrap().connection.total_changes(), writes);
            crate::change_mode(&app, Mode::Mix).unwrap();
            r.render(&mut block, 2);
            assert!(!app.queue.lock().unwrap().enabled);
            crate::change_mode(&app, Mode::Player).unwrap();
            app.start_queue(vec![a, b], "one".into()).unwrap();
            r.render(&mut block, 2);
            let request = crate::start_load(&app, 0).unwrap();
            std::thread::scope(|scope| {
                let manual = scope.spawn(|| crate::load_into_slot(&app, 0, request, || Ok(b)));
                while !manual.is_finished() {
                    r.render(&mut block, 2);
                    std::thread::sleep(Duration::from_millis(1));
                }
                assert_eq!(manual.join().unwrap().unwrap(), Some(b));
            });
            assert!(!app.queue.lock().unwrap().enabled);
            assert!(!app.snapshot().unwrap().slots[0].playing);
            app.start_queue(vec![a, b], "one".into()).unwrap();
            r.render(&mut block, 2);
            app.action(Action {
                slot: 0,
                kind: "panic".into(),
                value: 0.,
            })
            .unwrap();
            r.render(&mut block, 2);
            save(&app, true);
            let last = app.db.lock().unwrap().setting::<Session>(KEY).unwrap();
            assert!(last.queue.is_none());
            assert_eq!(last.decks[0].as_ref().unwrap().id, a);
        }
        // A disconnected file leaves the other deck available and never starts its successor.
        std::fs::rename(&files[2], dir.join("offline.wav")).unwrap();
        {
            let (app, mut r) = open(&dir, 48000);
            restore(&app);
            r.render(&mut block, 2);
            let snap = app.snapshot().unwrap();
            assert_eq!((snap.slots[0].id, snap.slots[1].id), (0, b));
            assert!(app.resume_notice.lock().unwrap().is_some());
            assert!(block.iter().all(|&s| s == 0.));
            save(&app, true);
            assert_eq!(
                app.resume.lock().unwrap().last.decks[0]
                    .as_ref()
                    .unwrap()
                    .id,
                a
            );
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn damaged_state_cannot_supply_paths_play_intent_or_an_unrelated_queue() {
        let db = Database::open(Path::new(":memory:")).unwrap();
        for raw in [
            "{",
            r#"{"decks":[{"path":"/tmp/test","playing":true},null],"queue":null}"#,
            &"x".repeat(65537),
        ] {
            db.connection
                .execute(
                    "INSERT OR REPLACE INTO settings(key,value) VALUES(?,?)",
                    rusqlite::params![KEY, raw],
                )
                .unwrap();
            assert_eq!(Store::read(&db).last, Session::default());
        }
        let mut saved = Session {
            decks: [
                Some(Deck {
                    id: 5,
                    position: 0.1,
                    region: Some((2., 1., true)),
                }),
                None,
            ],
            queue: None,
        };
        for (ids, index, repeat) in [
            (vec![5], 1, "one"),
            (vec![5], 0, "bad"),
            (vec![5; 2001], 0, "off"),
            (vec![3], 0, "all"),
        ] {
            saved.queue = Some(Order {
                ids,
                index,
                repeat: repeat.into(),
            });
            db.save(KEY, &saved).unwrap();
            let read = Store::read(&db).last;
            assert!(read.queue.is_none());
            assert!(read.decks[0].as_ref().unwrap().region.is_none());
        }
    }

    #[test]
    fn removed_ids_are_pruned_by_occurrence_while_an_offline_drive_is_preserved() {
        let db = Database::open(Path::new(":memory:")).unwrap();
        let id = db
            .register_reference(
                Path::new("/Volumes/curado-offline/song.wav"),
                "test",
                "",
                1.,
            )
            .unwrap();
        let mut session = Session {
            decks: [
                Some(Deck {
                    id,
                    position: 0.2,
                    region: None,
                }),
                None,
            ],
            queue: Some(Order {
                ids: vec![id + 1, id, id + 1, id, id + 1],
                index: 3,
                repeat: "all".into(),
            }),
        };
        session.prune(&db).unwrap();
        let q = session.queue.as_ref().unwrap();
        assert_eq!((&q.ids, q.index), (&vec![id, id], 1));
        db.edit(crate::LibraryEdit::RemoveTrack { track: id })
            .unwrap();
        session.prune(&db).unwrap();
        assert_eq!(session, Session::default());
    }
}
