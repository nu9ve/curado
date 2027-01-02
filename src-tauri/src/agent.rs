//! The suite's agent, offered at first use (nu9ve-agent-v1 §3.2, ADR-057). curado.app carries the `nu9ve`
//! binary; this runs its orders (`agent install --by curado [--auto]`, `agent state`, `agent start`) and
//! keeps what the interface shows. A port of `AgentOffer` of the core's `Nu9veAgentOffer`, which is SwiftUI
//! for macOS 15: same phases, same moments, and the words in `src/lib/agent-offer.ts`.
//!
//! It never installs by itself and decides nothing the contract leaves to the binary. The binary is built
//! from the same pinned core (0.15.0 or later), so `ask_install` already means an official, installed copy.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Duration,
};

/// Where the binary sits inside `curado.app` (scripts/sign-local.ts puts it there).
#[cfg(not(windows))]
const HELPER: &str = "Contents/Helpers/nu9ve";
/// An installer waits up to 60 s for another one and then stops the old agent (§4). Past this curado stops
/// waiting, and the installer is left to finish: stopping it halfway would be worse.
const TIMEOUT: Duration = Duration::from_secs(180);

/// The person's answer, kept in curado's settings under [`SETTING`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Answer {
    Declined,
    Accepted,
}
pub const SETTING: &str = "agent-offer";

/// Why the binary gave no answer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case", tag = "why", content = "words")]
pub enum Failure {
    NotRunnable,
    TimedOut,
    BadReply,
    /// It ended with an error; its own words.
    Refused(String),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case", tag = "is", content = "detail")]
pub enum Phase {
    /// Not asked yet, or this build carries no agent.
    Unknown,
    /// No agent: it can be activated.
    Offered,
    /// No agent, and this copy of curado may not install it: §3.1's reason.
    Unavailable(String),
    Installing,
    /// Just activated from here.
    Activated,
    Failed(Failure),
    /// There is an agent; `running` and `outdated` say more.
    Present,
}

/// What the interface draws.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub phase: Phase,
    /// The sheet is wanted; the interface shows it as soon as it may.
    pub presented: bool,
    /// `--auto` updated the agent in this launch: Settings says it once.
    pub updated: Option<String>,
    /// The agent curado carries has the account module (`cloud`).
    pub carries_account: bool,
    /// §5, from the last `agent state`: `absent`, `installed` (it does not run), `running` or `outdated`.
    pub state: Option<String>,
}

/// What the interface asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Step {
    /// The view as it is, running nothing.
    Read,
    /// Whether there is an agent, only looking.
    Look,
    /// Right before the sheet opens, maybe long after launch: whether there is still something to offer.
    MayOpen,
    /// «Activar», and «Actualizar» of an outdated one.
    Activate,
    /// «Arrancar» (§5): the installed agent, through the system; never the bundled copy.
    Start,
    /// «Ahora no».
    Decline,
    /// Closes a sheet with nothing left to answer.
    Close,
    /// Settings said that the agent was updated.
    Seen,
}

type Runner = Box<dyn Fn(&[&str]) -> Result<Value, Failure> + Send + Sync>;
type Save = Box<dyn Fn(Answer) + Send + Sync>;
type Changed = Box<dyn Fn(View) + Send + Sync>;

struct State {
    view: View,
    answer: Option<Answer>,
    /// `--auto` said this copy may offer it.
    may_install: bool,
}

pub struct Offer {
    /// `None` when this build carries no agent (`tauri dev`, unpackaged Windows builds, Linux): nothing is ever offered.
    runner: Option<Runner>,
    save: Save,
    changed: Changed,
    state: Mutex<State>,
}

impl Offer {
    pub fn new(
        runner: Option<Runner>,
        answer: Option<Answer>,
        save: Save,
        changed: Changed,
    ) -> Self {
        Self {
            runner,
            save,
            changed,
            state: Mutex::new(State {
                view: View {
                    phase: Phase::Unknown,
                    presented: false,
                    updated: None,
                    carries_account: false,
                    state: None,
                },
                answer,
                may_install: false,
            }),
        }
    }

    pub fn view(&self) -> View {
        self.state.lock().unwrap().view.clone()
    }

    /// The binary decides whether an update or a first-use offer is allowed.
    /// Never log arguments, paths, stderr or the answer from the person.
    pub fn launch_logged(&self, dir: &std::path::Path) {
        use std::io::Write;
        self.startup(&[0, 10, 60, 300], std::thread::sleep, |reason| {
            let path = dir.join("agent-auto.log");
            let truncate = std::fs::metadata(&path).is_ok_and(|f| f.len() > 64 * 1024);
            if let Ok(mut log) = std::fs::OpenOptions::new()
                .create(true)
                .write(true)
                .append(!truncate)
                .truncate(truncate)
                .open(path)
            {
                let _ = writeln!(log, "{} {reason}", nu9ve_progress::now_utc());
            }
        });
    }

    fn startup(&self, delays: &[u64], wait: impl Fn(Duration), log: impl Fn(&str)) {
        if self.runner.is_none() {
            return;
        }
        for &delay in delays {
            if delay > 0 {
                wait(Duration::from_secs(delay));
                if matches!(
                    self.view().phase,
                    Phase::Installing | Phase::Activated | Phase::Offered
                ) {
                    break;
                }
            }
            match self.check() {
                Err(_) => log("no_reply"),
                Ok(reason)
                    if matches!(
                        reason.as_str(),
                        "not_in_app"
                            | "app_elsewhere"
                            | "unsigned"
                            | "team_not_suite"
                            | "team_mismatch"
                    ) =>
                {
                    log(&reason)
                }
                Ok(_) => {
                    self.change(|s| {
                        s.view.presented =
                            s.view.phase == Phase::Offered && s.may_install && s.answer.is_none()
                    });
                    break;
                }
            }
        }
    }

    #[cfg(test)]
    fn launch(&self) {
        self.startup(&[0], |_| {}, |_| {});
    }

    /// Carries out one step. It may block for as long as the binary does.
    pub fn step(&self, step: Step) -> View {
        if self.runner.is_some() {
            match step {
                Step::Read => {}
                Step::Look => self.look(),
                Step::MayOpen => self.may_open(),
                Step::Activate => self.activate(),
                Step::Start => self.start_installed(),
                Step::Decline => {
                    if self.installing() {
                        return self.view();
                    }
                    (self.save)(Answer::Declined);
                    self.change(|s| {
                        s.answer = Some(Answer::Declined);
                        s.view.presented = false;
                    });
                }
                Step::Close => self.change(|s| s.view.presented = false),
                Step::Seen => self.change(|s| s.view.updated = None),
            }
        }
        self.view()
    }

    fn look(&self) {
        if self.installing() {
            return;
        }
        match self.has_agent() {
            Some(true) => self.settle(Phase::Present),
            Some(false) => {
                // With no agent, `--auto` installs nothing: it says whether this copy may offer it.
                if matches!(
                    self.view().phase,
                    Phase::Unknown | Phase::Present | Phase::Activated
                ) {
                    self.refresh();
                }
            }
            None => self.refresh(),
        }
    }

    fn may_open(&self) {
        let view = self.view();
        // The result of an «Activar» whose sheet went away still shows.
        if !view.presented || matches!(view.phase, Phase::Installing | Phase::Activated) {
            return;
        }
        // Another app may have installed it since launch.
        if self.has_agent() == Some(true) {
            self.settle(Phase::Present);
            self.change(|s| {
                if s.view.phase == Phase::Present {
                    s.view.presented = false;
                }
            });
        }
    }

    fn activate(&self) {
        let outdated = self.view().state.as_deref() == Some("outdated");
        if !outdated && !self.state.lock().unwrap().may_install {
            if matches!(self.view().phase, Phase::Installing | Phase::Activated) {
                return;
            }
            self.refresh();
            if self.view().phase != Phase::Offered {
                return;
            }
        }
        // One at a time: whoever sets the phase installs.
        let mut mine = false;
        self.change(|s| {
            mine = s.view.phase != Phase::Installing;
            s.view.phase = Phase::Installing;
        });
        if !mine {
            return;
        }
        let done = self.run(&["agent", "install", "--by", crate::installed::APP]);
        let phase = match done {
            // `keep`: another app installed it in the meantime.
            Ok(reply)
                if matches!(
                    reply["action"].as_str(),
                    Some("install" | "update" | "keep")
                ) =>
            {
                Phase::Activated
            }
            Ok(_) => Phase::Failed(Failure::BadReply),
            Err(failure) => Phase::Failed(failure),
        };
        let accepted = phase == Phase::Activated;
        if accepted {
            (self.save)(Answer::Accepted);
        }
        self.change(|s| {
            s.view.phase = phase;
            if accepted {
                s.answer = Some(Answer::Accepted);
                s.may_install = false;
                s.view.state = None;
            }
        });
    }

    fn start_installed(&self) {
        if self.installing() {
            return;
        }
        match self.run(&["agent", "start"]) {
            Ok(_) => {
                self.has_agent();
            }
            Err(failure) => self.settle(Phase::Failed(failure)),
        }
    }

    /// `agent state`, which changes nothing; `None` without an answer.
    fn has_agent(&self) -> Option<bool> {
        let reply = self.run(&["agent", "state"]).ok()?;
        let state = reply["state"].as_str()?.to_owned();
        let there = state != "absent";
        self.change(|s| s.view.state = Some(state));
        Some(there)
    }

    fn refresh(&self) {
        if self.installing() {
            return;
        }
        if let Err(failure) = self.check() {
            self.settle(Phase::Failed(failure));
        }
    }

    /// `--auto`: updates an older agent, installs none, and says what it did or why not.
    fn check(&self) -> Result<String, Failure> {
        let reply = self.run(&["agent", "install", "--by", crate::installed::APP, "--auto"])?;
        let auto = reply["auto"].as_str().ok_or(Failure::BadReply)?;
        let installed = !reply["installed"].is_null();
        let phase = match auto {
            "update" | "keep" => Phase::Present,
            // Any other reason leaves an installed agent as it was: it is there.
            _ if installed => Phase::Present,
            // `qa` offers it in Settings, never by itself: `launch` asks for `ask_install`.
            "ask_install" | "qa" => Phase::Offered,
            "unsupported" if cfg!(windows) => Phase::Offered,
            reason => Phase::Unavailable(reason.into()),
        };
        self.settle(phase);
        self.change(|s| {
            s.may_install = auto == "ask_install" && s.view.phase == Phase::Offered;
            s.view.carries_account = reply["bundled"]["build"]
                .as_str()
                .or(reply["build"].as_str())
                == Some("cloud");
            if auto == "update" {
                s.view.updated = reply["version"].as_str().map(str::to_owned);
            }
        });
        Ok(auto.to_owned())
    }

    fn installing(&self) -> bool {
        self.state.lock().unwrap().view.phase == Phase::Installing
    }

    /// An answer that arrives while installing is old, and the agent just activated here keeps its «Listo».
    fn settle(&self, phase: Phase) {
        self.change(|s| {
            let keep = s.view.phase == Phase::Installing
                || (s.view.phase == Phase::Activated && phase == Phase::Present);
            if !keep {
                s.may_install &= phase == Phase::Offered;
                s.view.phase = phase;
            }
        });
    }

    fn change(&self, edit: impl FnOnce(&mut State)) {
        let after = {
            let mut state = self.state.lock().unwrap();
            let before = state.view.clone();
            edit(&mut state);
            (state.view != before).then(|| state.view.clone())
        };
        if let Some(view) = after {
            (self.changed)(view);
        }
    }

    fn run(&self, arguments: &[&str]) -> Result<Value, Failure> {
        self.runner.as_ref().ok_or(Failure::NotRunnable)?(arguments)
    }
}

/// The agent inside the running app bundle or installed MSIX, or `None` in a build that carries none.
pub fn bundled() -> Option<PathBuf> {
    #[cfg(windows)]
    let binary = crate::installed::package()?.0.join("nu9ve.exe");
    #[cfg(not(windows))]
    let binary = {
        let exe = std::env::current_exe().ok()?.canonicalize().ok()?;
        let (bundle, _) = crate::installed::bundle_of(&exe)?;
        bundle.join(HELPER)
    };
    std::fs::symlink_metadata(&binary)
        .ok()?
        .is_file()
        .then_some(binary)
}

/// Runs the binary with curado's own environment plus `extra`. In QA that environment names the agent's four
/// folders (`NU9VE_AGENT_DIR`, `NU9VE_ENGINES_DIR`, `NU9VE_INSTALLED_DIR`, `NU9VE_DEVICE_FILE`).
pub fn runner(binary: PathBuf, extra: Vec<(&'static str, PathBuf)>) -> Runner {
    Box::new(move |arguments| {
        let mut command = std::process::Command::new(&binary);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000); // CREATE_NO_WINDOW
        }
        command
            .args(arguments)
            .envs(extra.iter().map(|(name, value)| (name, value)))
            .stdin(std::process::Stdio::null());
        let (send, receive) = std::sync::mpsc::channel();
        std::thread::Builder::new()
            .name("curado-agent-order".into())
            .spawn(move || send.send(command.output()))
            .map_err(|_| Failure::NotRunnable)?;
        let output = receive
            .recv_timeout(TIMEOUT)
            .map_err(|_| Failure::TimedOut)?
            .map_err(|_| Failure::NotRunnable)?;
        if !output.status.success() {
            let words = String::from_utf8_lossy(&output.stderr);
            let words = words.trim();
            let words = words.strip_prefix("nu9ve agent: ").unwrap_or(words);
            return Err(Failure::Refused(words.chars().take(300).collect()));
        }
        serde_json::from_slice(&output.stdout).map_err(|_| Failure::BadReply)
    })
}

pub type Shared = Arc<Offer>;

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::collections::VecDeque;

    /// An agent that answers each order from a script, and what was asked and saved.
    struct World {
        offer: Offer,
        asked: Arc<Mutex<Vec<String>>>,
        saved: Arc<Mutex<Vec<Answer>>>,
    }
    fn world(answer: Option<Answer>, script: Vec<(&str, Result<Value, Failure>)>) -> World {
        let asked = Arc::new(Mutex::new(Vec::new()));
        let saved = Arc::new(Mutex::new(Vec::new()));
        let script: Mutex<VecDeque<(String, Result<Value, Failure>)>> =
            Mutex::new(script.into_iter().map(|(o, r)| (o.into(), r)).collect());
        let (orders, answers) = (asked.clone(), saved.clone());
        let runner: Runner = Box::new(move |arguments| {
            let order = arguments.join(" ");
            orders.lock().unwrap().push(order.clone());
            let (expected, reply) = script.lock().unwrap().pop_front().expect("another order");
            assert_eq!(order, expected);
            reply
        });
        let offer = Offer::new(
            Some(runner),
            answer,
            Box::new(move |a| answers.lock().unwrap().push(a)),
            Box::new(|_| {}),
        );
        World {
            offer,
            asked,
            saved,
        }
    }
    const AUTO: &str = "agent install --by curado --auto";
    const INSTALL: &str = "agent install --by curado";
    const STATE: &str = "agent state";
    fn auto(reason: &str) -> Result<Value, Failure> {
        Ok(json!({"auto": reason, "action": "keep", "installed": null,
            "bundled": {"version": "0.15.1", "build": "public"}}))
    }
    fn state(state: &str) -> Result<Value, Failure> {
        Ok(json!({ "state": state }))
    }

    #[test]
    fn startup_retries_are_limited_and_never_install_without_an_answer() {
        let w = world(
            None,
            vec![
                (AUTO, Err(Failure::BadReply)),
                (AUTO, auto("unsigned")),
                (AUTO, auto("not_in_app")),
                (AUTO, auto("ask_install")),
            ],
        );
        let delays = Mutex::new(Vec::new());
        let log = Mutex::new(Vec::new());
        w.offer.startup(
            &[0, 10, 60, 300],
            |d| delays.lock().unwrap().push(d.as_secs()),
            |r| log.lock().unwrap().push(r.to_owned()),
        );
        assert_eq!(*delays.lock().unwrap(), [10, 60, 300]);
        assert_eq!(*log.lock().unwrap(), ["no_reply", "unsigned", "not_in_app"]);
        assert!(w.offer.view().presented);
        assert!(w.saved.lock().unwrap().is_empty());
    }
    #[test]
    fn verification_retries_even_when_an_older_agent_exists() {
        let w = world(
            None,
            vec![
                (
                    AUTO,
                    Ok(json!({"auto":"unsigned","installed":{"version":"0.18.0"}})),
                ),
                (AUTO, Ok(json!({"auto":"update","version":"0.26.1"}))),
            ],
        );
        w.offer
            .startup(&[0, 10], |_| {}, |r| assert_eq!(r, "unsigned"));
        let view = w.offer.view();
        assert_eq!(view.updated.as_deref(), Some("0.26.1"));
        assert!(!view.presented);
    }

    #[test]
    fn without_an_agent_the_sheet_shows_once_and_activating_installs() {
        let w = world(
            None,
            vec![
                (AUTO, auto("ask_install")),
                (STATE, state("absent")),
                (
                    INSTALL,
                    Ok(json!({"action": "install", "version": "0.15.1"})),
                ),
            ],
        );
        w.offer.launch();
        assert!(w.offer.view().presented);
        assert!(w.offer.step(Step::MayOpen).presented);
        let done = w.offer.step(Step::Activate);
        assert_eq!(done.phase, Phase::Activated);
        assert!(done.presented, "the result shows in the same sheet");
        assert_eq!(*w.saved.lock().unwrap(), [Answer::Accepted]);
        // A second press installs nothing more.
        w.offer.step(Step::Activate);
        assert_eq!(w.asked.lock().unwrap().len(), 3);
        assert!(!w.offer.step(Step::Close).presented);
    }

    #[test]
    fn not_now_is_remembered_and_settings_still_offers_it() {
        let w = world(None, vec![(AUTO, auto("ask_install"))]);
        w.offer.launch();
        assert!(!w.offer.step(Step::Decline).presented);
        assert_eq!(*w.saved.lock().unwrap(), [Answer::Declined]);
        let next = world(
            Some(Answer::Declined),
            vec![(AUTO, auto("ask_install")), (STATE, state("absent"))],
        );
        next.offer.launch();
        let view = next.offer.step(Step::Look);
        assert!(!view.presented);
        assert_eq!(view.phase, Phase::Offered);
    }

    #[test]
    fn closing_without_an_answer_answers_nothing() {
        let w = world(None, vec![(AUTO, auto("ask_install"))]);
        w.offer.launch();
        w.offer.step(Step::Close);
        assert!(w.saved.lock().unwrap().is_empty());
    }

    #[test]
    fn a_copy_that_may_not_install_says_why_and_never_shows_the_sheet() {
        let w = world(
            None,
            vec![(AUTO, auto("app_elsewhere")), (AUTO, auto("app_elsewhere"))],
        );
        w.offer.launch();
        let view = w.offer.step(Step::Activate);
        assert!(!view.presented);
        assert_eq!(view.phase, Phase::Unavailable("app_elsewhere".into()));
    }

    #[test]
    fn qa_never_shows_the_sheet_and_installs_only_when_asked() {
        let w = world(
            None,
            vec![
                (AUTO, auto("qa")),
                (AUTO, auto("qa")),
                (
                    INSTALL,
                    Ok(json!({"action": "install", "version": "0.15.1"})),
                ),
            ],
        );
        w.offer.launch();
        assert!(!w.offer.view().presented);
        assert_eq!(w.offer.step(Step::Activate).phase, Phase::Activated);
    }

    #[test]
    fn an_installed_agent_is_left_alone_or_updated_by_auto() {
        let kept = world(
            None,
            vec![(
                AUTO,
                Ok(json!({"auto": "app_elsewhere", "action": "keep",
                    "installed": {"version": "0.15.0", "build": "public"}})),
            )],
        );
        kept.offer.launch();
        assert_eq!(kept.offer.view().phase, Phase::Present);
        let updated = world(
            None,
            vec![(
                AUTO,
                Ok(json!({"auto": "update", "action": "update", "version": "0.15.1"})),
            )],
        );
        updated.offer.launch();
        let view = updated.offer.view();
        assert_eq!(view.updated.as_deref(), Some("0.15.1"));
        assert!(!view.presented);
        assert_eq!(updated.offer.step(Step::Seen).updated, None);
    }

    #[test]
    fn another_app_that_installed_it_first_leaves_no_sheet() {
        let w = world(
            None,
            vec![(AUTO, auto("ask_install")), (STATE, state("running"))],
        );
        w.offer.launch();
        let view = w.offer.step(Step::MayOpen);
        assert!(!view.presented);
        assert_eq!(view.phase, Phase::Present);
    }

    #[test]
    fn a_failure_shows_its_reason_and_can_be_tried_again() {
        let refused = Failure::Refused("sin permiso".into());
        let w = world(
            None,
            vec![
                (AUTO, auto("ask_install")),
                (INSTALL, Err(refused.clone())),
                (INSTALL, Ok(json!({"action": "keep"}))),
            ],
        );
        w.offer.launch();
        assert_eq!(w.offer.step(Step::Activate).phase, Phase::Failed(refused));
        assert_eq!(w.offer.step(Step::Activate).phase, Phase::Activated);
    }

    #[test]
    fn a_silent_launch_failure_shows_nothing() {
        let w = world(None, vec![(AUTO, Err(Failure::NotRunnable))]);
        w.offer.launch();
        assert_eq!(w.offer.view().phase, Phase::Unknown);
        assert!(!w.offer.view().presented);
    }

    #[test]
    fn an_agent_that_does_not_run_is_started_through_the_system() {
        let w = world(
            None,
            vec![
                (STATE, state("installed")),
                ("agent start", Ok(json!({"started": true}))),
                (STATE, state("running")),
            ],
        );
        assert_eq!(w.offer.step(Step::Look).state.as_deref(), Some("installed"));
        let view = w.offer.step(Step::Start);
        assert_eq!(view.state.as_deref(), Some("running"));
        assert_eq!(view.phase, Phase::Present);
    }

    #[test]
    fn an_outdated_agent_is_updated_from_settings() {
        let w = world(
            None,
            vec![
                (STATE, state("outdated")),
                (
                    INSTALL,
                    Ok(json!({"action": "update", "version": "0.15.1"})),
                ),
            ],
        );
        w.offer.step(Step::Look);
        assert_eq!(w.offer.step(Step::Activate).phase, Phase::Activated);
    }

    #[test]
    fn a_build_without_the_binary_offers_nothing() {
        let offer = Offer::new(None, None, Box::new(|_| panic!()), Box::new(|_| panic!()));
        offer.launch();
        for step in [Step::Look, Step::Activate, Step::Start, Step::Decline] {
            assert_eq!(offer.step(step).phase, Phase::Unknown);
        }
    }

    /// The agent inside the built bundle, with its four folders in a temporary one: never the person's.
    /// `cargo test -p curado --lib bundled_agent -- --ignored` after `bun run desktop:build`.
    #[cfg(target_os = "macos")]
    #[test]
    #[ignore = "needs the bundle of bun run desktop:build"]
    fn bundled_agent_installs_into_temporary_folders() {
        let binary = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../target/release/bundle/macos/curado.app")
            .join(HELPER);
        let folder = std::env::temp_dir().join(format!("curado-agent-qa-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        let folders = vec![
            ("NU9VE_AGENT_DIR", folder.join("agent")),
            ("NU9VE_ENGINES_DIR", folder.join("engines")),
            ("NU9VE_INSTALLED_DIR", folder.join("installed")),
            ("NU9VE_DEVICE_FILE", folder.join("device.json")),
        ];
        let offer = Offer::new(
            Some(runner(binary, folders)),
            None,
            Box::new(|_| {}),
            Box::new(|_| {}),
        );
        offer.launch();
        let before = offer.view();
        let looked = offer.step(Step::Look);
        let activated = offer.step(Step::Activate);
        let after = offer.step(Step::Look);
        let binary = folder.join("agent/nu9ve").is_file();
        let record = std::fs::read_to_string(folder.join("agent/agent.json")).unwrap_or_default();
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!((before.phase, before.presented), (Phase::Offered, false));
        assert_eq!(looked.state.as_deref(), Some("absent"));
        assert_eq!(activated.phase, Phase::Activated);
        assert!(binary);
        assert!(record.contains("\"installed_by\":\"curado\""), "{record}");
        assert_eq!(after.state.as_deref(), Some("installed"));
    }
}
