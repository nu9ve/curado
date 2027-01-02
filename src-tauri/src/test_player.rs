//! Offline player fixture shared by restart and native control tests.
use crate::{notify, resume::Store, session::Mode, AppState, Database, Output};
use curado_audio::{Control, Renderer};
use std::{
    path::Path,
    sync::{Arc, Mutex},
};
struct Silent;
impl notify::Adapter for Silent {
    fn permission(&self) -> notify::Permission {
        unreachable!()
    }
    fn request(&self) -> notify::Permission {
        unreachable!()
    }
    fn deliver(&self, _: &notify::Plan) -> Result<(), notify::Fault> {
        unreachable!()
    }
}

// Real SQLite, real decoder and renderer. No system stream, WebView or external service.
pub fn open(dir: &Path, rate: u32) -> (AppState, Renderer) {
    let db = Database::open(&dir.join("library.sqlite")).unwrap();
    let (output, renderer) = Output::offline(rate, None).unwrap();
    let mode: Mode = db.setting("mode").unwrap_or_default();
    output
        .handle
        .control(0, Control::SetMode(mode == Mode::Mix))
        .unwrap();
    (
        AppState {
            resume: Mutex::new(Store::read(&db)),
            db: Mutex::new(db),
            output: Mutex::new(Some(output)),
            input: Default::default(),
            midi: Mutex::new(crate::midi::Midi::new(vec![], None, false)),
            data_dir: dir.into(),
            cache_dir: dir.into(),
            mode: Mutex::new(mode),
            running: true.into(),
            updates: crate::updates::Updates::silent(),
            updates_item: Default::default(),
            agent: Arc::new(crate::agent::Offer::new(
                None,
                None,
                Box::new(|_| {}),
                Box::new(|_| {}),
            )),
            notifier: notify::Notifier::new(
                Default::default(),
                Arc::new(Silent),
                Box::new(|| false),
            ),
            resume_notice: Default::default(),
            recovered: None,
            audio_error: Default::default(),
            decode_gate: Default::default(),
            tracking: Default::default(),
            queue: Default::default(),
            theme: Default::default(),
            tempo_ranges: Default::default(),
            annotations: Default::default(),
            persistence_error: Default::default(),
            generation: Default::default(),
            pcm: Default::default(),
            devices: Default::default(),
            stems: Default::default(),
            actions: Default::default(),
            load_requests: Default::default(),
        },
        renderer,
    )
}

/// Known clock and two live decks for controller tests. No MIDI ports or agent.
pub fn mixing(test: impl FnOnce(&AppState, &mut Renderer)) {
    let dir = std::env::temp_dir().join(format!(
        "curado-controls-{}-{}",
        std::process::id(),
        crate::suite::seed()
    ));
    std::fs::create_dir(&dir).unwrap();
    {
        let (app, mut renderer) = open(&dir, 48000);
        crate::change_mode(&app, Mode::Mix).unwrap();
        for slot in 0..2 {
            let clip = curado_audio::decode::Clip {
                stems: None,
                id: slot as u64 + 1,
                cues: Default::default(),
                samples: vec![[0.04, -0.04]; 288000],
                sample_rate: 48000,
                waveform: vec![],
                title: None,
                artist: None,
                music: curado_audio::music::MusicAnalysis {
                    bpm: Some(120.),
                    manual: true,
                    ..Default::default()
                },
                loudness: None,
                beats: None,
            };
            app.output
                .lock()
                .unwrap()
                .as_mut()
                .unwrap()
                .load(slot, Arc::new(clip), true)
                .unwrap();
        }
        renderer.render(&mut [0_f32; 1024], 2);
        test(&app, &mut renderer);
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn decode_estimates_once_and_keeps_existing_grids_and_tempo_maps() {
    use curado_audio::music::MusicAnalysis;
    let dir = std::env::temp_dir().join(format!(
        "curado-grid-{}-{}",
        std::process::id(),
        crate::suite::seed()
    ));
    std::fs::create_dir(&dir).unwrap();
    let files = crate::demo::create(&dir).unwrap();
    let id;
    {
        let (app, _renderer) = open(&dir, 48000);
        id = app
            .db
            .lock()
            .unwrap()
            .register_reference(&files[0], "test", "", 32.)
            .unwrap();
        let clip = app.decode_track(id).unwrap();
        assert!((clip.music.bpm.unwrap() - 120.).abs() < 0.1);
        let db = app.db.lock().unwrap();
        let saved = db.music(id).unwrap();
        assert_eq!(saved.bpm, clip.music.bpm);
        assert!(saved.is_current() && !saved.manual && !saved.imported);
        db.save(&format!("beats:{id}"), &[0.125, 0.625, 1.126])
            .unwrap();
    }
    {
        let (app, _renderer) = open(&dir, 48000);
        for (manual, imported) in [(false, false), (true, false), (false, true)] {
            let grid = MusicAnalysis {
                version: if manual || imported {
                    1
                } else {
                    curado_audio::music::ANALYSIS_VERSION
                },
                first_sound: 0.125,
                beat_offset: 0.125,
                downbeat: 1.125,
                bpm: Some(60.),
                manual,
                imported,
                ..Default::default()
            };
            app.db
                .lock()
                .unwrap()
                .save(&format!("music:{id}"), &grid)
                .unwrap();
            let clip = app.decode_track(id).unwrap();
            assert_eq!(clip.music, grid);
            assert_eq!(clip.beats.as_deref().unwrap(), &[0.125, 0.625, 1.126]);
            assert_eq!(app.db.lock().unwrap().music(id), Some(grid));
        }
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn suite_playlist_actions_drive_the_player_without_reordering_the_library() {
    use crate::{library::LibraryEdit, suite};
    let dir = std::env::temp_dir().join(format!(
        "curado-suite-{}-{}",
        std::process::id(),
        suite::seed()
    ));
    std::fs::create_dir(&dir).unwrap();
    {
        let files = crate::demo::create(&dir).unwrap();
        let (app, mut renderer) = open(&dir, 48000);
        let (playlist, ids) = {
            let db = app.db.lock().unwrap();
            db.edit(LibraryEdit::CreatePlaylist { name: "Set".into() })
                .unwrap();
            let playlist = db.playlist_names().unwrap()[0].0;
            let mut ids = vec![];
            for file in &files[2..5] {
                let track = db.register_reference(file, "test", "", 1.).unwrap();
                db.edit(LibraryEdit::AddToPlaylist { playlist, track })
                    .unwrap();
                ids.push(track);
            }
            (playlist, ids)
        };
        let mut send = |action, name| {
            let suite::Route::Suite(request) = suite::route("suite", action, Some(name)) else {
                panic!()
            };
            app.suite(request);
            renderer.render(&mut [0_f32; 512], 2);
            let queue = app.queue.lock().unwrap();
            assert!(queue.enabled);
            assert_eq!(queue.repeat, "all");
            assert_eq!(queue.error.is_some(), name == "absent");
            queue.ids.clone()
        };
        assert_eq!(send(suite::PLAY, " set "), ids);
        let mut shuffled = send(suite::SHUFFLE, "Set");
        assert_eq!(send(suite::PLAY, "absent"), shuffled);
        shuffled.sort_unstable();
        assert_eq!(shuffled, ids);
        assert_eq!(
            app.db.lock().unwrap().playlist_tracks(playlist).unwrap(),
            ids
        );
    }
    std::fs::remove_dir_all(dir).unwrap();
}
