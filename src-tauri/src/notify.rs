//! System notifications when a long action ends unseen (vendor/nu9ve-core/contracts/nu9ve-notifications-v1.md).
//!
//! curado has no separate engine process: the action records live in this process (action.rs), so the
//! queue does too (§1 lets an app without a long-lived engine publish from the client while it keeps the
//! rules of identity, limits and click). The in-app record is the truth; a notification is a copy that may
//! fail, be withheld or expire without anything being lost. The platform adapter only shows a [`Plan`] and
//! reports how it went: what is told, when it is retried and when it expires is decided here.
use crate::action::{self, Record, State};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, SystemTime};

/// The version of [`Plan`]; an adapter refuses any other.
pub const PLAN_VERSION: u32 = 1;
/// §5: at most this many notifications in an hour; the rest are withheld, and Settings says so.
pub const LIMIT_PER_HOUR: usize = 30;
const HOUR: Duration = Duration::from_secs(3600);
/// §5: a notification that could not go out in this time is not sent late.
pub const EXPIRY: Duration = Duration::from_secs(12 * 3600);
/// §5: an adapter that does not answer in this time counts as a retryable failure.
pub const DEADLINE: Duration = Duration::from_secs(15);
/// §5: waits before the 2nd to the 6th attempt; after the 6th a delivery fails.
pub const RETRIES: [Duration; 5] = [
    Duration::from_secs(30),
    Duration::from_secs(120),
    Duration::from_secs(300),
    Duration::from_secs(900),
    Duration::from_secs(1800),
];
/// Finished deliveries kept for Settings (§5 «conviene»: a history).
const HISTORY: usize = 100;
/// The request identifier of an action's notification; the click comes back with it (§4, §5).
pub const ACTION_PREFIX: &str = "curado.action.";
const TEST_ID: &str = "curado.test";

/// §2: the catalog of what curado tells. Each kind can be turned off as an exception.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    ImportDone,
    AnalysisDone,
    StemsDone,
    ActionFailed,
}
impl Kind {
    pub const ALL: [Kind; 4] = [
        Kind::ImportDone,
        Kind::AnalysisDone,
        Kind::StemsDone,
        Kind::ActionFailed,
    ];
    /// The sound gesture of §7, for when the suite's sound pack exists; until then the system sound.
    pub fn gesture(self) -> &'static str {
        match self {
            Kind::ActionFailed => "error",
            _ => "success",
        }
    }
    fn title(self, english: bool) -> &'static str {
        match (self, english) {
            (Kind::ImportDone, false) => "Importación terminada",
            (Kind::ImportDone, true) => "Import finished",
            (Kind::AnalysisDone, false) => "Análisis terminado",
            (Kind::AnalysisDone, true) => "Analysis finished",
            (Kind::StemsDone, false) => "Stems listos",
            (Kind::StemsDone, true) => "Stems ready",
            (Kind::ActionFailed, false) => "No se pudo terminar",
            (Kind::ActionFailed, true) => "Could not finish",
        }
    }
}
/// What an ended record tells, if anything. A cancellation was asked for by the person, who is looking.
pub fn kind_for(action: &str, state: State) -> Option<Kind> {
    match (action, state) {
        (_, State::Running | State::Cancelled) => None,
        (_, State::Failed) => Some(Kind::ActionFailed),
        ("import", State::Complete) => Some(Kind::ImportDone),
        ("analyze", State::Complete) => Some(Kind::AnalysisDone),
        ("separate", State::Complete) => Some(Kind::StemsDone),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    /// «Todo, salvo lo que desmarque»: every kind but those in `off`.
    All,
    /// «Sólo lo que elija»: only the kinds in `chosen`.
    Chosen,
}
/// §7: «Del tema» waits for the suite's sound pack; until then a notification uses the system sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sound {
    System,
    None,
}
/// Settings → Avisos, stored as `notifications` in the settings table.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub version: u32,
    /// The system channel. It starts off on macOS, where turning it on asks for the permission (§3).
    pub enabled: bool,
    pub scope: Scope,
    /// Exceptions under [`Scope::All`]. Both lists are kept when the scope changes (§3).
    pub off: Vec<Kind>,
    /// The choice under [`Scope::Chosen`].
    pub chosen: Vec<Kind>,
    pub sound: Sound,
    /// §4 «conviene»: the lock screen shows only that something ended, not what.
    pub hide_detail: bool,
    /// The interface language, `es` or `en`, for the catalog's titles.
    pub language: String,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            version: 1,
            enabled: false,
            scope: Scope::All,
            off: Vec::new(),
            chosen: Kind::ALL.to_vec(),
            sound: Sound::System,
            hide_detail: false,
            language: "es".into(),
        }
    }
}
impl Settings {
    pub fn validate(&self) -> Result<(), String> {
        let unique = |kinds: &[Kind]| {
            kinds.len() <= Kind::ALL.len()
                && kinds
                    .iter()
                    .enumerate()
                    .all(|(i, kind)| !kinds[..i].contains(kind))
        };
        if self.version != 1
            || !unique(&self.off)
            || !unique(&self.chosen)
            || !matches!(self.language.as_str(), "es" | "en")
        {
            return Err("invalid_params: configuración de avisos inválida".into());
        }
        Ok(())
    }
    /// Whether a kind is told, the channel aside.
    pub fn wants(&self, kind: Kind) -> bool {
        match self.scope {
            Scope::All => !self.off.contains(&kind),
            Scope::Chosen => self.chosen.contains(&kind),
        }
    }
    fn english(&self) -> bool {
        self.language == "en"
    }
}

/// What the adapter shows (§8): bounded, versioned, with nothing for the adapter to decide.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Plan {
    pub version: u32,
    /// The system request identifier: a retry replaces, never duplicates (§5).
    pub id: String,
    pub title: String,
    pub body: String,
    pub sound: bool,
}
impl Plan {
    /// §8: an invalid plan is a permanent error.
    pub fn check(&self) -> Result<(), Fault> {
        let bounded = |text: &str, limit: usize| !text.is_empty() && text.chars().count() <= limit;
        if self.version != PLAN_VERSION
            || !(self.id == TEST_ID || activation(&self.id).is_some())
            || !bounded(&self.title, 80)
            || !bounded(&self.body, 240)
        {
            return Err(Fault::permanent("invalid_plan"));
        }
        Ok(())
    }
}
/// The progress id behind a notification's identifier, if it is one of ours: the click is validated
/// before it navigates (§4). Anything else opens the app without navigating.
pub fn activation(id: &str) -> Option<&str> {
    id.strip_prefix(ACTION_PREFIX)
        .filter(|progress| action::valid_id(progress))
}
const BIDI: [char; 12] = [
    '\u{061C}', '\u{200E}', '\u{200F}', '\u{202A}', '\u{202B}', '\u{202C}', '\u{202D}', '\u{202E}',
    '\u{2066}', '\u{2067}', '\u{2068}', '\u{2069}',
];
/// Observed text made safe to show outside the app (§4): no control or bidi characters, one line, no
/// full paths (only their last part), at most `limit` characters.
pub fn clean(text: &str, limit: usize) -> String {
    let plain: String = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .filter(|c| !BIDI.contains(c))
        .collect();
    let words: Vec<&str> = plain
        .split_whitespace()
        .map(|word| {
            let is_path = word.starts_with('/')
                || word.starts_with("~/")
                || word.starts_with("\\\\")
                || matches!(word.as_bytes(), [drive, b':', b'\\', ..] if drive.is_ascii_alphabetic());
            if is_path {
                word.rsplit(['/', '\\']).find(|part| !part.is_empty()).unwrap_or("…")
            } else {
                word
            }
        })
        .collect();
    let joined = words.join(" ");
    if joined.chars().count() <= limit {
        joined
    } else {
        let mut cut: String = joined.chars().take(limit.saturating_sub(1)).collect();
        cut.push('…');
        cut
    }
}
/// §4: a title with the fact, and one line. A failure names the action, never its message, which may
/// carry a path or a system error.
pub fn plan_for(record: &Record, kind: Kind, settings: &Settings) -> Plan {
    let english = settings.english();
    let body = if settings.hide_detail {
        if english {
            "Open curado to see it."
        } else {
            "Ábrelo en curado para verlo."
        }
        .to_string()
    } else {
        let fact = match kind {
            Kind::ActionFailed => record.label.as_str(),
            _ => record
                .outcome
                .as_ref()
                .map(|outcome| outcome.summary.as_str())
                .unwrap_or(record.label.as_str()),
        };
        clean(fact, 200)
    };
    Plan {
        version: PLAN_VERSION,
        id: format!("{ACTION_PREFIX}{}", record.progress_id),
        title: kind.title(english).into(),
        body: if body.is_empty() { "—".into() } else { body },
        sound: settings.sound == Sound::System,
    }
}

/// How an adapter failed. `code` is stable; a permanent fault is not retried (§5).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Fault {
    pub code: String,
    pub retryable: bool,
}
impl Fault {
    pub fn permanent(code: &str) -> Self {
        Self {
            code: code.into(),
            retryable: false,
        }
    }
    pub fn retryable(code: &str) -> Self {
        Self {
            code: code.into(),
            retryable: true,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Permission {
    Granted,
    Denied,
    NotDetermined,
    /// No adapter on this system, or no real app bundle to publish as (§8).
    Unavailable,
}
/// Shows a plan on this system. It decides nothing (§8).
pub trait Adapter: Send + Sync {
    fn permission(&self) -> Permission;
    /// Asks the system once; may show its dialog and wait for the person.
    fn request(&self) -> Permission;
    fn deliver(&self, plan: &Plan) -> Result<(), Fault>;
}
/// The adapter where curado has none yet (Windows, Linux) or cannot publish (no app bundle).
pub struct Unavailable;
impl Adapter for Unavailable {
    fn permission(&self) -> Permission {
        Permission::Unavailable
    }
    fn request(&self) -> Permission {
        Permission::Unavailable
    }
    fn deliver(&self, _: &Plan) -> Result<(), Fault> {
        Err(Fault::permanent("unavailable"))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Queued,
    Sending,
    Sent,
    Failed,
    Withheld,
    Expired,
}
impl Status {
    fn finished(self) -> bool {
        !matches!(self, Status::Queued | Status::Sending)
    }
}
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Delivery {
    pub id: String,
    pub kind: Option<Kind>,
    pub status: Status,
    /// Why it was withheld or failed.
    pub reason: Option<String>,
    pub attempts: u32,
    #[serde(skip)]
    plan: Plan,
    #[serde(skip)]
    created: SystemTime,
    #[serde(skip)]
    next: SystemTime,
}
/// The deliveries, oldest first: the live ones and the last finished ones.
#[derive(Default)]
pub struct Queue {
    items: VecDeque<Delivery>,
}
impl Queue {
    /// Queues a copy. One with the same identifier still waiting is replaced, not doubled (§5); past the
    /// hourly limit it is withheld and kept as such.
    pub fn enqueue(&mut self, plan: Plan, kind: Option<Kind>, now: SystemTime) -> Status {
        if let Some(waiting) = self
            .items
            .iter_mut()
            .find(|d| d.id == plan.id && d.status == Status::Queued)
        {
            waiting.plan = plan;
            waiting.kind = kind;
            return Status::Queued;
        }
        let counted = self
            .items
            .iter()
            .filter(|d| {
                d.status != Status::Withheld
                    && now.duration_since(d.created).unwrap_or_default() < HOUR
            })
            .count();
        let (status, reason) = if counted >= LIMIT_PER_HOUR {
            (Status::Withheld, Some("limit".to_string()))
        } else {
            (Status::Queued, None)
        };
        self.items.push_back(Delivery {
            id: plan.id.clone(),
            kind,
            status,
            reason,
            attempts: 0,
            plan,
            created: now,
            next: now,
        });
        self.trim();
        status
    }
    /// Expires what waited too long, then takes the first copy due, as `Sending`.
    pub fn due(&mut self, now: SystemTime) -> Option<Plan> {
        for d in &mut self.items {
            if d.status == Status::Queued
                && now.duration_since(d.created).unwrap_or_default() >= EXPIRY
            {
                d.status = Status::Expired;
                d.reason = Some("expired".into());
            }
        }
        let d = self
            .items
            .iter_mut()
            .find(|d| d.status == Status::Queued && d.next <= now)?;
        d.status = Status::Sending;
        d.attempts += 1;
        Some(d.plan.clone())
    }
    /// When the next waiting copy is due, if any waits.
    pub fn next_due(&self) -> Option<SystemTime> {
        self.items
            .iter()
            .filter(|d| d.status == Status::Queued)
            .map(|d| d.next)
            .min()
    }
    /// Records how a send went: a retryable fault waits and tries again, up to six attempts (§5).
    pub fn finish(&mut self, id: &str, result: Result<(), Fault>, now: SystemTime) {
        let Some(d) = self
            .items
            .iter_mut()
            .find(|d| d.id == id && d.status == Status::Sending)
        else {
            return;
        };
        match result {
            Ok(()) => {
                d.status = Status::Sent;
                d.reason = None;
            }
            Err(fault) => {
                let wait = RETRIES.get(d.attempts as usize - 1);
                match wait {
                    Some(wait) if fault.retryable => {
                        d.status = Status::Queued;
                        d.next = now + *wait;
                    }
                    _ => d.status = Status::Failed,
                }
                d.reason = Some(fault.code);
            }
        }
        self.trim();
    }
    /// Withholds one copy now being sent, with its reason (channel turned off, permission refused).
    pub fn withhold(&mut self, id: &str, reason: &str) {
        if let Some(d) = self
            .items
            .iter_mut()
            .find(|d| d.id == id && !d.status.finished())
        {
            d.status = Status::Withheld;
            d.reason = Some(reason.into());
        }
    }
    /// What waits goes when the channel is turned off: nobody gets a burst of old copies later (§3).
    pub fn withhold_waiting(&mut self, reason: &str) {
        for d in &mut self.items {
            if d.status == Status::Queued {
                d.status = Status::Withheld;
                d.reason = Some(reason.into());
            }
        }
    }
    pub fn withheld_in_last_hour(&self, now: SystemTime, reason: &str) -> usize {
        self.items
            .iter()
            .filter(|d| {
                d.status == Status::Withheld
                    && d.reason.as_deref() == Some(reason)
                    && now.duration_since(d.created).unwrap_or_default() < HOUR
            })
            .count()
    }
    pub fn recent(&self, count: usize) -> Vec<Delivery> {
        self.items.iter().rev().take(count).cloned().collect()
    }
    fn trim(&mut self) {
        let mut finished = self.items.iter().filter(|d| d.status.finished()).count();
        self.items.retain(|d| {
            if finished > HISTORY && d.status.finished() {
                finished -= 1;
                false
            } else {
                true
            }
        });
    }
}

/// Tells whether the main window is in front, so nothing is sent for what the person is watching.
pub type Visible = Box<dyn Fn() -> bool + Send + Sync>;

struct Shared {
    queue: Queue,
    inbox: VecDeque<Record>,
    settings: Settings,
}
/// The queue, its settings and the thread that sends.
pub struct Notifier {
    shared: Mutex<Shared>,
    wake: Condvar,
    adapter: Arc<dyn Adapter>,
    visible: Visible,
    deadline: Duration,
    running: AtomicBool,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    pub settings: Settings,
    pub permission: Permission,
    pub kinds: Vec<KindInfo>,
    pub withheld_by_limit: usize,
    pub limit_per_hour: usize,
    pub recent: Vec<Delivery>,
}
#[derive(Serialize)]
pub struct KindInfo {
    pub id: Kind,
    pub gesture: &'static str,
}
impl Notifier {
    pub fn new(settings: Settings, adapter: Arc<dyn Adapter>, visible: Visible) -> Arc<Self> {
        Arc::new(Self {
            shared: Mutex::new(Shared {
                queue: Queue::default(),
                inbox: VecDeque::new(),
                settings,
            }),
            wake: Condvar::new(),
            adapter,
            visible,
            deadline: DEADLINE,
            running: AtomicBool::new(true),
        })
    }
    /// The sending thread; it ends after [`Notifier::stop`].
    pub fn spawn(self: &Arc<Self>) -> std::io::Result<()> {
        let me = self.clone();
        std::thread::Builder::new()
            .name("curado-notify".into())
            .spawn(move || me.run())
            .map(|_| ())
    }
    pub fn stop(&self) {
        self.running.store(false, Ordering::SeqCst);
        self.wake.notify_all();
    }
    /// From [`action::Actions::on_closed`]: only hands the record on, on the action's thread.
    pub fn closed(&self, record: &Record) {
        if kind_for(&record.action, record.state).is_none() {
            return;
        }
        self.shared.lock().unwrap().inbox.push_back(record.clone());
        self.wake.notify_all();
    }
    pub fn settings(&self) -> Settings {
        self.shared.lock().unwrap().settings.clone()
    }
    /// Applies new settings. Turning the channel off withholds what waits.
    pub fn set(&self, settings: Settings) {
        let mut shared = self.shared.lock().unwrap();
        if !settings.enabled {
            shared.queue.withhold_waiting("channel_off");
        }
        shared.settings = settings;
        drop(shared);
        self.wake.notify_all();
    }
    /// Asks the system for the permission if it was never asked (§3: when the channel is turned on).
    pub fn request(&self) -> Permission {
        match self.adapter.permission() {
            Permission::NotDetermined => self.adapter.request(),
            other => other,
        }
    }
    /// «Enviar aviso de prueba»: one copy now, under the same rules as the rest.
    pub fn test(&self) -> Result<(), String> {
        let mut shared = self.shared.lock().unwrap();
        if !shared.settings.enabled {
            return Err("notifications_off: activa los avisos primero".into());
        }
        let english = shared.settings.english();
        let plan = Plan {
            version: PLAN_VERSION,
            id: TEST_ID.into(),
            title: "curado".into(),
            body: if english {
                "Notifications work."
            } else {
                "Los avisos funcionan."
            }
            .into(),
            sound: shared.settings.sound == Sound::System,
        };
        shared.queue.enqueue(plan, None, SystemTime::now());
        drop(shared);
        self.wake.notify_all();
        Ok(())
    }
    pub fn overview(&self) -> Overview {
        let shared = self.shared.lock().unwrap();
        let settings = shared.settings.clone();
        let withheld_by_limit = shared
            .queue
            .withheld_in_last_hour(SystemTime::now(), "limit");
        let recent = shared.queue.recent(5);
        drop(shared);
        Overview {
            settings,
            permission: self.adapter.permission(),
            kinds: Kind::ALL
                .iter()
                .map(|&id| KindInfo {
                    id,
                    gesture: id.gesture(),
                })
                .collect(),
            withheld_by_limit,
            limit_per_hour: LIMIT_PER_HOUR,
            recent,
        }
    }
    /// Turns ended records into copies: only when the window is not in front, the channel is on and
    /// the kind is wanted (§2, §3). A source turned off queues nothing.
    fn admit(&self, records: Vec<Record>) {
        if records.is_empty() {
            return;
        }
        let watched = (self.visible)();
        let mut shared = self.shared.lock().unwrap();
        for record in records {
            let Some(kind) = kind_for(&record.action, record.state) else {
                continue;
            };
            if watched || !shared.settings.enabled || !shared.settings.wants(kind) {
                continue;
            }
            let plan = plan_for(&record, kind, &shared.settings);
            shared.queue.enqueue(plan, Some(kind), SystemTime::now());
        }
    }
    fn run(&self) {
        while self.running.load(Ordering::SeqCst) {
            let records: Vec<Record> = self.shared.lock().unwrap().inbox.drain(..).collect();
            self.admit(records);
            let plan = self.shared.lock().unwrap().queue.due(SystemTime::now());
            if let Some(plan) = plan {
                self.send(plan);
                continue;
            }
            let shared = self.shared.lock().unwrap();
            if !shared.inbox.is_empty() {
                continue;
            }
            let wait = shared
                .queue
                .next_due()
                .and_then(|at| at.duration_since(SystemTime::now()).ok())
                .unwrap_or(Duration::from_secs(60))
                .min(Duration::from_secs(60));
            let _ = self.wake.wait_timeout(shared, wait);
        }
    }
    /// One send, with the permission checked first and the adapter bounded by its deadline (§5).
    fn send(&self, plan: Plan) {
        let id = plan.id.clone();
        if !self.shared.lock().unwrap().settings.enabled {
            self.shared
                .lock()
                .unwrap()
                .queue
                .withhold(&id, "channel_off");
            return;
        }
        let permission = match self.adapter.permission() {
            Permission::NotDetermined => self.adapter.request(),
            other => other,
        };
        let reason = match permission {
            Permission::Granted => None,
            Permission::Denied => Some("notifications_disabled"),
            Permission::NotDetermined => Some("permission_pending"),
            Permission::Unavailable => Some("unavailable"),
        };
        if let Some(reason) = reason {
            self.shared.lock().unwrap().queue.withhold(&id, reason);
            return;
        }
        let result = plan.check().and_then(|()| self.deliver(plan));
        self.shared
            .lock()
            .unwrap()
            .queue
            .finish(&id, result, SystemTime::now());
    }
    fn deliver(&self, plan: Plan) -> Result<(), Fault> {
        let (tx, rx) = mpsc::channel();
        let adapter = self.adapter.clone();
        std::thread::Builder::new()
            .name("curado-notify-adapter".into())
            .spawn(move || {
                let _ = tx.send(adapter.deliver(&plan));
            })
            .map_err(|_| Fault::retryable("adapter_unavailable"))?;
        rx.recv_timeout(self.deadline)
            .unwrap_or_else(|_| Err(Fault::retryable("adapter_timeout")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::{Actions, Unit, Warning};

    fn ended(action: &str, id: &str, outcome: Result<&str, &str>) -> Record {
        let actions = Arc::new(Actions::default());
        let seen = Arc::new(Mutex::new(None));
        let keep = seen.clone();
        actions.on_closed(Arc::new(move |r: &Record| {
            *keep.lock().unwrap() = Some(r.clone());
        }));
        let meter = actions
            .begin(id, action, "Separando Canción en stems", Unit::Work, true)
            .unwrap();
        match outcome {
            Ok(summary) => meter.complete(summary, Vec::<Warning>::new()),
            Err(message) => meter.fail("separation_failed", message, None, false),
        }
        let record = seen.lock().unwrap().clone().unwrap();
        record
    }
    fn plan(id: &str) -> Plan {
        Plan {
            version: PLAN_VERSION,
            id: format!("{ACTION_PREFIX}{id}"),
            title: "t".into(),
            body: "b".into(),
            sound: true,
        }
    }
    #[test]
    fn the_catalog_maps_each_ending_once() {
        assert_eq!(kind_for("import", State::Complete), Some(Kind::ImportDone));
        assert_eq!(
            kind_for("analyze", State::Complete),
            Some(Kind::AnalysisDone)
        );
        assert_eq!(kind_for("separate", State::Complete), Some(Kind::StemsDone));
        assert_eq!(kind_for("import", State::Failed), Some(Kind::ActionFailed));
        assert_eq!(kind_for("separate", State::Cancelled), None);
        assert_eq!(kind_for("import", State::Running), None);
        assert_eq!(kind_for("other", State::Complete), None);
        assert_eq!(Kind::ActionFailed.gesture(), "error");
        assert_eq!(Kind::StemsDone.gesture(), "success");
    }
    #[test]
    fn changing_scope_keeps_every_choice() {
        let mut s = Settings {
            off: vec![Kind::AnalysisDone],
            chosen: vec![Kind::StemsDone],
            ..Settings::default()
        };
        assert!(
            s.wants(Kind::StemsDone) && !s.wants(Kind::AnalysisDone) && s.wants(Kind::ImportDone)
        );
        s.scope = Scope::Chosen;
        assert!(s.wants(Kind::StemsDone) && !s.wants(Kind::ImportDone));
        s.scope = Scope::All;
        assert_eq!(s.off, vec![Kind::AnalysisDone]);
        assert!(!s.wants(Kind::AnalysisDone));
        s.validate().unwrap();
        let stored: Settings = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(stored, s);
    }
    #[test]
    fn untrusted_settings_are_refused() {
        let mut s = Settings::default();
        assert!(!s.enabled, "the channel starts off");
        s.off = vec![Kind::ImportDone, Kind::ImportDone];
        assert!(s.validate().is_err());
        let s = Settings {
            language: "fr".into(),
            ..Settings::default()
        };
        assert!(s.validate().is_err());
        assert!(serde_json::from_str::<Settings>(
            r#"{"version":1,"enabled":true,"scope":"all","off":["nope"],"chosen":[],"sound":"system","hideDetail":false,"language":"es"}"#
        )
        .is_err());
    }
    #[test]
    fn a_click_navigates_only_with_a_valid_identifier() {
        assert_eq!(activation("curado.action.separate-1"), Some("separate-1"));
        assert_eq!(activation("curado.action."), None);
        assert_eq!(activation("curado.action.Bad Id"), None);
        assert_eq!(activation("curado.test"), None);
        assert_eq!(activation("other.action.x"), None);
        assert_eq!(
            activation(&format!("curado.action.{}", "a".repeat(129))),
            None
        );
    }
    #[test]
    fn observed_text_is_cleaned_and_bounded() {
        assert_eq!(clean("a\u{202E}b\u{0007}c\nd", 40), "ab c d");
        assert_eq!(
            clean("falló /Users/alguien/Música/tema.flac hoy", 80),
            "falló tema.flac hoy"
        );
        assert_eq!(
            clean("C:\\Users\\x\\a.mp3 y ~/b/c.wav", 80),
            "a.mp3 y c.wav"
        );
        assert_eq!(clean("Análisis guardado ñ:", 80), "Análisis guardado ñ:");
        let long = clean(&"x".repeat(300), 10);
        assert_eq!(long.chars().count(), 10);
        assert!(long.ends_with('…'));
    }
    #[test]
    fn a_plan_says_the_fact_and_never_the_error() {
        let done = ended("separate", "separate-1", Ok("Stems de Canción listos"));
        let s = Settings::default();
        let p = plan_for(&done, Kind::StemsDone, &s);
        assert_eq!(p.id, "curado.action.separate-1");
        assert_eq!(p.title, "Stems listos");
        assert_eq!(p.body, "Stems de Canción listos");
        assert!(p.sound);
        p.check().unwrap();
        let failed = ended(
            "separate",
            "separate-2",
            Err("no se pudo leer /Users/x/a.flac"),
        );
        let p = plan_for(&failed, Kind::ActionFailed, &s);
        assert_eq!(p.body, "Separando Canción en stems");
        let hidden = Settings {
            hide_detail: true,
            language: "en".into(),
            sound: Sound::None,
            ..Settings::default()
        };
        let p = plan_for(&done, Kind::StemsDone, &hidden);
        assert_eq!(
            (p.title.as_str(), p.body.as_str(), p.sound),
            ("Stems ready", "Open curado to see it.", false)
        );
        let mut bad = p.clone();
        bad.version = 2;
        assert_eq!(bad.check(), Err(Fault::permanent("invalid_plan")));
        bad = p;
        bad.id = "curado.action.Bad Id".into();
        assert!(bad.check().is_err());
    }
    #[test]
    fn a_retry_replaces_and_the_limit_withholds() {
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
        let mut q = Queue::default();
        assert_eq!(q.enqueue(plan("a"), None, now), Status::Queued);
        assert_eq!(q.enqueue(plan("a"), None, now), Status::Queued);
        assert_eq!(q.recent(10).len(), 1, "same identifier, one copy");
        for i in 1..LIMIT_PER_HOUR {
            q.enqueue(plan(&format!("n{i}")), None, now);
        }
        assert_eq!(q.enqueue(plan("over"), None, now), Status::Withheld);
        assert_eq!(q.withheld_in_last_hour(now, "limit"), 1);
        let later = now + HOUR;
        assert_eq!(q.enqueue(plan("next-hour"), None, later), Status::Queued);
    }
    #[test]
    fn retries_wait_then_fail_and_old_copies_expire() {
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
        let mut q = Queue::default();
        q.enqueue(plan("a"), None, now);
        let mut at = now;
        for wait in RETRIES {
            assert_eq!(q.due(at).unwrap().id, "curado.action.a");
            q.finish("curado.action.a", Err(Fault::retryable("busy")), at);
            assert!(q.due(at + wait - Duration::from_secs(1)).is_none());
            at += wait;
        }
        assert!(q.due(at).is_some(), "the sixth attempt");
        q.finish("curado.action.a", Err(Fault::retryable("busy")), at);
        assert_eq!(q.recent(1)[0].status, Status::Failed);
        assert_eq!(q.recent(1)[0].attempts, 6);

        q.enqueue(plan("b"), None, now);
        assert!(q.due(now).is_some());
        q.finish(
            "curado.action.b",
            Err(Fault::permanent("invalid_plan")),
            now,
        );
        assert_eq!(q.recent(1)[0].status, Status::Failed);

        q.enqueue(plan("c"), None, now);
        assert!(q.due(now + EXPIRY).is_none());
        assert_eq!(q.recent(1)[0].status, Status::Expired);
    }

    struct Fake {
        permission: Mutex<Permission>,
        shown: Mutex<Vec<Plan>>,
        stall: bool,
    }
    impl Adapter for Fake {
        fn permission(&self) -> Permission {
            *self.permission.lock().unwrap()
        }
        fn request(&self) -> Permission {
            let mut p = self.permission.lock().unwrap();
            *p = Permission::Granted;
            *p
        }
        fn deliver(&self, plan: &Plan) -> Result<(), Fault> {
            if self.stall {
                std::thread::sleep(Duration::from_millis(300));
            }
            self.shown.lock().unwrap().push(plan.clone());
            Ok(())
        }
    }
    fn notifier(permission: Permission, visible: bool, stall: bool) -> (Arc<Notifier>, Arc<Fake>) {
        let fake = Arc::new(Fake {
            permission: Mutex::new(permission),
            shown: Mutex::default(),
            stall,
        });
        let mut n = Notifier::new(
            Settings {
                enabled: true,
                ..Settings::default()
            },
            fake.clone(),
            Box::new(move || visible),
        );
        Arc::get_mut(&mut n).unwrap().deadline = Duration::from_millis(100);
        (n, fake)
    }
    /// One pass of the sending thread, without the thread.
    fn pump(n: &Notifier) {
        let records: Vec<Record> = n.shared.lock().unwrap().inbox.drain(..).collect();
        n.admit(records);
        loop {
            let plan = n.shared.lock().unwrap().queue.due(SystemTime::now());
            let Some(plan) = plan else { break };
            n.send(plan);
        }
    }
    #[test]
    fn only_what_nobody_watches_is_sent() {
        let done = ended("separate", "separate-1", Ok("listos"));
        let (n, fake) = notifier(Permission::Granted, true, false);
        n.closed(&done);
        pump(&n);
        assert!(fake.shown.lock().unwrap().is_empty(), "window in front");
        assert!(n.overview().recent.is_empty(), "nothing queued either");

        let (n, fake) = notifier(Permission::Granted, false, false);
        n.closed(&done);
        pump(&n);
        assert_eq!(fake.shown.lock().unwrap()[0].id, "curado.action.separate-1");
        assert_eq!(n.overview().recent[0].status, Status::Sent);
    }
    #[test]
    fn a_source_turned_off_queues_nothing() {
        let done = ended("separate", "separate-1", Ok("listos"));
        let (n, fake) = notifier(Permission::Granted, false, false);
        n.set(Settings {
            enabled: true,
            off: vec![Kind::StemsDone],
            ..Settings::default()
        });
        n.closed(&done);
        pump(&n);
        n.set(Settings::default());
        n.closed(&done);
        pump(&n);
        assert!(fake.shown.lock().unwrap().is_empty());
        assert!(n.overview().recent.is_empty());
        assert!(n.test().is_err(), "the test needs the channel on");
    }
    #[test]
    fn a_refused_permission_withholds_and_says_why() {
        let done = ended("import", "import-1", Ok("3 importadas"));
        let (n, fake) = notifier(Permission::Denied, false, false);
        n.closed(&done);
        pump(&n);
        assert!(fake.shown.lock().unwrap().is_empty());
        let recent = n.overview().recent;
        assert_eq!(recent[0].status, Status::Withheld);
        assert_eq!(recent[0].reason.as_deref(), Some("notifications_disabled"));
        let (n, _) = notifier(Permission::NotDetermined, false, false);
        assert_eq!(
            n.request(),
            Permission::Granted,
            "asked once, when turned on"
        );
    }
    #[test]
    fn a_stalled_adapter_does_not_block_the_queue() {
        let (n, fake) = notifier(Permission::Granted, false, true);
        n.test().unwrap();
        pump(&n);
        let d = &n.overview().recent[0];
        assert_eq!(
            (d.status, d.reason.as_deref()),
            (Status::Queued, Some("adapter_timeout"))
        );
        std::thread::sleep(Duration::from_millis(400));
        assert_eq!(
            fake.shown.lock().unwrap().len(),
            1,
            "the late answer is not counted"
        );
    }
    #[test]
    fn turning_the_channel_off_withholds_what_waits() {
        let (n, _) = notifier(Permission::Granted, false, false);
        n.test().unwrap();
        n.set(Settings::default());
        let d = &n.overview().recent[0];
        assert_eq!(
            (d.status, d.reason.as_deref()),
            (Status::Withheld, Some("channel_off"))
        );
    }
    #[test]
    fn the_thread_sends_and_stops() {
        let (n, fake) = notifier(Permission::Granted, false, false);
        n.spawn().unwrap();
        n.closed(&ended("analyze", "analyze-1", Ok("Análisis guardado")));
        for _ in 0..100 {
            if !fake.shown.lock().unwrap().is_empty() {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        n.stop();
        assert_eq!(fake.shown.lock().unwrap()[0].title, "Análisis terminado");
    }
}
