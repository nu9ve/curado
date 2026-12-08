//! System notifications when a long action ends unseen (vendor/nu9ve-core/contracts/nu9ve-notifications-v1.md).
//!
//! curado has no separate engine process: the action records live in this process (action.rs), so the
//! queue does too (§1 lets an app without a long-lived engine publish from the client while it keeps the
//! rules of identity, limits and click). The in-app record is the truth; a notification is a copy that may
//! fail, be withheld or expire without anything being lost.
//!
//! The queue, its limits, retries and expiry, the plan, the cleaning of observed text and the platform
//! adapters are the pinned `nu9ve-notify` (ADR-048). curado keeps what it tells (the catalog, [`Kind`]),
//! the person's choices ([`Settings`]), the words of each copy ([`plan_for`]), which identifiers are its
//! own ([`activation`]) and the thread that sends ([`Notifier`]).
use crate::action::{self, Record, State};
use nu9ve_notify::{send_next, Gate, Queue};
pub use nu9ve_notify::{Adapter, Delivery, Fault, Permission, Plan};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, SystemTime};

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
    /// The catalog's name, as Settings and a delivery carry it (the same as its JSON).
    pub fn name(self) -> &'static str {
        match self {
            Kind::ImportDone => "import_done",
            Kind::AnalysisDone => "analysis_done",
            Kind::StemsDone => "stems_done",
            Kind::ActionFailed => "action_failed",
        }
    }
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

/// The progress id behind a notification's identifier, if it is one of ours: the click is validated
/// before it navigates (§4). Anything else opens the app without navigating.
pub fn activation(id: &str) -> Option<&str> {
    nu9ve_notify::activation(id, ACTION_PREFIX, action::valid_id)
}
/// curado's rule for a plan's identifier, on top of the contract's (§8): an action's or the test's.
fn ours(id: &str) -> bool {
    id == TEST_ID || activation(id).is_some()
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
        nu9ve_notify::clean(fact, 200)
    };
    Plan::new(
        format!("{ACTION_PREFIX}{}", record.progress_id),
        kind.title(english),
        if body.is_empty() { "—".into() } else { body },
        settings.sound == Sound::System,
    )
}

/// The system's adapter behind curado's identifier rule: a plan that names nothing of curado's fails as
/// `invalid_plan` (permanent) without reaching the system.
struct Ours(Arc<dyn Adapter>);
impl Adapter for Ours {
    fn permission(&self) -> Permission {
        self.0.permission()
    }
    fn request(&self) -> Permission {
        self.0.request()
    }
    fn deliver(&self, plan: &Plan) -> Result<(), Fault> {
        if !ours(&plan.id) {
            return Err(Fault::permanent("invalid_plan"));
        }
        self.0.deliver(plan)
    }
}

/// Tells whether the main window is in front, so nothing is sent for what the person is watching.
pub type Visible = Box<dyn Fn() -> bool + Send + Sync>;

/// What reaches the sending thread. Lock order: this, then the queue; never the other way.
struct Inbox {
    records: VecDeque<Record>,
    settings: Settings,
}
/// The queue, its settings and the thread that sends.
pub struct Notifier {
    inbox: Mutex<Inbox>,
    queue: Mutex<Queue>,
    /// Waits on `inbox`: whatever wakes the thread changes something under that lock first.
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
            inbox: Mutex::new(Inbox {
                records: VecDeque::new(),
                settings,
            }),
            // The contract's limits: 30 an hour, 12 h expiry, retries at 30 s … 30 min, 100 kept.
            queue: Mutex::new(Queue::default()),
            wake: Condvar::new(),
            adapter: Arc::new(Ours(adapter)),
            visible,
            deadline: nu9ve_notify::DEADLINE,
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
        let _inbox = self.inbox.lock().unwrap();
        self.wake.notify_all();
    }
    /// From [`action::Actions::on_closed`]: only hands the record on, on the action's thread.
    pub fn closed(&self, record: &Record) {
        if kind_for(&record.action, record.state).is_none() {
            return;
        }
        self.inbox.lock().unwrap().records.push_back(record.clone());
        self.wake.notify_all();
    }
    pub fn settings(&self) -> Settings {
        self.inbox.lock().unwrap().settings.clone()
    }
    /// Applies new settings. Turning the channel off withholds what waits.
    pub fn set(&self, settings: Settings) {
        let mut inbox = self.inbox.lock().unwrap();
        if !settings.enabled {
            self.queue.lock().unwrap().withhold_waiting("channel_off");
        }
        inbox.settings = settings;
        drop(inbox);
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
        let inbox = self.inbox.lock().unwrap();
        if !inbox.settings.enabled {
            return Err("notifications_off: activa los avisos primero".into());
        }
        let body = if inbox.settings.english() {
            "Notifications work."
        } else {
            "Los avisos funcionan."
        };
        let plan = Plan::new(
            TEST_ID,
            "curado",
            body,
            inbox.settings.sound == Sound::System,
        );
        self.queue
            .lock()
            .unwrap()
            .enqueue(plan, None, SystemTime::now());
        drop(inbox);
        self.wake.notify_all();
        Ok(())
    }
    pub fn overview(&self) -> Overview {
        let settings = self.settings();
        let queue = self.queue.lock().unwrap();
        let withheld_by_limit = queue.withheld_in_window(SystemTime::now(), "limit");
        let limit_per_hour = queue.limits().per_window;
        let recent = queue.recent(5);
        drop(queue);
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
            limit_per_hour,
            recent,
        }
    }
    /// Turns ended records into copies: only when the channel is on, the kind is wanted and the window
    /// is not in front (§2, §3). A source turned off queues nothing.
    fn admit(&self, records: Vec<Record>) {
        if records.is_empty() {
            return;
        }
        let frontmost = (self.visible)();
        let inbox = self.inbox.lock().unwrap();
        let mut queue = self.queue.lock().unwrap();
        for record in records {
            let Some(kind) = kind_for(&record.action, record.state) else {
                continue;
            };
            let gate = Gate {
                enabled: inbox.settings.enabled,
                wanted: inbox.settings.wants(kind),
                frontmost,
            };
            let plan = plan_for(&record, kind, &inbox.settings);
            queue.offer(plan, Some(kind.name()), gate, SystemTime::now());
        }
    }
    /// One pass: what arrived, then one send (the permission first, the adapter bounded by its deadline).
    /// Returns whether something was sent or withheld.
    fn pass(&self) -> bool {
        let records: Vec<Record> = self.inbox.lock().unwrap().records.drain(..).collect();
        self.admit(records);
        send_next(&self.queue, &self.adapter, self.deadline, SystemTime::now).is_some()
    }
    fn run(&self) {
        while self.running.load(Ordering::SeqCst) {
            if self.pass() {
                continue;
            }
            let inbox = self.inbox.lock().unwrap();
            if !inbox.records.is_empty() || !self.running.load(Ordering::SeqCst) {
                continue;
            }
            let wait = self
                .queue
                .lock()
                .unwrap()
                .next_due()
                .and_then(|at| at.duration_since(SystemTime::now()).ok())
                .unwrap_or(Duration::from_secs(60))
                .min(Duration::from_secs(60));
            let _ = self.wake.wait_timeout(inbox, wait);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::{Actions, Unit, Warning};
    use nu9ve_notify::Status;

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
        for kind in Kind::ALL {
            assert_eq!(serde_json::to_value(kind).unwrap(), kind.name());
        }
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
        assert!(ours("curado.test") && ours("curado.action.import-1"));
        assert!(!ours("curado.action.Bad Id") && !ours("other.test"));
    }
    #[test]
    fn a_plan_says_the_fact_and_never_the_error() {
        let done = ended(
            "separate",
            "separate-1",
            Ok("Stems de /Users/alguien/Música/Canción.flac listos"),
        );
        let s = Settings::default();
        let p = plan_for(&done, Kind::StemsDone, &s);
        assert_eq!(p.id, "curado.action.separate-1");
        assert_eq!(p.title, "Stems listos");
        assert_eq!(p.body, "Stems de Canción.flac listos", "no full path");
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
    /// The sending thread's passes until nothing is due, without the thread.
    fn pump(n: &Notifier) {
        while n.pass() {}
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
        let overview = n.overview();
        assert_eq!(overview.recent[0].status, Status::Sent);
        assert_eq!(overview.recent[0].kind.as_deref(), Some("stems_done"));
        assert_eq!(overview.limit_per_hour, 30);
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
    fn an_identifier_that_is_not_ours_never_reaches_the_system() {
        let (n, fake) = notifier(Permission::Granted, false, false);
        n.queue.lock().unwrap().enqueue(
            Plan::new("curado.action.Bad Id", "t", "b", false),
            None,
            SystemTime::now(),
        );
        pump(&n);
        assert!(fake.shown.lock().unwrap().is_empty());
        let d = &n.overview().recent[0];
        assert_eq!(
            (d.status, d.reason.as_deref()),
            (Status::Failed, Some("invalid_plan"))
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
