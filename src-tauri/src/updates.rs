//! Whether there is a newer curado, and what the window says about it (nu9ve-updates-v1, ADR-079). The pinned
//! `nu9ve-updates` reads the public releases on GitHub and keeps the state; this decides which copy asks alone,
//! runs the question on a thread of its own, and holds what the interface shows. The words are in
//! `src/lib/updates.ts`. Nothing here downloads or installs a version.

use nu9ve_updates::{now, Answer, AvailableRelease, Checker, GitHubFeed, Machine};
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

/// Where a person downloads curado. Fixed: nothing the feed answers can change where the button leads.
const DOWNLOADS: &str = "https://github.com/nu9ve/curado/releases";

type Feed = Box<dyn Fn() -> Answer + Send + Sync>;
type Open = Box<dyn Fn(&str) -> Result<(), String> + Send + Sync>;
type Changed = Box<dyn Fn(View) + Send + Sync>;

/// How a check the person asked for ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Said {
    Available,
    Latest,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Release {
    version: String,
    /// `YYYY-MM-DD`.
    build_date: String,
}

impl From<&AvailableRelease> for Release {
    fn from(release: &AvailableRelease) -> Self {
        Self {
            version: release.version.clone(),
            build_date: release.build_date.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    installed: String,
    /// The newer version known, also when it was skipped or put off.
    available: Option<Release>,
    /// Whether the window announces it without being asked.
    announced: bool,
    automatic: bool,
    /// A check the person asked for is under way.
    checking: bool,
    said: Option<Said>,
}

/// A button of the notice or of Settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Step {
    Read,
    Check,
    Download,
    Later,
    Skip,
    Close,
    AskAlone,
    NeverAskAlone,
}

struct State {
    checker: Checker,
    /// A request is under way, whoever asked.
    asking: bool,
    /// The person waits for its answer.
    wanted: bool,
    said: Option<Said>,
    shown: Option<View>,
}

pub struct Updates {
    installed: String,
    state: Mutex<State>,
    feed: Feed,
    open: Open,
    changed: Changed,
}

impl Updates {
    /// For the tests of the rest of the app: no network, no file and no browser.
    #[cfg(test)]
    pub fn silent() -> Arc<Self> {
        Self::with(
            "0.0.0".into(),
            None,
            false,
            Box::new(|| Answer::Failed),
            Box::new(|_| Ok(())),
            Box::new(|_| {}),
        )
    }

    /// `version` is the app's own; an installed Windows package knows a longer one.
    pub fn new(version: &str, data_dir: &Path, changed: Changed) -> Arc<Self> {
        let exe = std::env::current_exe().and_then(|exe| exe.canonicalize());
        let (installed, released) = installed(exe.ok(), version);
        let feed = GitHubFeed::new("nu9ve", "curado", "curado", Machine::current());
        Self::with(
            installed,
            Some(data_dir.join("updates.json")),
            released,
            Box::new(move || feed.fetch()),
            Box::new(open_page),
            changed,
        )
    }

    fn with(
        installed: String,
        file: Option<PathBuf>,
        asks_alone: bool,
        feed: Feed,
        open: Open,
        changed: Changed,
    ) -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new(State {
                checker: Checker::new(&installed, file, asks_alone),
                asking: false,
                wanted: false,
                said: None,
                shown: None,
            }),
            installed,
            feed,
            open,
            changed,
        })
    }

    /// At launch and whenever the window comes back to the front: asks once a day at most.
    pub fn look(self: &Arc<Self>) {
        let asks = {
            let mut state = self.state.lock().unwrap();
            let asks = !state.asking && state.checker.start_if_due(now());
            state.asking |= asks;
            asks
        };
        // «Después» may have run out since the last look.
        self.tell();
        if asks {
            self.ask();
        }
    }

    /// The menu and the button in Settings: always asks, and always ends saying something.
    pub fn check(self: &Arc<Self>) {
        let asks = {
            let mut state = self.state.lock().unwrap();
            state.wanted = true;
            state.said = None;
            !std::mem::replace(&mut state.asking, true)
        };
        self.tell();
        if asks {
            self.ask();
        }
    }

    pub fn step(self: &Arc<Self>, step: Step) -> Result<View, String> {
        match step {
            Step::Read => {}
            Step::Check => self.check(),
            Step::Download => {
                (self.open)(DOWNLOADS)?;
                self.answer(|checker| checker.later(now()));
            }
            Step::Later => self.answer(|checker| checker.later(now())),
            Step::Skip => self.answer(Checker::skip),
            Step::Close => self.answer(|_| {}),
            Step::AskAlone | Step::NeverAskAlone => {
                let mut state = self.state.lock().unwrap();
                state.checker.set_automatic(step == Step::AskAlone);
            }
        }
        self.tell();
        Ok(self.view(&self.state.lock().unwrap()))
    }

    /// The person answered the notice, so what it said goes away.
    fn answer(&self, edit: impl FnOnce(&mut Checker)) {
        let mut state = self.state.lock().unwrap();
        edit(&mut state.checker);
        state.said = None;
    }

    /// One question at a time, on its own thread: it waits for the network and never holds the lock meanwhile.
    fn ask(self: &Arc<Self>) {
        let this = self.clone();
        let asked = std::thread::Builder::new()
            .name("curado-updates".into())
            .spawn(move || {
                let answer = (this.feed)();
                this.finish(&answer);
            });
        if asked.is_err() {
            self.finish(&Answer::Failed);
        }
    }

    fn finish(&self, answer: &Answer) {
        {
            let mut state = self.state.lock().unwrap();
            state.checker.finish(answer, now());
            state.asking = false;
            if std::mem::take(&mut state.wanted) {
                state.said = Some(match answer {
                    Answer::Failed => Said::Failed,
                    _ if state.checker.available().is_some() => Said::Available,
                    _ => Said::Latest,
                });
            }
        }
        self.tell();
    }

    fn view(&self, state: &State) -> View {
        View {
            installed: self.installed.clone(),
            available: state.checker.available().map(Release::from),
            announced: state.checker.notice(now()).is_some(),
            automatic: state.checker.state().automatic,
            checking: state.wanted,
            said: state.said,
        }
    }

    /// Tells the window, only when something it shows changed.
    fn tell(&self) {
        let view = {
            let mut state = self.state.lock().unwrap();
            let view = self.view(&state);
            if state.shown.as_ref() == Some(&view) {
                return;
            }
            state.shown = Some(view.clone());
            view
        };
        (self.changed)(view);
    }
}

/// The version this copy compares, and whether it is a released one. Only an app bundle or an installed Windows
/// package asks by itself: a development run is a test copy (§3).
fn installed(exe: Option<PathBuf>, version: &str) -> (String, bool) {
    let Some(exe) = exe else {
        return (version.to_owned(), false);
    };
    if let Some(package) = exe
        .parent()
        .and_then(|folder| folder.file_name()?.to_str())
        .and_then(package_version)
    {
        return (package.to_owned(), true);
    }
    let bundled = crate::installed::bundle_of(&exe).is_some();
    (version.to_owned(), bundled && !cfg!(debug_assertions))
}

/// The four figures of an installed MSIX, which its manifest on GitHub has and the app's own version lacks (§1.1).
/// Windows names the folder after the package: `studio.curado.player_0.3.0.9_x64__<publisher>`.
fn package_version(folder: &str) -> Option<&str> {
    let version = folder
        .strip_prefix("studio.curado.player_")?
        .split('_')
        .next()?;
    (version.split('.').count() == 4 && nu9ve_updates::ReleaseVersion::parse(version).is_some())
        .then_some(version)
}

/// Opens the fixed page in the person's browser.
fn open_page(address: &str) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    let mut command = std::process::Command::new("/usr/bin/open");
    #[cfg(windows)]
    let mut command = {
        let root = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
        let mut command =
            std::process::Command::new(PathBuf::from(root).join(r"System32\rundll32.exe"));
        command.arg("url.dll,FileProtocolHandler");
        command
    };
    #[cfg(not(any(target_os = "macos", windows)))]
    let mut command = std::process::Command::new("xdg-open");
    command
        .arg(address)
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("No se pudo abrir {address}: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::{channel, Receiver, Sender};
    use std::time::Duration;

    struct Bench {
        updates: Arc<Updates>,
        answers: Sender<Answer>,
        views: Receiver<View>,
        opened: Receiver<String>,
    }

    fn bench(file: Option<PathBuf>, asks_alone: bool) -> Bench {
        let (answers, next) = channel();
        let (show, views) = channel();
        let (open, opened) = channel();
        let next = Mutex::new(next);
        let updates = Updates::with(
            "0.3.0".into(),
            file,
            asks_alone,
            Box::new(move || next.lock().unwrap().recv().unwrap_or(Answer::Failed)),
            Box::new(move |page| open.send(page.to_owned()).map_err(|e| e.to_string())),
            Box::new(move |view| {
                let _ = show.send(view);
            }),
        );
        Bench {
            updates,
            answers,
            views,
            opened,
        }
    }

    impl Bench {
        fn next(&self) -> View {
            self.views
                .recv_timeout(Duration::from_secs(10))
                .expect("the window is told")
        }
        fn quiet(&self) -> bool {
            self.views.recv_timeout(Duration::from_millis(100)).is_err()
        }
    }

    fn newest(version: &str) -> Answer {
        Answer::Newest(Some(AvailableRelease {
            version: version.into(),
            build_date: "2027-02-01".into(),
        }))
    }

    #[test]
    fn a_newer_version_is_announced_alone_and_an_equal_one_says_nothing() {
        let bench = bench(None, true);
        bench.answers.send(newest("0.3.0")).unwrap();
        bench.updates.look();
        assert!(!bench.next().announced);
        // The answer is in once another request may start; the day has not passed, so none does.
        while bench.updates.state.lock().unwrap().asking {
            std::thread::yield_now();
        }
        assert!(bench.quiet());

        let bench = self::bench(None, true);
        bench.answers.send(newest("0.4.0")).unwrap();
        bench.updates.look();
        assert!(!bench.next().announced);
        let view = bench.next();
        assert!(view.announced);
        assert_eq!(view.said, None);
        assert_eq!(view.available.unwrap().version, "0.4.0");
        bench.updates.look();
        assert!(!bench.updates.state.lock().unwrap().asking);
    }

    #[test]
    fn a_failure_is_silent_alone_and_said_to_the_person_who_asked() {
        let bench = bench(None, true);
        bench.answers.send(Answer::Failed).unwrap();
        bench.updates.look();
        bench.next();
        while bench.updates.state.lock().unwrap().asking {
            std::thread::yield_now();
        }
        assert!(bench.quiet());
        for (answer, said) in [
            (Answer::Failed, Said::Failed),
            (Answer::Newest(None), Said::Latest),
            (newest("0.2.0"), Said::Latest),
            (newest("0.3.1"), Said::Available),
        ] {
            bench.updates.check();
            let waiting = bench.next();
            assert!(waiting.checking && waiting.said.is_none());
            bench.answers.send(answer).unwrap();
            let view = bench.next();
            assert!(!view.checking);
            assert_eq!(view.said, Some(said));
        }
    }

    #[test]
    fn a_person_who_asks_during_a_check_gets_its_answer() {
        let bench = bench(None, true);
        bench.updates.look();
        bench.next();
        bench.updates.check();
        assert!(bench.next().checking);
        bench.answers.send(Answer::Newest(None)).unwrap();
        assert_eq!(bench.next().said, Some(Said::Latest));
        // One request served both: a second one would be waiting for an answer.
        assert!(!bench.updates.state.lock().unwrap().asking);
    }

    #[test]
    fn later_skip_and_the_setting_are_kept_on_this_machine() {
        let folder = std::env::temp_dir().join(format!("curado-updates-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        let file = folder.join("updates.json");
        let found = bench(Some(file.clone()), true);
        found.answers.send(newest("0.4.0")).unwrap();
        found.updates.check();
        while found.next().said.is_none() {}
        let view = found.updates.step(Step::Later).unwrap();
        assert!(!view.announced && view.said.is_none() && view.available.is_some());

        let again = bench(Some(file.clone()), true);
        assert!(!again.updates.step(Step::Read).unwrap().announced);
        // Asked for, it is told again even after «Después».
        again.answers.send(newest("0.5.0")).unwrap();
        again.updates.check();
        while again.next().said != Some(Said::Available) {}
        assert!(again.updates.step(Step::Read).unwrap().announced);
        assert!(!again.updates.step(Step::Skip).unwrap().announced);
        assert!(!again.updates.step(Step::NeverAskAlone).unwrap().automatic);

        let last = bench(Some(file), true);
        let view = last.updates.step(Step::Read).unwrap();
        assert!(!view.announced && !view.automatic);
        last.updates.look();
        assert!(!last.updates.state.lock().unwrap().asking);
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn downloading_opens_the_fixed_page_and_nothing_else() {
        let bench = bench(None, true);
        bench.answers.send(newest("0.4.0")).unwrap();
        bench.updates.check();
        while bench.next().said.is_none() {}
        let view = bench.updates.step(Step::Download).unwrap();
        assert!(!view.announced);
        assert_eq!(bench.opened.try_recv().unwrap(), DOWNLOADS);
        assert!(bench.opened.try_recv().is_err());
    }

    #[test]
    fn a_test_copy_never_asks_alone() {
        let bench = bench(None, false);
        bench.updates.look();
        assert!(!bench.updates.state.lock().unwrap().asking);
        // This very test runs outside a bundle.
        assert!(!installed(std::env::current_exe().ok(), "0.3.0").1);
    }

    #[test]
    fn a_windows_package_compares_its_four_figures() {
        assert_eq!(
            package_version("studio.curado.player_0.3.0.9_x64__8wekyb3d8bbwe"),
            Some("0.3.0.9")
        );
        for other in [
            "release",
            "studio.curado.player_0.3.0_x64__a",
            "other_0.3.0.9_x64__a",
            "studio.curado.player_",
        ] {
            assert_eq!(package_version(other), None, "{other}");
        }
        let exe = PathBuf::from("/WindowsApps/studio.curado.player_0.3.0.9_x64__a/curado.exe");
        assert_eq!(installed(Some(exe), "0.3.0"), ("0.3.0.9".into(), true));
    }
}
