//! A user-selected XML supplies metadata for existing tracks only. Never open a
//! Location from the document. A matching registered local path is the authority.
use crate::{
    annotations::Annotations,
    devices::{CueInfo, CueStyle, DeviceRecord, MemoryCue},
    library::Database,
    rekordbox,
};
use curado_audio::{
    annotations::{CUE_AT_START, HOT_CUES},
    music::{MusicAnalysis, ANALYSIS_VERSION},
};
use quick_xml::{
    events::{BytesStart, Event},
    Reader, XmlVersion,
};
use serde::Serialize;
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    io::Read,
    path::{Path, PathBuf},
};

const BAD: &str = "XML de rekordbox no válido o incompatible.";
const LIMIT: usize = 32 * 1024 * 1024;
type Attrs = BTreeMap<String, String>;

#[derive(Default)]
struct Entry {
    path: Option<PathBuf>,
    size: Option<u64>,
    key: Option<String>,
    grid: Option<(f64, f64, u8)>,
    tempos: usize,
    marks: Vec<(i32, MemoryCue)>,
}
#[derive(Default)]
pub struct Document {
    tracks: BTreeMap<u64, Entry>,
    lists: Vec<(String, Vec<u64>)>,
    skipped: usize,
}
#[derive(Default, Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub tracks: usize,
    pub matched: usize,
    pub cues: usize,
    pub grids: usize,
    pub playlists: usize,
    pub skipped: usize,
}

fn attrs(tag: &BytesStart<'_>) -> Result<Attrs, String> {
    let mut attrs = Attrs::new();
    for attr in tag.attributes() {
        let attr = attr.map_err(|_| BAD)?;
        if attrs.len() >= 80 || attr.value.len() > 16384 {
            return Err(BAD.into());
        }
        let key = attr.key.as_ref().to_string();
        let value = attr
            .normalized_value(XmlVersion::Explicit1_0)
            .map_err(|_| BAD)?;
        attrs.insert(key, value.into_owned());
    }
    Ok(attrs)
}
fn number<T: std::str::FromStr>(a: &Attrs, key: &str) -> Option<T> {
    a.get(key)?.parse().ok()
}
fn local(value: &str) -> Option<PathBuf> {
    let url = tauri::Url::parse(value).ok()?;
    if url.scheme() != "file"
        || url.host_str().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return None;
    }
    let path = url.to_file_path().ok()?;
    let text = path.to_str()?;
    if !path.is_absolute()
        || text.starts_with("//")
        || text.starts_with(r"\\")
        || text.chars().any(char::is_control)
    {
        return None;
    }
    Some(path)
}

fn mark(a: &Attrs) -> Option<(i32, MemoryCue)> {
    let num = number::<i32>(a, "Num")?;
    let start = number::<f64>(a, "Start")?;
    if !(-1..HOT_CUES as i32).contains(&num) || !start.is_finite() || start < 0. {
        return None;
    }
    let end = match number::<u8>(a, "Type")? {
        0 => None,
        4 => Some(number::<f64>(a, "End").filter(|t| t.is_finite() && *t > start)?),
        _ => return None,
    };
    let color = (|| Some([number(a, "Red")?, number(a, "Green")?, number(a, "Blue")?]))();
    let label = a
        .get("Name")
        .filter(|n| !n.is_empty() && n.len() <= 1024)
        .cloned();
    Some((
        num,
        MemoryCue {
            start,
            end,
            color,
            label,
        },
    ))
}

pub fn read(path: &Path) -> Result<Document, String> {
    let file = std::fs::File::open(path).map_err(|_| BAD)?;
    if !file
        .metadata()
        .is_ok_and(|m| m.is_file() && m.len() <= LIMIT as u64)
    {
        return Err("Elige un XML local de hasta 32 MiB.".into());
    }
    let mut xml = String::new();
    file.take(LIMIT as u64 + 1)
        .read_to_string(&mut xml)
        .map_err(|_| BAD)?;
    parse(&xml)
}

fn parse(xml: &str) -> Result<Document, String> {
    if xml.len() > LIMIT {
        return Err(BAD.into());
    }
    let mut r = Reader::from_str(xml.trim_start_matches('\u{feff}'));
    r.config_mut().expand_empty_elements = true;
    let mut doc = Document::default();
    let mut stack: Vec<String> = vec![];
    let mut root = false;
    let mut collection = false;
    let mut current = None;
    let mut playlist = None;
    let mut count = 0;
    loop {
        match r.read_event().map_err(|_| BAD)? {
            Event::Start(tag) => {
                count += 1;
                if count > 500_000 || stack.len() >= 32 {
                    return Err(BAD.into());
                }
                let name = tag.name().as_ref().to_owned();
                let a = attrs(&tag)?;
                let parent = stack.last().map(String::as_str).unwrap_or("");
                match (parent, name.as_str()) {
                    ("", "DJ_PLAYLISTS") if !root => root = true,
                    ("", _) => return Err(BAD.into()),
                    ("DJ_PLAYLISTS", "COLLECTION") if !collection => collection = true,
                    ("COLLECTION", "TRACK") if stack.len() == 2 => {
                        let id = number(&a, "TrackID").ok_or(BAD)?;
                        if doc.tracks.len() >= 100_000 || doc.tracks.contains_key(&id) {
                            return Err(BAD.into());
                        }
                        doc.tracks.insert(
                            id,
                            Entry {
                                path: a.get("Location").and_then(|s| local(s)),
                                size: number(&a, "Size"),
                                key: a.get("Tonality").cloned(),
                                ..Default::default()
                            },
                        );
                        current = Some(id);
                    }
                    ("TRACK", "TEMPO" | "POSITION_MARK") if current.is_some() => {
                        let track = doc.tracks.get_mut(&current.ok_or(BAD)?).ok_or(BAD)?;
                        if name == "TEMPO" {
                            track.tempos += 1;
                            if a.get("Metro").is_some_and(|m| m == "4/4") {
                                track.grid = (|| {
                                    Some((
                                        number(&a, "Inizio")?,
                                        number(&a, "Bpm")?,
                                        number(&a, "Battito")?,
                                    ))
                                })();
                            }
                        } else if let Some(m) = mark(&a).filter(|_| track.marks.len() < 256) {
                            track.marks.push(m);
                        } else {
                            doc.skipped += 1;
                        }
                    }
                    ("PLAYLISTS" | "NODE", "NODE") if playlist.is_none() => {
                        if a.get("Type").is_some_and(|s| s == "1") {
                            let title = a.get("Name").ok_or(BAD)?.trim();
                            if !title.is_empty()
                                && title.len() <= 86
                                && !title.chars().any(char::is_control)
                                && !a.get("KeyType").is_some_and(|s| s != "0")
                            {
                                playlist = Some(stack.len());
                                doc.lists.push((title.to_string(), vec![]));
                            } else {
                                doc.skipped += 1;
                            }
                        }
                    }
                    ("NODE", "TRACK") if playlist.is_some() => {
                        if let Some(key) = number(&a, "Key") {
                            doc.lists.last_mut().ok_or(BAD)?.1.push(key);
                        } else {
                            doc.skipped += 1;
                        }
                    }
                    (
                        _,
                        "DJ_PLAYLISTS" | "COLLECTION" | "TRACK" | "NODE" | "POSITION_MARK"
                        | "TEMPO",
                    ) if !(parent == "NODE" && name == "TRACK") => return Err(BAD.into()),
                    _ => {}
                }
                stack.push(name);
            }
            Event::End(_) => {
                let name = stack.pop().ok_or(BAD)?;
                if name == "TRACK" {
                    current = None;
                }
                if name == "NODE" && playlist == Some(stack.len()) {
                    playlist = None;
                }
            }
            Event::Text(t) if t.as_ref().trim().is_empty() => {}
            Event::Comment(_) => {}
            Event::Decl(_) if !root => {}
            Event::Eof if root && collection && stack.is_empty() => break,
            _ => return Err(BAD.into()),
        }
    }
    Ok(doc)
}

impl Document {
    pub fn description(&self) -> String {
        format!("El XML contiene {} pistas y {} playlists. Solo se aplicarán datos a pistas ya registradas por ruta. Se conservan los cues existentes, las rejillas editadas o importadas y las playlists existentes. Se omiten cambios a pistas cargadas.",self.tracks.len(),self.lists.len())
    }
}

fn music(entry: &Entry, mut m: MusicAnalysis, duration: f64) -> Option<MusicAnalysis> {
    let (start, bpm, beat) = entry.grid?;
    if entry.tempos != 1
        || m.manual
        || m.imported
        || !(1..=4).contains(&beat)
        || !(0. ..duration).contains(&start)
        || !(40. ..=300.).contains(&bpm)
    {
        return None;
    }
    m.version = ANALYSIS_VERSION;
    m.beat_offset = start;
    m.downbeat = start + f64::from((5 - beat) % 4) * 60. / bpm;
    m.bpm = Some(bpm);
    m.bpm_confidence = 1.;
    m.imported = true;
    if let Some(key) = entry.key.as_deref().and_then(rekordbox::parse_key) {
        m.key = Some(key);
        m.key_confidence = 1.;
    }
    m.valid().then_some(m)
}

fn install_marks(
    db: &Database,
    id: u64,
    duration: f64,
    marks: &[(i32, MemoryCue)],
    report: &mut Report,
) -> Result<bool, String> {
    if marks.is_empty() {
        return Ok(false);
    }
    let occupied: bool = db.connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM settings WHERE key IN ('cues:'||?1,'cue-ends:'||?1,'cue-info:'||?1,'device-track:'||?1))",
        [id], |r| r.get(0),
    ).map_err(|e| e.to_string())?;
    if occupied {
        report.skipped += marks.len();
        return Ok(false);
    }
    let mut info = CueInfo {
        hot: vec![None; HOT_CUES],
        memory: vec![],
    };
    let mut cues = [0.; HOT_CUES];
    let mut ends = [0.; HOT_CUES];
    for (num, point) in marks {
        if point.start >= duration || point.end.is_some_and(|end| end > duration + 0.0005) {
            report.skipped += 1;
            continue;
        }
        if *num == -1 {
            info.memory.push(point.clone());
        } else {
            let index = *num as usize;
            if info.hot[index].is_some() {
                report.skipped += 1;
                continue;
            }
            cues[index] = point.start.max(CUE_AT_START);
            ends[index] = point.end.unwrap_or_default();
            info.hot[index] = Some(CueStyle {
                color: point.color,
                label: point.label.clone(),
            });
        }
        report.cues += 1;
    }
    if info.memory.is_empty() && cues.iter().all(|v| *v == 0.) {
        return Ok(false);
    }
    db.save(&format!("cues:{id}"), &cues)?;
    db.save(&format!("cue-ends:{id}"), &ends)?;
    db.save(&format!("cue-info:{id}"), &info)?;
    db.save(
        &format!("xml-cues:{id}"),
        &DeviceRecord {
            imported_cues: cues.to_vec(),
            imported_ends: ends.to_vec(),
            analysis_stamp: None,
        },
    )?;
    Ok(true)
}

pub fn apply(
    doc: Document,
    db: &Database,
    annotations: &mut Annotations,
) -> Result<Report, String> {
    let mut report = Report {
        tracks: doc.tracks.len(),
        skipped: doc.skipped,
        ..Default::default()
    };
    let tx = db
        .connection
        .unchecked_transaction()
        .map_err(|e| e.to_string())?;
    let mut matched = HashMap::new();
    let mut reload = Vec::new();
    let mut unique = HashSet::new();
    // Keep the partial tracks_file index eligible even on large collections.
    let mut query = db
        .connection
        .prepare(
            "SELECT id,duration,file_size FROM tracks
         WHERE path=? AND kind<>'loop' AND kind='track'
         AND NOT EXISTS(SELECT 1 FROM settings WHERE key='device-only:'||tracks.id)",
        )
        .map_err(|e| e.to_string())?;
    for (key, entry) in doc.tracks {
        use rusqlite::OptionalExtension;
        let Some(path) = entry.path.as_ref().and_then(|p| p.to_str()) else {
            continue;
        };
        let Some((id, duration, size)) = query
            .query_row([path], |r| {
                Ok((
                    r.get::<_, u64>(0)?,
                    r.get::<_, f64>(1)?,
                    r.get::<_, Option<u64>>(2)?,
                ))
            })
            .optional()
            .map_err(|e| e.to_string())?
        else {
            continue;
        };
        if entry
            .size
            .zip(size)
            .is_some_and(|(a, b)| a > 0 && b > 0 && a != b)
            || !unique.insert(id)
        {
            continue;
        }
        matched.insert(key, id);
        report.matched += 1;
        if annotations.in_use(id) || duration <= 0. {
            report.skipped += 1;
            continue;
        }
        if install_marks(db, id, duration, &entry.marks, &mut report)? {
            reload.push(id);
        }
        if entry.tempos > 0 {
            if let Some(m) = music(&entry, db.music(id).unwrap_or_default(), duration)
                .filter(|_| db.beats(id).is_none())
            {
                db.save(&format!("music:{id}"), &m)?;
                report.grids += 1;
            } else {
                report.skipped += 1;
            }
        }
    }
    drop(query);
    let mut names: HashSet<_> = db
        .playlist_names()?
        .into_iter()
        .map(|(_, n)| n.to_lowercase())
        .collect();
    for (title, keys) in doc.lists {
        let name = format!("rekordbox · {title}");
        let mut seen = HashSet::new();
        let ids: Vec<_> = keys
            .iter()
            .filter_map(|k| matched.get(k).copied())
            .filter(|id| seen.insert(*id))
            .collect();
        if ids.is_empty() || !names.insert(name.to_lowercase()) {
            report.skipped += 1;
            continue;
        }
        tx.execute("INSERT INTO playlists(name) VALUES(?)", [name])
            .map_err(|e| e.to_string())?;
        let list = tx.last_insert_rowid();
        let mut insert = tx
            .prepare("INSERT INTO playlist_tracks(playlist,track,position) VALUES(?,?,?)")
            .map_err(|e| e.to_string())?;
        for (i, id) in ids.into_iter().enumerate() {
            insert
                .execute(rusqlite::params![list, id, i])
                .map_err(|e| e.to_string())?;
        }
        report.playlists += 1;
    }
    tx.commit().map_err(|e| e.to_string())?;
    for id in reload {
        let (cues, ends) = db.saved_cues(id);
        annotations.replace(id, cues, ends);
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{devices, rekordbox_xml};
    fn database() -> Database {
        let db = Database::open(Path::new(":memory:")).unwrap();
        for (i, name) in ["Tú & yo #1.wav", "other.wav"].iter().enumerate() {
            db.connection.execute("INSERT INTO tracks(id,path,title,artist,duration,sample_rate,peaks) VALUES(?,?,'X','Y',120,44100,'[]')",
                rusqlite::params![i+1,std::env::temp_dir().join(name).to_str().unwrap()]).unwrap();
        }
        db
    }
    fn fixture() -> String {
        let db = database();
        db.connection.execute_batch("INSERT INTO playlists VALUES(1,'Mix & more');INSERT INTO playlist_tracks VALUES(1,2,0),(1,1,1);").unwrap();
        let mut cues = [0.; HOT_CUES];
        let mut ends = cues;
        cues[0] = CUE_AT_START;
        cues[7] = 1.25;
        ends[7] = 2.5;
        let info = CueInfo {
            hot: vec![Some(CueStyle {
                label: Some("Intro & bass".into()),
                color: Some([1, 22, 233]),
            })],
            memory: vec![MemoryCue {
                start: 3.,
                end: Some(5.),
                ..Default::default()
            }],
        };
        db.save("cue-info:1", &info).unwrap();
        db.save(
            "xml-cues:1",
            &DeviceRecord {
                imported_cues: cues.to_vec(),
                imported_ends: ends.to_vec(),
                analysis_stamp: None,
            },
        )
        .unwrap();
        db.save("cues:1", &cues).unwrap();
        db.save("cue-ends:1", &ends).unwrap();
        let m = MusicAnalysis {
            manual: true,
            beat_offset: 0.125,
            downbeat: 1.125,
            bpm: Some(120.),
            key: rekordbox::parse_key("Am"),
            ..Default::default()
        };
        db.save("music:1", &m).unwrap();
        rekordbox_xml::render(&rekordbox_xml::plan(&db).unwrap(), &mut Default::default())
    }
    #[test]
    fn exported_metadata_returns_once_in_order_and_with_the_same_bar() {
        let xml = fixture();
        let db = database();
        let mut a = Annotations::default();
        let result = apply(parse(&xml).unwrap(), &db, &mut a).unwrap();
        assert_eq!(
            (result.matched, result.grids, result.cues, result.playlists),
            (2, 1, 3, 2)
        );
        let (c, e) = db.saved_cues(1);
        assert_eq!((c[0], c[7], e[7]), (CUE_AT_START, 1.25, 2.5));
        let m = db.music(1).unwrap();
        assert!(m.imported && !m.manual);
        assert_eq!(
            (m.beat_offset, m.downbeat, m.key),
            (0.125, 1.125, rekordbox::parse_key("Am"))
        );
        let info = devices::current_cue_info(&db, 1);
        let first = info.hot[0].as_ref().unwrap();
        assert_eq!(first.color, Some([1, 22, 233]));
        assert_eq!(first.label.as_deref(), Some("Intro & bass"));
        assert_eq!(info.memory[0].end, Some(5.));
        let list = db
            .playlist_names()
            .unwrap()
            .into_iter()
            .find(|(_, n)| n == "rekordbox · Mix & more")
            .unwrap();
        assert_eq!(db.playlist_tracks(list.0).unwrap(), [2, 1]);
        let repeated = apply(parse(&xml).unwrap(), &db, &mut a).unwrap();
        assert_eq!(
            (repeated.grids, repeated.cues, repeated.playlists),
            (0, 0, 0)
        );
    }
    #[test]
    fn loaded_tracks_manual_data_and_variable_grids_are_protected() {
        let db = database();
        let mut a = Annotations::default();
        let live = a.state(1, [0.; 8], [0.; 8]);
        let result = apply(parse(&fixture()).unwrap(), &db, &mut a).unwrap();
        assert_eq!((result.grids, result.cues), (0, 0));
        drop(live);
        db.save("cues:1", &[4.; 8]).unwrap();
        db.save(
            "music:1",
            &MusicAnalysis {
                manual: true,
                bpm: Some(99.),
                ..Default::default()
            },
        )
        .unwrap();
        let result = apply(parse(&fixture()).unwrap(), &db, &mut a).unwrap();
        assert_eq!((result.grids, result.cues), (0, 0));
        assert_eq!(db.saved_cues(1).0[0], 4.);
        assert_eq!(db.music(1).unwrap().bpm, Some(99.));
        db.forget("music:1").unwrap();
        let xml = fixture().replace("<TEMPO ", "<TEMPO /><TEMPO ");
        assert_eq!(apply(parse(&xml).unwrap(), &db, &mut a).unwrap().grids, 0);
    }
    #[test]
    fn unknown_paths_entities_invalid_xml_and_failed_transactions_change_nothing() {
        for bad in [
            "<DJ_PLAYLISTS><COLLECTION/>",
            "<!DOCTYPE x><DJ_PLAYLISTS><COLLECTION/></DJ_PLAYLISTS>",
            "<x/>",
            "<DJ_PLAYLISTS><COLLECTION/></DJ_PLAYLISTS><x/>",
        ] {
            assert!(parse(bad).is_err());
        }
        for url in [
            "https://host/file.wav",
            "file://server/music.wav",
            "file:///tmp/song.wav?query",
            "file:///x%00.wav",
        ] {
            assert!(local(url).is_none());
        }
        let mut a = Annotations::default();
        let db = Database::open(Path::new(":memory:")).unwrap();
        assert_eq!(
            apply(parse(&fixture()).unwrap(), &db, &mut a)
                .unwrap()
                .matched,
            0
        );
        assert!(db.library().unwrap().tracks.is_empty());
        let db = database();
        db.connection.execute_batch("CREATE TRIGGER stop BEFORE INSERT ON playlists BEGIN SELECT RAISE(FAIL,'test'); END;").unwrap();
        assert!(apply(parse(&fixture()).unwrap(), &db, &mut a).is_err());
        assert_eq!(db.saved_cues(1).0, [0.; 8]);
        assert!(db.music(1).is_none());
    }
}
