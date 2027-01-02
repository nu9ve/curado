//! Read-only nuun-media/1 discovery. Only an explicit selection can change curado's library.
//! The WebView never chooses a program, path, profile, hash or RPC method.
use crate::{
    identity,
    library::{self, Database},
    AppState,
};
use nu9ve_ipc::child::{App, Checks, Options, Session, Target};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};

const UNAVAILABLE: &str = "nuun_unavailable";
const STALE: &str = "nuun_changed";
const OFFLINE: &str = "nuun_offline";
const AMBIGUOUS: &str = "nuun_ambiguous";
const INVALID: &str = "nuun_invalid";

fn session(target: Target) -> Session {
    Session::new(
        target,
        Options {
            timeout: Duration::from_secs(15),
            reply_limit: 16 * 1024 * 1024,
            ..Default::default()
        },
        Checks {
            contract: true,
            protocol: Some("nuun-media/1".into()),
            methods: ["projects", "sources", "resolve", "volumes"]
                .map(String::from)
                .into(),
        },
    )
}

pub fn catalog() -> Session {
    session(Target::App(App::new("nuun")))
}

fn read(s: &mut Session, method: &str, params: Value) -> Result<Value, String> {
    s.request(method, Some(params)).map_err(|e| {
        match e.code() {
            "unknown_asset" | "unknown_project" => STALE,
            "engine_rejected" | "incompatible_engine" => INVALID,
            _ => UNAVAILABLE,
        }
        .to_string()
    })
}

fn text<'a>(v: &'a Value, key: &str) -> Result<&'a str, String> {
    v[key]
        .as_str()
        .filter(|s| !s.is_empty() && s.len() <= 1024 && !s.chars().any(char::is_control))
        .ok_or_else(|| INVALID.into())
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Project {
    id: String,
    name: String,
}

pub fn projects(s: &mut Session) -> Result<Vec<Project>, String> {
    let values = read(s, "projects", json!({}))?;
    values
        .as_array()
        .ok_or(INVALID)?
        .iter()
        .map(|p| {
            Ok(Project {
                id: text(p, "project_id")?.into(),
                name: text(p, "project")?.into(),
            })
        })
        .collect()
}

#[derive(Debug, Serialize)]
pub struct Source {
    id: String,
    revision: String,
    name: String,
    online: bool,
    #[serde(skip)]
    digest: String,
    #[serde(skip)]
    bytes: u64,
}

pub fn sources(s: &mut Session, project: &Project) -> Result<Vec<Source>, String> {
    if project.id.is_empty()
        || project.id.len() > 256
        || project.name.is_empty()
        || project.name.len() > 1024
    {
        return Err(INVALID.into());
    }
    let data = read(
        s,
        "sources",
        json!({"project":project.name,"purpose":"edit"}),
    )?;
    if data["project_id"] != project.id || data["project"] != project.name {
        return Err(STALE.into());
    }
    let mut items = Vec::new();
    for key in ["sources", "offline", "removed_from_work"] {
        for row in data[key].as_array().ok_or(INVALID)? {
            if row["kind"] != "file" {
                continue;
            }
            let name = text(row, "name")?;
            if !library::supported(Path::new(name)) || name.contains(['/', '\\']) {
                continue;
            }
            let digest = row["sha256"].as_str().unwrap_or_default();
            let bytes = row["bytes"].as_u64().unwrap_or_default();
            items.push(Source {
                id: text(row, "asset_id")?.into(),
                revision: text(row, "revision")?.into(),
                name: name.into(),
                online: key == "sources"
                    && row["online"] == true
                    && bytes > 0
                    && digest.len() == 64
                    && digest.bytes().all(|b| b.is_ascii_hexdigit()),
                digest: digest.into(),
                bytes,
            });
        }
    }
    Ok(items)
}

/// Check the current revision, the volume and the one file this revision describes.
/// Prefer work over archive among online locations. Sources marked removed from
/// work by nüün are not eligible for automatic archive recovery.
fn locate(
    source: &Source,
    project: &Project,
    evidence: &Value,
    volumes: &Value,
) -> Result<PathBuf, String> {
    let asset = &evidence["asset"];
    if asset["id"] != source.id
        || asset["project_id"] != project.id
        || asset["revision"] != source.revision
        || asset["kind"] != "file"
    {
        return Err(STALE.into());
    }
    let locations = evidence["locations"].as_array().ok_or(INVALID)?;
    let volumes = volumes.as_array().ok_or(INVALID)?;
    for role in ["work", "archive"] {
        let mut matches = locations
            .iter()
            .filter(|loc| loc["online"] == true && loc["role"] == role);
        let Some(loc) = matches.next() else {
            continue;
        };
        if matches.next().is_some() {
            return Err(AMBIGUOUS.into());
        }
        let volume = text(loc, "volume_id")?;
        let mut roots = volumes.iter().filter(|v| v["id"] == volume);
        let root = roots.next().ok_or(OFFLINE)?;
        if roots.next().is_some() || root["role"] != role || root["online"] != true {
            return Err(OFFLINE.into());
        }
        let [file] = loc["files"].as_array().ok_or(INVALID)?.as_slice() else {
            return Err(AMBIGUOUS.into());
        };
        if file["sha256"] != source.digest {
            return Err(STALE.into());
        }
        let path = Path::new(text(file, "local_path")?);
        let root = Path::new(text(root, "root")?);
        if !path.is_absolute()
            || !root.is_absolute()
            || !library::supported(path)
            || !path.starts_with(root)
            || path
                .components()
                .any(|c| matches!(c, std::path::Component::ParentDir))
        {
            return Err(INVALID.into());
        }
        let meta = path.symlink_metadata().map_err(|_| OFFLINE)?;
        let path = path.canonicalize().map_err(|_| OFFLINE)?;
        let root = root.canonicalize().map_err(|_| OFFLINE)?;
        if !meta.is_file() || !path.starts_with(root) || !library::supported(&path) {
            return Err(INVALID.into());
        }
        if meta.len() != source.bytes {
            return Err(STALE.into());
        }
        return Ok(path);
    }
    Err(OFFLINE.into())
}

#[derive(Debug, Serialize)]
pub struct Added {
    id: u64,
    outcome: &'static str,
}

pub fn add(
    app: &AppState,
    s: &mut Session,
    project: Project,
    asset: String,
    revision: String,
) -> Result<Added, String> {
    let rows = sources(s, &project)?;
    let mut matches = rows.iter().filter(|r| r.id == asset);
    let source = matches.next().ok_or(STALE)?;
    if matches.next().is_some() {
        return Err(AMBIGUOUS.into());
    }
    if revision != source.revision {
        return Err(STALE.into());
    }
    if !source.online {
        return Err(OFFLINE.into());
    }
    let evidence = read(s, "resolve", json!({"asset_id":asset}))?;
    let volumes = read(s, "volumes", json!({}))?;
    let path = locate(source, &project, &evidence, &volumes)?;
    register(app, &path, source)
}

// A quick fingerprint can narrow the search. It cannot authorize replacing a missing
// track. Require the full digest saved on an earlier verified import in that case.
fn existing(
    db: &Database,
    identity: &identity::Identity,
) -> Result<Option<(u64, PathBuf)>, String> {
    let mut stmt = db.connection.prepare(
        "SELECT id,path,owned FROM tracks WHERE kind<>'loop' AND file_size=? AND fingerprint=? LIMIT 2",
    ).map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(
            rusqlite::params![identity.size, identity.fingerprint],
            |r| {
                Ok((
                    r.get::<_, u64>(0)?,
                    PathBuf::from(r.get::<_, String>(1)?),
                    r.get::<_, bool>(2)?,
                ))
            },
        )
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    match rows.as_slice() {
        [] => Ok(None),
        [(id, path, false)] => Ok(Some((*id, path.clone()))),
        _ => Err(AMBIGUOUS.into()),
    }
}

fn register(app: &AppState, path: &Path, source: &Source) -> Result<Added, String> {
    // File checks must span the digest read, waiting for a decoder and decoding.
    // Never hold the database or the decode gate while hashing the selection.
    let stamp = path
        .metadata()
        .and_then(|m| m.modified())
        .map_err(|_| OFFLINE)?;
    if identity::sha256(path).map_err(|_| OFFLINE)? != source.digest {
        return Err(STALE.into());
    }
    let identity = identity::identify(path).map_err(|_| OFFLINE)?;
    let unchanged = || {
        path.metadata()
            .is_ok_and(|m| m.len() == source.bytes && m.modified().ok() == Some(stamp))
    };
    let _gate = app.decode_gate.lock().unwrap();
    if !unchanged() {
        return Err(STALE.into());
    }
    let found = existing(&app.db.lock().unwrap(), &identity)?;
    if let Some((id, old)) = &found {
        if old != path {
            let absent = old.try_exists().is_ok_and(|exists| !exists);
            if !absent && identity::sha256(old).map_err(|_| AMBIGUOUS)? != source.digest {
                return Err(AMBIGUOUS.into());
            }
            if !unchanged() {
                return Err(STALE.into());
            }
            let db = app.db.lock().unwrap();
            if existing(&db, &identity)? != found {
                return Err(STALE.into());
            }
            let key = format!("nuun-sha256:{id}");
            if db.id_of_file(path).is_ok() {
                return Err(AMBIGUOUS.into());
            }
            let outcome = if absent {
                if db.setting::<String>(&key).as_ref() != Some(&source.digest) {
                    return Err(AMBIGUOUS.into());
                }
                db.relink(*id, path, &identity)?;
                "relinked"
            } else {
                db.save(&key, &source.digest)?;
                "existing"
            };
            if absent {
                db.forget(&format!("device-only:{id}"))?;
            }
            return Ok(Added { id: *id, outcome });
        }
    }
    let room = app.pcm.available();
    let clip = curado_audio::decode::decode_with_limit(
        path,
        0,
        None,
        room.min(curado_audio::decode::MAX_CLIP_BYTES),
    )
    .map_err(|e| crate::memory::explain(e, room))?;
    if !unchanged() {
        return Err(STALE.into());
    }
    let db = app.db.lock().unwrap();
    if existing(&db, &identity)? != found {
        return Err(STALE.into());
    }
    if let Ok(id) = db.id_of_file(path) {
        if db
            .setting::<String>(&format!("nuun-sha256:{id}"))
            .is_some_and(|digest| digest != source.digest)
        {
            return Err(STALE.into());
        }
        if db
            .known_fingerprint(id)?
            .is_some_and(|p| p != identity.fingerprint)
        {
            return Err(STALE.into());
        }
    }
    let tx = db
        .connection
        .unchecked_transaction()
        .map_err(|e| e.to_string())?;
    let added = db.insert(path, &clip)?;
    let id = db.id_of_file(path)?;
    db.set_identity(id, &identity)?;
    db.save(&format!("nuun-sha256:{id}"), &source.digest)?;
    tx.commit().map_err(|e| e.to_string())?;
    Ok(Added {
        id,
        outcome: if added { "added" } else { "existing" },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp() -> PathBuf {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "curado-nuun-{}-{}-{}",
            NEXT.fetch_add(1, Ordering::Relaxed),
            std::process::id(),
            crate::suite::seed()
        ));
        fs::create_dir(&root).unwrap();
        root.canonicalize().unwrap()
    }

    #[test]
    fn absent_service_does_not_start_a_program() {
        let mut app = App::new("nuun").without_live();
        app.installed = None;
        assert_eq!(
            projects(&mut session(Target::App(app))).unwrap_err(),
            UNAVAILABLE
        );
    }

    #[test]
    fn only_one_verified_file_on_the_right_online_volume_is_eligible() {
        let root = temp();
        let path = root.join("audio.wav");
        fs::write(&path, b"1234").unwrap();
        let p = Project {
            id: "p".into(),
            name: "demo".into(),
        };
        let src = Source {
            id: "a".into(),
            revision: "r1".into(),
            name: "audio.wav".into(),
            online: true,
            bytes: 4,
            digest: identity::sha256(&path).unwrap(),
        };
        let mut v = json!([{"id":"v","role":"work","online":true,"root":root}]);
        let loc = json!({"role":"work","online":true,"volume_id":"v","files":[{"local_path":path,"sha256":src.digest}]});
        let mut e = json!({"asset":{"kind":"file","project_id":"p","id":"a","revision":"r1"},"locations":[loc]});
        assert_eq!(locate(&src, &p, &e, &v).unwrap(), path);
        e["asset"]["revision"] = json!("r2");
        assert_eq!(locate(&src, &p, &e, &v).unwrap_err(), STALE);
        e["asset"]["revision"] = json!("r1");
        e["locations"] = json!([loc, loc]);
        assert_eq!(locate(&src, &p, &e, &v).unwrap_err(), AMBIGUOUS);
        e["locations"] = json!([loc]);
        v[0]["online"] = json!(false);
        assert_eq!(locate(&src, &p, &e, &v).unwrap_err(), OFFLINE);
        v[0]["online"] = json!(true);
        v[0]["root"] = json!(root.join("other"));
        assert_eq!(locate(&src, &p, &e, &v).unwrap_err(), INVALID);
        v[0]["root"] = json!(root);
        fs::write(&path, b"12345").unwrap();
        assert_eq!(locate(&src, &p, &e, &v).unwrap_err(), STALE);
        fs::remove_file(path).unwrap();
        assert_eq!(locate(&src, &p, &e, &v).unwrap_err(), OFFLINE);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn moved_verified_source_keeps_id_and_loops_while_unproven_matches_stop() {
        let root = temp();
        {
            let (app, _renderer) = crate::test_player::open(&root, 48000);
            let files = crate::demo::create(&root).unwrap();
            let path = &files[2];
            let src = Source {
                id: "a".into(),
                revision: "r1".into(),
                name: "audio.wav".into(),
                online: true,
                bytes: path.metadata().unwrap().len(),
                digest: identity::sha256(path).unwrap(),
            };
            let changed = root.join("changed.wav");
            let mut bytes = fs::read(path).unwrap();
            bytes[90] ^= 1;
            fs::write(&changed, bytes).unwrap();
            assert_eq!(register(&app, &changed, &src).unwrap_err(), STALE);
            assert!(app.db.lock().unwrap().library().unwrap().tracks.is_empty());
            let first = register(&app, path, &src).unwrap();
            assert_eq!(first.outcome, "added");
            let id = first.id;
            let piece = app.db.lock().unwrap().save_loop(id, 0., 0.5).unwrap();
            let moved = root.join("moved.wav");
            fs::copy(path, &moved).unwrap();
            assert_eq!(register(&app, &moved, &src).unwrap().outcome, "existing");
            assert_eq!(app.db.lock().unwrap().path(id).unwrap(), *path);
            fs::remove_file(path).unwrap();
            let key = format!("nuun-sha256:{id}");
            app.db.lock().unwrap().forget(&key).unwrap();
            assert_eq!(register(&app, &moved, &src).unwrap_err(), AMBIGUOUS);
            app.db.lock().unwrap().save(&key, &src.digest).unwrap();
            let next = register(&app, &moved, &src).unwrap();
            assert_eq!(next.id, id);
            assert_eq!(next.outcome, "relinked");
            assert_eq!(app.db.lock().unwrap().path(piece).unwrap(), moved);
            assert_eq!(identity::sha256(&moved).unwrap(), src.digest);
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    #[ignore = "Requires the verified installed nüün engine, uses a private empty catalog"]
    fn installed_nuun_with_empty_catalog() {
        let dir = temp();
        let mut engine = App::new("nuun").without_live();
        engine.args = vec!["--state-dir".into(), dir.join("state").into_os_string()];
        engine
            .env
            .push(("HOME".into(), dir.clone().into_os_string()));
        fs::create_dir(dir.join("state")).unwrap();
        let mut client = session(Target::App(engine));
        assert!(projects(&mut client).unwrap().is_empty());
        drop(client);
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    #[ignore = "Requires an isolated nüün fixture engine and a temporary intro project with one WAV"]
    fn real_catalog_in_temporary_folders() {
        use nu9ve_ipc::child::Spawn;
        let engine = PathBuf::from(std::env::var_os("NUUN_FIXTURE_ENGINE").unwrap());
        let folder = PathBuf::from(std::env::var_os("CURADO_NUUN_FIXTURE").unwrap())
            .canonicalize()
            .unwrap();
        assert!(
            folder.starts_with(std::env::temp_dir().canonicalize().unwrap())
                || folder.starts_with(Path::new("/private/tmp"))
        );
        let command = Spawn::serve(
            engine,
            ["--state-dir".into(), folder.join("state").into_os_string()],
        )
        .env("HOME", folder);
        let mut client = session(Target::Command(command));
        let p = projects(&mut client)
            .unwrap()
            .into_iter()
            .find(|p| p.name == "intro")
            .unwrap();
        let rows = sources(&mut client, &p).unwrap();
        assert_eq!(rows.len(), 1);
        let source = &rows[0];
        assert!(source.online);
        let root = temp();
        {
            let (app, _renderer) = crate::test_player::open(&root, 48000);
            assert_eq!(
                add(
                    &app,
                    &mut client,
                    p.clone(),
                    source.id.clone(),
                    "old".into()
                )
                .unwrap_err(),
                STALE
            );
            let load = || (p.clone(), source.id.clone(), source.revision.clone());
            for expected in ["added", "existing"] {
                let (project, id, revision) = load();
                let added = add(&app, &mut client, project, id, revision).unwrap();
                assert_eq!(added.outcome, expected);
                assert_eq!(app.decode_track(added.id).unwrap().sample_rate, 44100);
            }
            assert_eq!(app.db.lock().unwrap().library().unwrap().tracks.len(), 1);
        }
        fs::remove_dir_all(root).unwrap();
    }
}
