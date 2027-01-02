//! macOS system transport. No WebView, event tap, PCM or work on the audio thread.
use crate::{playback, session::Mode, AppState, Output};
use curado_audio::{Action, LoadStart};
use std::{
    ffi::{c_char, CString},
    sync::{atomic::Ordering, mpsc, Arc, OnceLock},
    time::{Duration, Instant},
};

type Submit = extern "C" fn(u64, i32, f64) -> i32;
extern "C" {
    fn curado_media_update(
        submit: Submit,
        token: u64,
        title: *const c_char,
        artist: *const c_char,
        duration: f64,
        position: f64,
        rate: f64,
        index: u32,
        count: u32,
        previous: i32,
        next: i32,
    );
    fn curado_media_shutdown();
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Target {
    generation: u64,
    ticket: u64,
    id: u64,
    revision: u64,
    queue: Option<(usize, usize)>,
    previous: bool,
    next: bool,
}

#[derive(Clone, Copy, Debug)]
struct Frame {
    target: Target,
    duration: f64,
    position: f64,
    rate: f64,
}

impl Frame {
    // The system advances elapsed time itself. Only re-anchor after a discontinuity.
    fn changed(self, old: Self, elapsed: f64) -> bool {
        if self.target != old.target || (self.rate == 0.) != (old.rate == 0.) {
            return true;
        }
        // Coalesce continuous tempo and scrub gestures, including while paused.
        if elapsed < 0.25 {
            return false;
        }
        if self.rate != old.rate {
            return true;
        }
        let expected = old.position + elapsed * old.rate;
        if self.rate == 0. {
            self.position != old.position
        } else {
            (self.position - expected).abs() > 0.35
        }
    }
}

// A busy publication is transient. An unavailable player relinquishes Now Playing.
enum Read<T> {
    Busy,
    Idle,
    Ready(T),
}

/// Use the same lock order as output replacement. Keep the validation and the
/// command together so a delayed key cannot reach Mix or a replacement load.
fn with_player<T>(app: &AppState, use_frame: impl FnOnce(Frame, &mut Output) -> T) -> Read<T> {
    let mode = app.mode.lock().unwrap();
    if *mode != Mode::Player || !app.running.load(Ordering::Acquire) {
        return Read::Idle;
    }
    let queue = app.queue.lock().unwrap();
    let mut out = app.output.lock().unwrap();
    let Some(out) = out.as_mut() else {
        return Read::Idle;
    };
    if out.handle.failed() {
        return Read::Idle;
    }
    let Some(snap) = out.handle.settled_block() else {
        return Read::Busy;
    };
    let a = &snap.slots[0];
    if snap.stream_error
        || a.load_ticket == 0
        || a.id == 0
        || a.duration <= 0.
        || (!a.playing && snap.master == 0.)
    {
        return Read::Idle;
    }
    let status = queue.status();
    if status.busy || (status.active && queue.confirmed_index(&snap).is_none()) {
        return Read::Busy;
    }
    let target = Target {
        generation: app.generation.load(Ordering::Acquire),
        ticket: a.load_ticket,
        id: a.id,
        revision: status.revision,
        queue: status.active.then_some((status.index, status.count)),
        previous: !status.active || queue.neighbor(status.revision, false).is_ok(),
        next: !status.active || queue.neighbor(status.revision, true).is_ok(),
    };
    Read::Ready(use_frame(
        Frame {
            target,
            duration: a.duration,
            position: a.position.clamp(0., a.duration),
            rate: if a.playing { a.rate as f64 } else { 0. },
        },
        out,
    ))
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Key {
    Play,
    Pause,
    Toggle,
    Previous,
    Next,
    Seek(f64),
}

impl Key {
    fn parse(code: i32, position: f64) -> Option<Self> {
        // Same order as connectCommands in CuradoMedia.m. Stop pauses deck A.
        Some(match code {
            0 => Self::Play,
            1 | 6 => Self::Pause,
            2 => Self::Toggle,
            3 => Self::Previous,
            4 => Self::Next,
            5 if position.is_finite() && position >= 0. => Self::Seek(position),
            _ => return None,
        })
    }
}

static INPUT: OnceLock<mpsc::SyncSender<(u64, Key)>> = OnceLock::new();

extern "C" fn submit(token: u64, code: i32, seconds: f64) -> i32 {
    let Some(key) = Key::parse(code, seconds) else {
        return 0;
    };
    i32::from(
        token != 0
            && INPUT
                .get()
                .is_some_and(|tx| tx.try_send((token, key)).is_ok()),
    )
}

fn dispatch(
    app: &AppState,
    expected: Target,
    key: Key,
    steps: &mpsc::SyncSender<(Target, bool)>,
) -> bool {
    // A rapid play/seek pair can arrive within a single hardware block.
    // Wait briefly for acknowledgement without holding any lock. Never retry a
    // rejected command or allow a new ticket to inherit an old key.
    for attempt in 0..=5 {
        match with_player(app, |frame, out| {
            if frame.target != expected {
                return false;
            }
            let (kind, value) = match key {
                Key::Play => ("play", 0.),
                Key::Pause => ("pause", 0.),
                Key::Toggle => ("toggle", 0.),
                Key::Seek(t) => ("seek", t.min(frame.duration)),
                Key::Next if expected.next => return steps.try_send((expected, true)).is_ok(),
                Key::Previous if expected.previous => {
                    return steps.try_send((expected, false)).is_ok()
                }
                _ => return false,
            };
            out.handle
                .action(Action {
                    slot: 0,
                    kind: kind.into(),
                    value,
                })
                .is_ok()
        }) {
            Read::Ready(sent) => return sent,
            Read::Busy if attempt < 5 => std::thread::sleep(Duration::from_millis(4)),
            _ => return false,
        }
    }
    false
}

/// Keep potentially slow decoding away from pause and seek. One navigation at a time.
fn step(app: &AppState, target: Target, forward: bool) -> Result<(), String> {
    if !matches!(
        with_player(app, |f, _| f.target == target),
        Read::Ready(true)
    ) {
        return Ok(());
    }
    if target.queue.is_some() {
        return playback::edit_queue(
            app,
            target.revision,
            if forward {
                playback::Edit::Next
            } else {
                playback::Edit::Previous
            },
        );
    }
    let _gate = app.decode_gate.lock().unwrap();
    let ids = {
        let db = app.db.lock().unwrap();
        let mut stmt = db
            .connection
            .prepare(
                "SELECT id FROM tracks WHERE NOT EXISTS
                (SELECT 1 FROM settings WHERE key='device-only:'||tracks.id)
             ORDER BY title COLLATE NOCASE,id",
            )
            .map_err(|e| e.to_string())?;
        let items = stmt
            .query_map([], |row| row.get::<_, u64>(0))
            .map_err(|e| e.to_string())?;
        items
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?
    };
    let Some(index) = ids.iter().position(|&id| id == target.id) else {
        return Ok(());
    };
    let next = if forward {
        (index + 1) % ids.len()
    } else {
        (index + ids.len() - 1) % ids.len()
    };
    let clip = app.decode_track(ids[next])?;
    if let Read::Ready(result) = with_player(app, |frame, out| {
        if frame.target == target {
            out.load_with(0, clip, LoadStart::Follow)?;
        }
        Ok::<_, String>(())
    }) {
        result?;
    }
    Ok(())
}

#[derive(Default)]
struct Session {
    last: Option<(Frame, Instant)>,
    token: u64,
    title: CString,
    artist: CString,
}

impl Session {
    fn update(
        &mut self,
        frame: Option<Frame>,
        now: Instant,
        metadata: impl FnOnce(u64) -> (String, String),
    ) -> bool {
        let Some(frame) = frame else {
            return self.last.take().is_some();
        };
        if let Some((old, when)) = self.last {
            if !frame.changed(old, now.duration_since(when).as_secs_f64()) {
                return false;
            }
        } else if frame.rate == 0. {
            // A paused restore must not take the keys from another app.
            return false;
        }
        if self.last.is_none_or(|(old, _)| old.target != frame.target) {
            self.token = self.token.wrapping_add(1).max(1);
            let (title, artist) = metadata(frame.target.id);
            self.title = CString::new(title.replace('\0', " ")).unwrap();
            self.artist = CString::new(artist.replace('\0', " ")).unwrap();
        }
        self.last = Some((frame, now));
        true
    }

    fn publish(&self) {
        let frame = self.last.map(|(f, _)| f);
        let (index, count) = frame.and_then(|f| f.target.queue).unwrap_or_default();
        // SAFETY: the adapter copies both strings synchronously. The callback and
        // the bounded sender it uses have process lifetime. No Rust pointer escapes.
        unsafe {
            curado_media_update(
                submit,
                if frame.is_some() { self.token } else { 0 },
                self.title.as_ptr(),
                self.artist.as_ptr(),
                frame.map_or(0., |f| f.duration),
                frame.map_or(0., |f| f.position),
                frame.map_or(0., |f| f.rate),
                index as u32,
                count as u32,
                i32::from(frame.is_some_and(|f| f.target.previous)),
                i32::from(frame.is_some_and(|f| f.target.next)),
            )
        }
    }
}

pub fn start(app: Arc<AppState>) -> std::io::Result<()> {
    let (tx, rx) = mpsc::sync_channel(8);
    if INPUT.set(tx).is_err() {
        return Ok(());
    }
    let (steps, nav) = mpsc::sync_channel(0);
    let worker = app.clone();
    std::thread::Builder::new()
        .name("curado-media-step".into())
        .spawn(move || {
            while let Ok((target, forward)) = nav.recv() {
                if let Err(error) = step(&worker, target, forward) {
                    let mut q = worker.queue.lock().unwrap();
                    if q.status().revision == target.revision {
                        q.error = Some(error);
                    }
                }
            }
        })?;
    std::thread::Builder::new()
        .name("curado-media".into())
        .spawn(move || {
            let mut session = Session::default();
            while app.running.load(Ordering::Acquire) {
                let frame = match with_player(&app, |f, _| f) {
                    Read::Idle => Some(None),
                    Read::Ready(f) => Some(Some(f)),
                    Read::Busy => None,
                };
                if let Some(frame) = frame {
                    if session.update(frame, Instant::now(), |id| {
                        app.db
                            .lock()
                            .unwrap()
                            .connection
                            .query_row("SELECT title,artist FROM tracks WHERE id=?", [id], |row| {
                                Ok((row.get(0)?, row.get(1)?))
                            })
                            .unwrap_or_else(|_| ("curado".into(), String::new()))
                    }) {
                        session.publish();
                    }
                }
                if let Ok((token, key)) = rx.recv_timeout(Duration::from_millis(100)) {
                    if let Some((frame, _)) = session.last {
                        if token == session.token {
                            dispatch(&app, frame.target, key, &steps);
                        }
                    }
                }
            }
        })?;
    Ok(())
}

pub fn shutdown() {
    // SAFETY: called once from the Tauri main-thread Exit handler.
    unsafe { curado_media_shutdown() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::playback::Edit;

    fn sample() -> Frame {
        Frame {
            target: Target {
                generation: 1,
                ticket: 1,
                id: 2,
                revision: 3,
                queue: Some((0, 2)),
                previous: false,
                next: true,
            },
            duration: 180.,
            position: 0.,
            rate: 1.,
        }
    }

    #[test]
    fn no_takeover_on_restore_and_no_per_tick_publication() {
        let mut session = Session::default();
        let mut frame = sample();
        let start = Instant::now();
        frame.rate = 0.;
        assert!(!session.update(Some(frame), start, |_| unreachable!()));
        frame.rate = 1.;
        assert!(session.update(Some(frame), start, |_| (
            "Sol\0Luna".into(),
            "México".into()
        )));
        assert_eq!(session.title.to_str().unwrap(), "Sol Luna");
        let token = session.token;
        for tick in 1..=600 {
            frame.position = tick as f64 / 10.;
            assert!(!session.update(
                Some(frame),
                start + Duration::from_millis(tick * 100),
                |_| unreachable!()
            ));
        }
        let now = start + Duration::from_secs(61);
        frame.position = 15.;
        assert!(session.update(Some(frame), now, |_| unreachable!()));
        frame.rate = 0.;
        assert!(session.update(Some(frame), now, |_| unreachable!()));
        assert!(!session.update(Some(frame), now, |_| unreachable!()));
        frame.position += 1.;
        assert!(!session.update(
            Some(frame),
            now + Duration::from_millis(100),
            |_| unreachable!()
        ));
        assert!(session.update(
            Some(frame),
            now + Duration::from_millis(300),
            |_| unreachable!()
        ));
        let now = now + Duration::from_secs(1);
        assert_eq!(session.token, token);
        frame.target.ticket += 1;
        assert!(session.update(Some(frame), now, |_| Default::default()));
        assert_ne!(session.token, token);
        assert!(session.update(None, now, |_| unreachable!()));
        assert!(!session.update(None, now, |_| unreachable!()));
    }

    #[test]
    fn rejects_invalid_keys_and_seeks() {
        assert_eq!(Key::parse(0, 0.), Some(Key::Play));
        assert_eq!(Key::parse(1, 0.), Some(Key::Pause));
        assert_eq!(Key::parse(2, 0.), Some(Key::Toggle));
        assert_eq!(Key::parse(3, 0.), Some(Key::Previous));
        assert_eq!(Key::parse(4, 0.), Some(Key::Next));
        assert_eq!(Key::parse(5, 1.25), Some(Key::Seek(1.25)));
        assert_eq!(Key::parse(6, 0.), Some(Key::Pause));
        for position in [-1., f64::NAN, f64::INFINITY] {
            assert!(Key::parse(5, position).is_none());
        }
        assert!(Key::parse(7, 0.).is_none());
    }

    fn target(app: &AppState) -> Target {
        match with_player(app, |frame, _| frame.target) {
            Read::Ready(value) => value,
            _ => panic!("player unavailable"),
        }
    }

    #[test]
    fn native_keys_follow_queue_then_library_and_cannot_reach_mix_or_a_stale_load() {
        let dir = std::env::temp_dir().join(format!(
            "curado-media-{}-{}",
            std::process::id(),
            crate::suite::seed()
        ));
        std::fs::create_dir(&dir).unwrap();
        {
            let files = crate::demo::create(&dir).unwrap();
            let (app, mut renderer) = crate::test_player::open(&dir, 48000);
            let mut block = [0_f32; 512];
            let (tx, rx) = mpsc::sync_channel(1);
            let register = |index: usize, name: &str| {
                let db = app.db.lock().unwrap();
                let id = db.register_reference(&files[index], name, "", 1.).unwrap();
                db.forget(&format!("device-only:{id}")).unwrap();
                id
            };
            let a = register(2, "Alpha");
            let b = register(3, "Bravo");
            let c = register(4, "Charlie");
            app.start_queue(vec![a, c, b], "off".into()).unwrap();
            renderer.render(&mut block, 2);
            playback::tick(&app);
            let first = target(&app);
            assert!(!dispatch(&app, first, Key::Previous, &tx));
            assert!(dispatch(&app, first, Key::Pause, &tx));
            renderer.render(&mut block, 2);
            assert!(dispatch(&app, first, Key::Seek(0.25), &tx));
            renderer.render(&mut block, 2);
            assert_eq!(app.snapshot().unwrap().slots[0].position, 0.25);
            assert!(dispatch(&app, first, Key::Next, &tx));
            let (ticket, forward) = rx.try_recv().unwrap();
            step(&app, ticket, forward).unwrap();
            renderer.render(&mut block, 2);
            playback::tick(&app);
            let second = target(&app);
            assert_eq!(second.id, c);
            assert!(!app.snapshot().unwrap().slots[0].playing);
            assert!(!dispatch(&app, first, Key::Play, &tx));
            assert!(dispatch(&app, second, Key::Toggle, &tx));
            renderer.render(&mut block, 2);
            assert!(app.snapshot().unwrap().slots[0].playing);
            playback::edit_queue(&app, second.revision, Edit::Stop).unwrap();
            assert!(!dispatch(&app, second, Key::Next, &tx));
            step(&app, target(&app), false).unwrap();
            renderer.render(&mut block, 2);
            let third = target(&app);
            assert_eq!(third.id, b);
            assert!(app.snapshot().unwrap().slots[0].playing);
            crate::change_mode(&app, Mode::Mix).unwrap();
            renderer.render(&mut block, 2);
            assert!(!dispatch(&app, third, Key::Toggle, &tx));
            assert!(matches!(with_player(&app, |_, _| ()), Read::Idle));
            crate::change_mode(&app, Mode::Player).unwrap();
            renderer.render(&mut block, 2);
            app.action(Action {
                slot: 0,
                kind: "panic".into(),
                value: 0.,
            })
            .unwrap();
            renderer.render(&mut block, 2);
            assert!(matches!(with_player(&app, |_, _| ()), Read::Idle));
            app.output.lock().unwrap().as_ref().unwrap().handle.fail();
            assert!(matches!(with_player(&app, |_, _| ()), Read::Idle));
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
}
