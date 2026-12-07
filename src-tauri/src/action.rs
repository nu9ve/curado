//! Long actions and their progress, as `nu9ve-action/1` records (vendor/nu9ve-core/contracts/nu9ve-action-v1.md).
//!
//! Whoever launches an action names it with a `progress_id`; the action writes its record through a
//! [`Meter`] and the frontend reads it with the `action_progress` command. The rules of the record (open,
//! measure, close, who may start) are the pinned `nu9ve-progress`; curado keeps only where records live:
//! in memory, because an action and the reader share this process, so a record is never seen half
//! written. A finished one is kept for [`KEEP_FINISHED`] so a view that comes back still sees how it ended.
use nu9ve_progress::{self as progress, End, Measure, Start};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// §2: a finished record is served at least this long after its last write.
pub const KEEP_FINISHED: Duration = Duration::from_secs(10 * 60);
/// §3.3: a running record is written at least every 10 s; this beats well inside that.
pub const HEARTBEAT: Duration = Duration::from_secs(4);
pub use progress::valid_id;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Unit {
    Files,
    Items,
    Work,
}
impl Unit {
    fn word(self) -> &'static str {
        match self {
            Unit::Files => "files",
            Unit::Items => "items",
            Unit::Work => "work",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Running,
    Complete,
    Failed,
    Cancelled,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Warning {
    pub code: String,
    pub message: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Outcome {
    pub summary: String,
    #[serde(default)]
    pub warnings: Vec<Warning>,
    #[serde(default)]
    pub receipt: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Failure {
    pub code: String,
    pub message: String,
}
/// What a listener reads of a record that ended; the record itself is the JSON of the contract.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Record {
    pub progress_id: String,
    pub action: String,
    #[serde(default)]
    pub label: String,
    pub state: State,
    #[serde(default)]
    pub outcome: Option<Outcome>,
    #[serde(default)]
    pub error: Option<Failure>,
}
struct Entry {
    record: Value,
    cancel: Arc<AtomicBool>,
}
/// Told about every record that ends, after its closing is written (system notifications).
pub type Closed = Arc<dyn Fn(&Record) + Send + Sync>;
#[derive(Default)]
pub struct Actions {
    entries: Mutex<HashMap<String, Entry>>,
    beating: AtomicBool,
    closed: Mutex<Option<Closed>>,
}

fn valid_word(word: &str) -> bool {
    progress::valid_action(word)
}
/// At most `limit` characters, never empty, without NUL.
fn short(text: &str, limit: usize) -> String {
    let clean: String = text.chars().filter(|&c| c != '\0').take(limit).collect();
    if clean.is_empty() {
        "—".into()
    } else {
        clean
    }
}

impl Actions {
    /// Starts an action under `id`. An id that already runs an action is refused and that one goes on;
    /// a finished one is replaced (§1).
    pub fn begin(
        self: &Arc<Self>,
        id: &str,
        action: &str,
        label: &str,
        unit: Unit,
        cancellable: bool,
    ) -> Result<Meter, String> {
        if !valid_id(id) || !valid_word(action) {
            return Err("invalid_params: progress_id no válido".into());
        }
        let now = progress::now_utc();
        let label = short(label, 200);
        let mut start = Start::new(id, action, "preparing", unit.word());
        start.cancellable = cancellable;
        start.label = Some(&label);
        let mut record =
            progress::open(&start, &now).map_err(|code| format!("invalid_params: {code}"))?;
        // curado's records always carry their log, empty at first.
        record["log"] = json!([]);
        let cancel = Arc::new(AtomicBool::new(false));
        {
            let mut entries = self.entries.lock().unwrap();
            let keep = KEEP_FINISHED.as_secs_f64();
            entries.retain(|_, entry| !progress::expired(&entry.record, &now, keep));
            // This process runs every action it knows of, so a running record is alive.
            progress::may_start(entries.get(id).map(|e| &e.record), &now, Some(true))
                .map_err(|_| "action_running: esa acción ya está en curso".to_string())?;
            entries.insert(
                id.into(),
                Entry {
                    record,
                    cancel: cancel.clone(),
                },
            );
        }
        self.start_heartbeat();
        Ok(Meter {
            actions: self.clone(),
            id: id.into(),
            cancel,
            closed: false,
        })
    }
    /// The data of an `action_progress` reply: the record, or `unknown` for an id with none (§2). A read:
    /// it changes nothing.
    pub fn progress(&self, id: &str) -> Result<Value, String> {
        if !valid_id(id) {
            return Err("invalid_params: progress_id no válido".into());
        }
        let entries = self.entries.lock().unwrap();
        Ok(entries
            .get(id)
            .map_or_else(|| progress::unknown(id), |entry| entry.record.clone()))
    }
    /// Asks a running, cancellable action to stop. Returns its `action` when it was asked.
    pub fn cancel(&self, id: &str) -> Option<String> {
        let entries = self.entries.lock().unwrap();
        let entry = entries.get(id)?;
        if !progress::is_running(&entry.record) || entry.record["cancellable"] != true {
            return None;
        }
        entry.cancel.store(true, Ordering::SeqCst);
        entry.record["action"].as_str().map(str::to_owned)
    }
    /// Who hears of each record that ends. It runs on the action's thread with no lock held, so it
    /// must only hand the record on.
    pub fn on_closed(&self, listener: Closed) {
        *self.closed.lock().unwrap() = Some(listener);
    }
    fn tell_closed(&self, id: &str) {
        let record = self
            .entries
            .lock()
            .unwrap()
            .get(id)
            .and_then(|entry| serde_json::from_value::<Record>(entry.record.clone()).ok());
        let listener = self.closed.lock().unwrap().clone();
        if let (Some(record), Some(listener)) = (record, listener) {
            listener(&record);
        }
    }
    /// A measure into a running record. A finished record does not run again (§3.4).
    fn measure(&self, id: &str, change: impl FnOnce(&Value) -> Measure) {
        let now = progress::now_utc();
        if let Some(entry) = self.entries.lock().unwrap().get_mut(id) {
            let measure = change(&entry.record);
            if let Ok(next) = progress::apply(&entry.record, &measure, &now) {
                entry.record = next;
            }
        }
    }
    fn finish(&self, id: &str, end: &End) {
        let now = progress::now_utc();
        if let Some(entry) = self.entries.lock().unwrap().get_mut(id) {
            if let Ok(next) = progress::finish(&entry.record, end, &now) {
                entry.record = next;
            }
        }
    }
    /// One thread for every running record, so a slow step still shows a living action (§3.3).
    fn start_heartbeat(self: &Arc<Self>) {
        if self.beating.swap(true, Ordering::SeqCst) {
            return;
        }
        let actions = Arc::downgrade(self);
        let spawned = std::thread::Builder::new()
            .name("curado-action-heartbeat".into())
            .spawn(move || loop {
                std::thread::sleep(HEARTBEAT);
                let Some(actions) = actions.upgrade() else {
                    return;
                };
                let mut entries = actions.entries.lock().unwrap();
                if !entries.values().any(|e| progress::is_running(&e.record)) {
                    actions.beating.store(false, Ordering::SeqCst);
                    return;
                }
                let stamp = progress::now_utc();
                for entry in entries.values_mut() {
                    if progress::is_running(&entry.record) {
                        entry.record["updated_at"] = json!(stamp);
                    }
                }
            });
        if spawned.is_err() {
            self.beating.store(false, Ordering::SeqCst);
        }
    }
}

/// Writes one action's record. Dropping it without a close records a failure, never a success (§3.5).
pub struct Meter {
    actions: Arc<Actions>,
    id: String,
    cancel: Arc<AtomicBool>,
    closed: bool,
}
/// What is done so far: a measure that only changes something else keeps it.
fn done(record: &Value) -> u64 {
    record["overall_done"].as_u64().unwrap_or(0)
}
/// The record's own total: `apply` moves the measure against the total it is given.
fn total(record: &Value) -> Option<u64> {
    record["overall_total"].as_u64()
}
fn same(record: &Value) -> Measure {
    Measure {
        done: done(record),
        total: total(record),
        ..Measure::default()
    }
}
impl Meter {
    pub fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::SeqCst)
    }
    /// A shared stage, or `curado.<stage>` for one of curado's own.
    pub fn stage(&self, stage: &str) {
        self.actions.measure(&self.id, |r| Measure {
            stage: Some(stage.into()),
            ..same(r)
        });
    }
    pub fn phase(&self, index: u64, count: u64, label: &str) {
        let count = count.max(1);
        let phase =
            json!({"index": index.clamp(1, count), "count": count, "label": short(label, 200)});
        self.actions.measure(&self.id, |r| Measure {
            phase: Some(phase),
            ..same(r)
        });
    }
    /// Sets or changes the total without moving the fraction back (§3.3): a new total redistributes
    /// what is pending.
    pub fn total(&self, total: Option<u64>) {
        self.actions.measure(&self.id, |r| Measure {
            total,
            done: done(r),
            ..Measure::default()
        });
    }
    /// Moves the measure to `done`, never back, and short of 100 % while running.
    pub fn reach(&self, done: u64) {
        self.actions.measure(&self.id, |r| Measure {
            done,
            total: total(r),
            ..Measure::default()
        });
    }
    pub fn files(&self, done: u64, total: u64) {
        self.actions.measure(&self.id, |r| Measure {
            files_done: Some(done.min(total)),
            files_total: Some(total),
            ..same(r)
        });
    }
    /// The file in hand, by its name only.
    pub fn current(&self, name: Option<&str>, action: Option<&str>) {
        let current = match name {
            Some(name) => {
                let mut current = json!({"name": short(&name.replace(['/', '\\'], "∕"), 255)});
                if let Some(action) = action {
                    current["action"] = json!(action);
                }
                current
            }
            None => Value::Null,
        };
        self.actions.measure(&self.id, |r| Measure {
            current: Some(current),
            ..same(r)
        });
    }
    pub fn log(&self, kind: &str, name: &str, text: Option<&str>) {
        if !valid_word(kind) {
            return;
        }
        let mut entry = json!({"at": progress::now_utc(), "kind": kind, "name": name});
        if let Some(text) = text {
            entry["text"] = json!(short(text, 500));
        }
        self.actions.measure(&self.id, |r| {
            let mut log = r["log"].as_array().cloned().unwrap_or_default();
            log.push(entry);
            Measure {
                log: Some(log),
                ..same(r)
            }
        });
    }
    pub fn complete(mut self, summary: &str, warnings: Vec<Warning>) {
        let summary = short(summary, 500);
        let warnings = warnings.iter().map(warning).collect();
        self.close(&End::Complete {
            summary: &summary,
            warnings,
            receipt: None,
        });
    }
    pub fn fail(mut self, code: &str, message: &str, done: Option<&str>, resumable: bool) {
        let code = if valid_word(code) {
            code
        } else {
            "internal_error"
        };
        let message = short(message, 500);
        let done = done.map(|summary| short(summary, 500));
        self.close(&End::Failed {
            code,
            message: &message,
            resumable,
            summary: done.as_deref(),
        });
    }
    pub fn cancelled_with(mut self, done: Option<&str>) {
        let done = done.map(|summary| short(summary, 500));
        self.close(&End::Cancelled {
            summary: done.as_deref(),
            resumable: false,
        });
    }
    fn close(&mut self, end: &End) {
        self.closed = true;
        self.actions.finish(&self.id, end);
        self.actions.tell_closed(&self.id);
    }
}
impl Drop for Meter {
    fn drop(&mut self) {
        if !self.closed {
            self.close(&End::Failed {
                code: "internal_error",
                message: "La acción terminó sin escribir su cierre",
                resumable: false,
                summary: None,
            });
        }
    }
}
fn warning(warning: &Warning) -> Value {
    let code = if valid_word(&warning.code) {
        warning.code.as_str()
    } else {
        "warning"
    };
    json!({"code": code, "message": short(&warning.message, 500)})
}

#[cfg(test)]
mod tests {
    use super::*;
    fn read(actions: &Actions, id: &str) -> serde_json::Value {
        actions.progress(id).unwrap()
    }
    #[test]
    fn every_read_passes_the_clients_checks() {
        let actions = Arc::new(Actions::default());
        let meter = actions
            .begin("separate-1", "separate", "Separando", Unit::Work, true)
            .unwrap();
        let mut before = read(&actions, "separate-1");
        let mut check = |actions: &Actions| {
            let after = read(actions, "separate-1");
            assert_eq!(progress::problem(&after, "separate-1"), None, "{after}");
            assert_eq!(
                progress::step_problem(&before, &after),
                None,
                "{before} → {after}"
            );
            before = after;
        };
        check(&actions);
        meter.total(Some(100));
        meter.stage("analyzing");
        meter.phase(1, 3, "Cargando el modelo");
        meter.reach(30);
        check(&actions);
        meter.files(1, 4);
        meter.current(Some("/Music/a.wav"), Some("analyze"));
        meter.log("separated", "a.wav", Some("vocals"));
        check(&actions);
        meter.stage("curado.writing_stems");
        meter.reach(99);
        meter.current(None, None);
        check(&actions);
        meter.complete(
            "4 stems",
            vec![Warning {
                code: "Bad Code".into(),
                message: String::new(),
            }],
        );
        check(&actions);
        let record = read(&actions, "separate-1");
        assert_eq!(record["overall_done"], 100);
        assert_eq!(record["outcome"]["warnings"][0]["code"], "warning");
    }
    #[test]
    fn ids_follow_the_data_pattern() {
        assert!(valid_id("import-2026-11-27-1"));
        assert!(valid_id("a:b.c_d"));
        assert!(!valid_id(""));
        assert!(!valid_id("Import"));
        assert!(!valid_id("-x"));
        assert!(!valid_id(&"a".repeat(129)));
    }
    #[test]
    fn unknown_ids_read_as_unknown_and_bad_ones_are_refused() {
        let actions = Arc::new(Actions::default());
        assert_eq!(
            read(&actions, "nada-1"),
            serde_json::json!({"contract": progress::CONTRACT, "progress_id": "nada-1", "state": "unknown"})
        );
        assert!(actions.progress("Bad Id").is_err());
        assert!(actions
            .begin("Bad Id", "import", "x", Unit::Files, true)
            .is_err());
    }
    #[test]
    fn the_measure_never_goes_back_nor_fills_while_running() {
        let actions = Arc::new(Actions::default());
        let meter = actions
            .begin("import-1", "import", "Importando", Unit::Files, true)
            .unwrap();
        meter.total(Some(10));
        meter.reach(5);
        meter.reach(3);
        assert_eq!(read(&actions, "import-1")["overall_done"], 5);
        meter.reach(10);
        assert_eq!(read(&actions, "import-1")["overall_done"], 9);
        // A larger total keeps the fraction: 9/10 stays at least 90 %.
        meter.total(Some(20));
        assert_eq!(read(&actions, "import-1")["overall_done"], 18);
        meter.complete("20 pistas", Vec::new());
        let record = read(&actions, "import-1");
        assert_eq!(record["state"], "complete");
        assert_eq!(record["overall_done"], 20);
        assert_eq!(record["cancellable"], false);
        assert!(record.get("current").is_none());
        assert_eq!(record["outcome"]["warnings"], serde_json::json!([]));
        assert!(record["outcome"]["receipt"].is_null());
    }
    #[test]
    fn a_running_id_is_refused_and_a_finished_one_is_replaced() {
        let actions = Arc::new(Actions::default());
        let first = actions
            .begin("same", "import", "a", Unit::Files, true)
            .unwrap();
        assert!(actions
            .begin("same", "import", "b", Unit::Files, true)
            .err()
            .unwrap()
            .starts_with("action_running"));
        first.cancelled_with(None);
        let again = actions
            .begin("same", "analyze", "c", Unit::Items, false)
            .unwrap();
        assert_eq!(read(&actions, "same")["action"], "analyze");
        drop(again);
    }
    #[test]
    fn a_dropped_meter_fails_and_a_finished_record_stays() {
        let actions = Arc::new(Actions::default());
        {
            let meter = actions
                .begin("lost", "import", "x", Unit::Files, true)
                .unwrap();
            meter.current(Some("a/b.wav"), Some("analyze"));
        }
        let record = read(&actions, "lost");
        assert_eq!(record["state"], "failed");
        assert_eq!(record["error"]["code"], "internal_error");
        assert_eq!(record["resumable"], false);
        // Closed records do not change any more.
        assert!(actions.cancel("lost").is_none());
    }
    #[test]
    fn cancel_reaches_only_cancellable_running_actions() {
        let actions = Arc::new(Actions::default());
        let fixed = actions
            .begin("fixed", "analyze", "x", Unit::Items, false)
            .unwrap();
        assert!(actions.cancel("fixed").is_none());
        let free = actions
            .begin("free", "separate", "x", Unit::Work, true)
            .unwrap();
        assert_eq!(actions.cancel("free").as_deref(), Some("separate"));
        assert!(free.cancelled());
        assert!(!fixed.cancelled());
        fixed.complete("ok", Vec::new());
        free.cancelled_with(Some("nada guardado"));
        assert_eq!(read(&actions, "free")["state"], "cancelled");
    }
    #[test]
    fn the_log_keeps_the_last_sixty_and_names_lose_their_folders() {
        let actions = Arc::new(Actions::default());
        let meter = actions
            .begin("log", "import", "x", Unit::Files, true)
            .unwrap();
        for n in 0..70 {
            meter.log("imported", &format!("{n}.wav"), None);
        }
        meter.log("Not A Kind", "x", None);
        meter.current(Some("/Music/a.wav"), None);
        let record = read(&actions, "log");
        let log = record["log"].as_array().unwrap();
        assert_eq!(log.len(), 60);
        assert_eq!(log[0]["name"], "10.wav");
        assert!(!record["current"]["name"].as_str().unwrap().contains('/'));
        meter.complete("ok", Vec::new());
    }
}
