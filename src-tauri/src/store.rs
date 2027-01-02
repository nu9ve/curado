//! Opening the library when its file or the disk fails, and the daily copies it is restored from.
//! A damaged file is moved aside whole, never deleted or rewritten: it may hold what a copy lacks.
use crate::library::{Database, SCHEMA};
use rusqlite::{Connection, ErrorCode};
use serde::Serialize;
use std::path::{Path, PathBuf};

pub const FILE: &str = "curado.sqlite";
const COPIES: &str = "backups";
/// One per day used. Older ones go when a new one is complete.
const KEEP: usize = 3;

/// What the interface tells the person after a damaged library was set aside.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Recovered {
    /// The day of the copy now in use. Without one, the library starts empty.
    pub copy: Option<String>,
    /// The folder, next to the library, with the damaged files.
    pub kept: String,
}

/// Opens the library. Damage is recovered from; anything else (a newer schema, no permission, no
/// space) is an error and leaves every file as it was.
pub fn open(dir: &Path) -> Result<(Database, Option<Recovered>), String> {
    recover(dir).map_err(|error| {
        // SQLite needs room for its journal even to read: on a full disk it cannot open the file.
        let space = ["unable to open", "is full", "disk I/O", "No space left"];
        if space.iter().any(|sign| error.contains(sign)) {
            format!("Libera espacio en el disco y vuelve a abrir curado. / Free some disk space and open curado again. ({error})")
        } else {
            error
        }
    })
}

fn recover(dir: &Path) -> Result<(Database, Option<Recovered>), String> {
    let path = dir.join(FILE);
    let copies = copies(dir);
    // SQLite takes an emptied file for a new library. With copies at hand, it was not one.
    let emptied = !copies.is_empty() && path.metadata().is_ok_and(|m| m.is_file() && m.len() == 0);
    if !emptied && !damaged(&path) {
        before_migration(dir, &path)?;
        return Ok((Database::open(&path)?, None));
    }
    let copy = copies.into_iter().find(|copy| !damaged(copy));
    let fresh = dir.join(format!("{FILE}.restoring"));
    if let Some(copy) = &copy {
        // Written in full before the damaged file moves: with no space, nothing changes.
        std::fs::copy(copy, &fresh).map_err(|e| {
            let _ = std::fs::remove_file(&fresh);
            format!("No se pudo restaurar el respaldo: {e}")
        })?;
    }
    let kept = set_aside(dir)?;
    if copy.is_some() {
        std::fs::rename(&fresh, &path).map_err(|e| e.to_string())?;
    }
    let recovered = Recovered {
        copy: copy.as_deref().and_then(day),
        kept,
    };
    Ok((Database::open(&path)?, Some(recovered)))
}

/// Only what SQLite itself reports as damage. A busy or unreadable file is not.
fn damaged(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    let check = || -> rusqlite::Result<String> {
        Connection::open(path)?.query_row("PRAGMA quick_check(1)", [], |r| r.get(0))
    };
    match check() {
        Ok(answer) => answer != "ok",
        Err(error) => matches!(
            error.sqlite_error_code(),
            Some(ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase)
        ),
    }
}

/// The library with its journal: without it, the latest changes would be missing.
fn set_aside(dir: &Path) -> Result<String, String> {
    let stamp: String = nu9ve_progress::now_utc()
        .chars()
        .filter(char::is_ascii_digit)
        .take(14)
        .collect();
    let (name, folder) = (0..100)
        .map(|n| match n {
            0 => format!("damaged-{stamp}"),
            n => format!("damaged-{stamp}-{n}"),
        })
        .map(|name| (name.clone(), dir.join(name)))
        .find(|(_, folder)| !folder.exists())
        .ok_or("No se pudo apartar la biblioteca dañada")?;
    std::fs::create_dir(&folder).map_err(|e| e.to_string())?;
    for suffix in ["", "-wal", "-shm"] {
        let name = format!("{FILE}{suffix}");
        let from = dir.join(&name);
        if from.exists() {
            std::fs::rename(&from, folder.join(&name)).map_err(|e| e.to_string())?;
        }
    }
    Ok(name)
}

fn copies(dir: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(dir.join(COPIES))
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| day(path).is_some())
        .collect();
    found.sort();
    found.reverse();
    found
}

/// `curado-2027-01-02.sqlite` is the copy of that day. Nothing else in the folder is a daily copy.
fn day(path: &Path) -> Option<String> {
    let name = path.file_name()?.to_str()?;
    let day = name.strip_prefix("curado-")?.strip_suffix(".sqlite")?;
    let shape = day.len() == 10
        && day.bytes().enumerate().all(|(i, b)| match i {
            4 | 7 => b == b'-',
            _ => b.is_ascii_digit(),
        });
    shape.then(|| day.to_string())
}

/// A complete, compact copy. `VACUUM INTO` reads one moment of the library while curado keeps using it.
fn write_copy(source: &Connection, to: &Path) -> Result<(), String> {
    let partial = to.with_extension("partial");
    let _ = std::fs::remove_file(&partial);
    let written = source
        .execute("VACUUM INTO ?", [partial.to_string_lossy()])
        .map_err(|e| e.to_string())
        .and_then(|_| std::fs::rename(&partial, to).map_err(|e| e.to_string()));
    if written.is_err() {
        let _ = std::fs::remove_file(&partial);
    }
    written
}

/// Migrations run in transactions. This also keeps the older library readable by the older curado.
fn before_migration(dir: &Path, path: &Path) -> Result<(), String> {
    if !path.is_file() {
        return Ok(());
    }
    let source = Connection::open(path).map_err(|e| e.to_string())?;
    let version: u32 = source
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    if !(1..SCHEMA).contains(&version) {
        return Ok(());
    }
    let folder = dir.join(COPIES);
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let to = folder.join(format!("before-v{SCHEMA}-from-v{version}.sqlite"));
    if to.exists() {
        return Ok(());
    }
    write_copy(&source, &to)
        .map_err(|e| format!("No se pudo respaldar la biblioteca antes de actualizarla: {e}"))
}

/// Today's copy, if the library has tracks and there is none yet. Returns whether it wrote one.
pub fn back_up(dir: &Path, now_utc: &str) -> Result<bool, String> {
    let folder = dir.join(COPIES);
    let to = folder.join(format!("curado-{}.sqlite", now_utc.get(..10).unwrap_or("")));
    if day(&to).is_none() || to.exists() {
        return Ok(false);
    }
    let source = Connection::open(dir.join(FILE)).map_err(|e| e.to_string())?;
    let tracks: u64 = source
        .query_row("SELECT COUNT(*) FROM tracks", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    if tracks == 0 {
        return Ok(false);
    }
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    write_copy(&source, &to)?;
    for old in copies(dir).into_iter().skip(KEEP) {
        let _ = std::fs::remove_file(old);
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::raw::c_int;

    /// Windows deletes no folder with a library open in it: each test closes its own first.
    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "curado-store-{name}-{}-{}",
            std::process::id(),
            crate::suite::seed()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }
    fn add(db: &Database, id: u64) {
        db.connection
            .execute(
                "INSERT INTO tracks(id,path,title,artist,duration,sample_rate,peaks) VALUES(?1,'/m/'||?1,'Title','',1,48000,'[]')",
                [id],
            )
            .unwrap();
        db.save(&format!("cues:{id}"), &[0.5, 1.5]).unwrap();
    }
    fn tracks(db: &Database) -> usize {
        db.library().unwrap().tracks.len()
    }
    /// Overwrites the middle of the file, as a failing disk would, keeping its header.
    fn spoil(path: &Path) {
        let mut bytes = std::fs::read(path).unwrap();
        let end = bytes.len();
        bytes[4096..end].fill(0xa5);
        std::fs::write(path, bytes).unwrap();
    }

    #[test]
    fn a_damaged_library_returns_from_the_latest_sound_copy_and_is_kept_whole() {
        let dir = folder("damaged");
        {
            let (db, recovered) = open(&dir).unwrap();
            assert!(recovered.is_none());
            assert!(!back_up(&dir, "2027-01-01T10:00:00Z").unwrap(), "empty");
            add(&db, 1);
            assert!(back_up(&dir, "2027-01-02T10:00:00Z").unwrap());
            assert!(!back_up(&dir, "2027-01-02T23:00:00Z").unwrap(), "one a day");
            add(&db, 2);
            assert!(back_up(&dir, "2027-01-03T10:00:00Z").unwrap());
            add(&db, 3);
        }
        spoil(&dir.join("backups/curado-2027-01-03.sqlite"));
        spoil(&dir.join(FILE));
        let spoiled = std::fs::read(dir.join(FILE)).unwrap();
        let (db, recovered) = open(&dir).unwrap();
        let recovered = recovered.unwrap();
        assert_eq!(recovered.copy.as_deref(), Some("2027-01-02"));
        assert_eq!(tracks(&db), 1);
        assert_eq!(db.saved_cues(1).0[..2], [0.5, 1.5]);
        assert_eq!(
            std::fs::read(dir.join(&recovered.kept).join(FILE)).unwrap(),
            spoiled
        );
        // The restored library works and is not recovered again.
        add(&db, 2);
        drop(db);
        let (db, again) = open(&dir).unwrap();
        assert!(again.is_none());
        assert_eq!(tracks(&db), 2);
        drop(db);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn without_a_copy_damage_or_another_file_starts_an_empty_library() {
        for (name, bytes) in [
            (
                "text",
                b"not a database, whatever its name says".repeat(200),
            ),
            ("noise", vec![0x5a; 20000]),
        ] {
            let dir = folder(name);
            std::fs::write(dir.join(FILE), &bytes).unwrap();
            let (db, recovered) = open(&dir).unwrap();
            let recovered = recovered.unwrap();
            assert_eq!((recovered.copy, tracks(&db)), (None, 0));
            assert_eq!(
                std::fs::read(dir.join(recovered.kept).join(FILE)).unwrap(),
                bytes
            );
            drop(db);
            std::fs::remove_dir_all(dir).unwrap();
        }
    }
    #[test]
    fn an_emptied_file_is_damage_only_when_there_are_copies() {
        let dir = folder("emptied");
        std::fs::write(dir.join(FILE), b"").unwrap();
        {
            let (db, recovered) = open(&dir).unwrap();
            assert!(recovered.is_none());
            add(&db, 1);
            back_up(&dir, "2027-01-02T10:00:00Z").unwrap();
        }
        for suffix in ["-wal", "-shm"] {
            let _ = std::fs::remove_file(dir.join(format!("{FILE}{suffix}")));
        }
        std::fs::write(dir.join(FILE), b"").unwrap();
        let (db, recovered) = open(&dir).unwrap();
        assert!(recovered.is_some());
        assert_eq!(tracks(&db), 1);
        drop(db);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn a_newer_library_is_refused_without_touching_it() {
        let dir = folder("newer");
        let path = dir.join(FILE);
        Connection::open(&path)
            .unwrap()
            .execute_batch("CREATE TABLE future(a); PRAGMA user_version=99;")
            .unwrap();
        let before = std::fs::read(&path).unwrap();
        assert!(open(&dir).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), before);
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn a_migration_leaves_a_copy_of_the_earlier_library() {
        let dir = folder("migration");
        Connection::open(dir.join(FILE)).unwrap().execute_batch("CREATE TABLE tracks(id INTEGER PRIMARY KEY,path TEXT NOT NULL UNIQUE,title TEXT NOT NULL,artist TEXT NOT NULL,duration REAL NOT NULL,sample_rate INTEGER NOT NULL,peaks TEXT NOT NULL,favorite INTEGER NOT NULL DEFAULT 0);
            CREATE TABLE playlists(id INTEGER PRIMARY KEY,name TEXT NOT NULL);
            CREATE TABLE playlist_tracks(playlist INTEGER REFERENCES playlists(id) ON DELETE CASCADE,track INTEGER REFERENCES tracks(id) ON DELETE CASCADE,position INTEGER NOT NULL,PRIMARY KEY(playlist,track));
            INSERT INTO tracks VALUES(7,'a.wav','A','B',30,48000,'[]',1); PRAGMA user_version=1;").unwrap();
        let (db, recovered) = open(&dir).unwrap();
        assert!(recovered.is_none());
        assert_eq!(tracks(&db), 1);
        let copy = Connection::open(dir.join("backups/before-v4-from-v1.sqlite")).unwrap();
        let (version, id): (u32, u64) = (
            copy.query_row("PRAGMA user_version", [], |r| r.get(0))
                .unwrap(),
            copy.query_row("SELECT id FROM tracks", [], |r| r.get(0))
                .unwrap(),
        );
        assert_eq!((version, id), (1, 7));
        drop((db, copy));
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn old_copies_go_and_other_files_in_the_folder_stay() {
        let dir = folder("rotation");
        let (db, _) = open(&dir).unwrap();
        add(&db, 1);
        std::fs::create_dir_all(dir.join(COPIES)).unwrap();
        for other in ["curado-mine.sqlite", "before-v4-from-v3.sqlite"] {
            std::fs::write(dir.join(COPIES).join(other), b"x").unwrap();
        }
        for date in ["2026-12-30", "2026-12-31", "2027-01-01", "2027-01-02"] {
            assert!(back_up(&dir, &format!("{date}T00:00:00Z")).unwrap());
        }
        let days: Vec<_> = copies(&dir).iter().filter_map(|c| day(c)).collect();
        assert_eq!(days, ["2027-01-02", "2027-01-01", "2026-12-31"]);
        assert_eq!(std::fs::read_dir(dir.join(COPIES)).unwrap().count(), 5);
        assert!(!back_up(&dir, "garbage").unwrap());
        drop(db);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn with_no_space_edits_fail_whole_and_the_library_still_opens() {
        let dir = folder("full");
        let (db, _) = open(&dir).unwrap();
        add(&db, 1);
        let pages: c_int = db
            .connection
            .query_row("PRAGMA page_count", [], |r| r.get(0))
            .unwrap();
        db.connection
            .query_row(&format!("PRAGMA max_page_count={pages}"), [], |_| Ok(()))
            .unwrap();
        let error = db.save("large", &vec![1.5; 20000]).unwrap_err();
        assert!(error.contains("full"), "{error}");
        assert_eq!(db.setting::<Vec<f64>>("large"), None);
        assert_eq!(tracks(&db), 1);
        db.connection
            .query_row("PRAGMA max_page_count=1000000", [], |_| Ok(()))
            .unwrap();
        db.save("large", &vec![1.5; 20000]).unwrap();
        db.connection
            .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
            .unwrap();
        // Reopening a current library writes nothing, so a full disk cannot stop curado from opening.
        let (again, recovered) = open(&dir).unwrap();
        assert!(recovered.is_none());
        let journal = dir.join(format!("{FILE}-wal")).metadata().unwrap().len();
        assert_eq!(journal, 0);
        drop((db, again));
        std::fs::remove_dir_all(dir).unwrap();
    }
    /// A real full volume, when one is given: `CURADO_SMALL_VOLUME=/Volumes/X cargo test … -- --ignored`.
    #[test]
    #[ignore]
    fn a_full_volume_keeps_the_library_and_its_copies() {
        let root = PathBuf::from(std::env::var("CURADO_SMALL_VOLUME").unwrap());
        let dir = root.join("curado-data");
        std::fs::create_dir_all(&dir).unwrap();
        let (db, _) = open(&dir).unwrap();
        for id in 1..=200 {
            add(&db, id);
        }
        assert!(back_up(&dir, "2027-01-01T00:00:00Z").unwrap());
        // Fill what is left, to the last block, with the library in use.
        let mut filler = std::fs::File::create(root.join("filler")).unwrap();
        for size in [65536, 4096, 512, 1] {
            while std::io::Write::write_all(&mut filler, &vec![7; size]).is_ok() {}
        }
        let _ = filler.sync_all();
        assert_eq!(tracks(&db), 200);
        assert!(back_up(&dir, "2027-01-02T00:00:00Z").is_err());
        assert_eq!(copies(&dir).len(), 1, "the earlier copy stays");
        // Larger than the journal already on disk, whose space SQLite reuses.
        assert!(db.save("large", &vec![1.5; 1_800_000]).is_err());
        assert_eq!(tracks(&db), 200);
        drop(db);
        // Closing removed the journal and there is no room for another: it says so and nothing moves.
        while std::io::Write::write_all(&mut filler, &[7; 512]).is_ok() {}
        let before = std::fs::read(dir.join(FILE)).unwrap();
        let error = open(&dir).err().expect("no room for the journal");
        println!("{error}");
        assert!(error.contains("Libera espacio"));
        assert_eq!(std::fs::read(dir.join(FILE)).unwrap(), before);
        // With room again it opens as it was, and damage comes back from the copy.
        drop(filler);
        std::fs::remove_file(root.join("filler")).unwrap();
        {
            let (db, recovered) = open(&dir).unwrap();
            assert!(recovered.is_none());
            assert_eq!(tracks(&db), 200);
        }
        spoil(&dir.join(FILE));
        let (db, recovered) = open(&dir).unwrap();
        assert_eq!(recovered.unwrap().copy.as_deref(), Some("2027-01-01"));
        assert_eq!(tracks(&db), 200);
    }
    fn contents(c: &Connection) -> Vec<String> {
        let mut rows = Vec::new();
        for table in [
            "tracks",
            "playlists",
            "playlist_tracks",
            "settings",
            "tags",
            "collections",
        ] {
            let mut stmt = c.prepare(&format!("SELECT * FROM {table}")).unwrap();
            let columns = stmt.column_count();
            let mut found = stmt.query([]).unwrap();
            while let Some(row) = found.next().unwrap() {
                let cells: Vec<_> = (0..columns)
                    .map(|i| format!("{:?}", row.get_ref(i).unwrap()))
                    .collect();
                rows.push(format!("{table}: {}", cells.join("|")));
            }
        }
        rows.sort();
        rows
    }
    /// A folder with a copy of a real library, journal included:
    /// `CURADO_TEST_DATA=/copy cargo test -p curado --lib a_real_library -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn a_real_library_opens_backs_up_and_returns_row_for_row() {
        let dir = PathBuf::from(std::env::var("CURADO_TEST_DATA").unwrap());
        let before = contents(&Connection::open(dir.join(FILE)).unwrap());
        let started = std::time::Instant::now();
        let (db, recovered) = open(&dir).unwrap();
        println!("{} rows, opened in {:?}", before.len(), started.elapsed());
        assert!(recovered.is_none());
        assert_eq!(contents(&db.connection), before);
        let started = std::time::Instant::now();
        assert!(back_up(&dir, "2027-01-02T00:00:00Z").unwrap());
        println!("backed up in {:?}", started.elapsed());
        drop(db);
        spoil(&dir.join(FILE));
        let (db, recovered) = open(&dir).unwrap();
        assert!(recovered.unwrap().copy.is_some());
        assert_eq!(contents(&db.connection), before);
    }
}
