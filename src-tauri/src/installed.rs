//! curado in the suite's list of installed apps (nu9ve-registry-v1 §10), so the suite page of the
//! controller agent can open it with its own color (nu9ve-surface-v1 §12.4).
//!
//! The record has to name an engine that answers `serve` (§10.3). curado's engine runs inside the app, so
//! its own executable answers `curado serve` before Tauri starts: a lines engine (nu9ve-engine-v1 §1) that
//! answers `engine_info` and nothing else, and never opens a window.

#[cfg(any(target_os = "macos", test))]
use std::path::Component;
#[cfg(any(not(windows), test))]
use std::path::Path;
use std::path::PathBuf;

pub const APP: &str = "curado";
/// The app's own color among the suite's (§10.1), the one the suite gave it: left-1, orange.
#[cfg(any(target_os = "macos", windows, test))]
pub const COLOR: &str = "orange";
pub const SERVE_ARG: &str = "serve";
const PROTOCOL: &str = "curado-engine/1";

/// When curado was started as its engine (`curado serve`), serves it until stdin closes and returns the exit
/// code. Checked before Tauri, so the single-instance plugin never sees that process.
pub fn serve_engine() -> Option<i32> {
    let mut args = std::env::args_os().skip(1);
    if args.next().as_deref() != Some(SERVE_ARG.as_ref()) {
        return None;
    }
    if args.next().is_some() {
        // `--profile` is not offered (`profile_arg: false`), and nothing else is a command line of §10.3.
        eprintln!("curado serve takes no arguments");
        return Some(2);
    }
    let served = serve(std::io::stdin().lock(), std::io::stdout().lock());
    Some(if served.is_ok() { 0 } else { 1 })
}

fn serve(input: impl std::io::BufRead, output: impl std::io::Write) -> std::io::Result<()> {
    let info = nu9ve_engine::EngineInfo {
        protocol: PROTOCOL,
        version: env!("CARGO_PKG_VERSION"),
        capabilities: &[],
        ported: &[],
        native: &["engine_info"],
        extra: serde_json::Map::new(),
    };
    nu9ve_engine::serve_lines(input, output, info, |request| {
        Err(nu9ve_engine::RpcError::new(
            "unknown_method",
            format!("curado does not serve {}.", request.method),
        ))
    })
}

/// The `.app` bundle an executable runs from (`<bundle>.app/Contents/MacOS/<exe>`), and the executable's
/// path inside it, `/`-separated.
#[cfg(any(not(windows), test))]
pub fn bundle_of(exe: &Path) -> Option<(PathBuf, String)> {
    let macos = exe.parent()?;
    let contents = macos.parent()?;
    let bundle = contents.parent()?;
    let name = exe.file_name()?.to_str()?;
    let is_app = bundle.extension().is_some_and(|e| e == "app");
    (macos.file_name()? == "MacOS" && contents.file_name()? == "Contents" && is_app)
        .then(|| (bundle.to_path_buf(), format!("Contents/MacOS/{name}")))
}

/// §10.2: an app counts as installed when its `.app` sits right inside `/Applications` or `~/Applications`,
/// or one folder below.
#[cfg(any(target_os = "macos", test))]
fn is_installed_location(bundle: &Path, home: Option<&Path>) -> bool {
    if bundle
        .components()
        .any(|c| !matches!(c, Component::RootDir | Component::Normal(_)))
    {
        return false;
    }
    let mut roots = vec![PathBuf::from("/Applications")];
    if let Some(home) = home.filter(|h| h.is_absolute()) {
        roots.push(home.join("Applications"));
    }
    let parent = bundle.parent();
    let grandparent = parent.and_then(Path::parent);
    roots
        .iter()
        .any(|root| parent == Some(root.as_path()) || grandparent == Some(root.as_path()))
}

/// What curado writes, or `None` when it must not write: §10.2 lets a development build or a copy outside
/// the Applications folders write only to an explicit `NU9VE_INSTALLED_DIR`.
#[cfg(any(target_os = "macos", test))]
fn record_for(
    exe: &Path,
    home: Option<&Path>,
    explicit_dir: bool,
    version: &str,
    team_id: Option<String>,
    written_at: String,
) -> Option<nu9ve_ipc::installed::Installed> {
    let (bundle, engine) = bundle_of(exe)?;
    if !explicit_dir && !is_installed_location(&bundle, home) {
        return None;
    }
    Some(nu9ve_ipc::installed::Installed {
        app: APP.into(),
        app_version: version.into(),
        bundle,
        engine,
        serve: nu9ve_ipc::installed::Serve::Lines,
        profile_arg: false,
        team_id,
        written_at,
    })
}

/// Who signed the running bundle, read from the system: `None` when it is unsigned or signed ad hoc.
#[cfg(target_os = "macos")]
fn team_id(bundle: &Path) -> Option<String> {
    let out = std::process::Command::new("/usr/bin/codesign")
        .args(["-d", "--verbose=2"])
        .arg(bundle)
        .stdin(std::process::Stdio::null())
        .output()
        .ok()?;
    String::from_utf8_lossy(&out.stderr)
        .lines()
        .find_map(|l| l.strip_prefix("TeamIdentifier="))
        .map(str::trim)
        .filter(|t| {
            t.len() == 10
                && t.bytes()
                    .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        })
        .map(str::to_owned)
}

/// Only the package installed by Windows can provide the agent and the registry
/// entry. An unpacked directory or an NSIS install must never run a sibling EXE.
#[cfg(windows)]
pub fn package() -> Option<(PathBuf, String)> {
    let exe = std::env::current_exe().ok()?.canonicalize().ok()?;
    let root = exe.parent()?;
    if exe.file_name()? != "curado.exe" || !root.join("AppxManifest.xml").is_file() {
        return None;
    }
    let publisher = nu9ve_ipc::installed::publisher_of_package(root)?.ok()?;
    Some((root.to_owned(), publisher))
}

#[cfg(any(windows, test))]
fn windows_record(
    bundle: PathBuf,
    publisher: String,
    version: String,
) -> nu9ve_ipc::installed::Installed {
    nu9ve_ipc::installed::Installed {
        app: APP.into(),
        app_version: version,
        bundle,
        engine: "curado.exe".into(),
        serve: nu9ve_ipc::installed::Serve::Lines,
        profile_arg: false,
        team_id: Some(publisher),
        written_at: nu9ve_progress::now_utc(),
    }
}

/// §10.2: at every start from the installed bundle, rewrite the record if something changed. On a thread
/// of its own, since reading the signature runs `codesign`. On Windows use the package publisher (§10.6).
pub fn publish(version: String) {
    #[cfg(target_os = "macos")]
    std::thread::Builder::new()
        .name("curado-installed".into())
        .spawn(move || {
            let Some(dir) = nu9ve_ipc::installed::default_dir() else {
                return;
            };
            let explicit = std::env::var_os(nu9ve_ipc::installed::ENV_DIR).is_some();
            let home = std::env::var_os("HOME").map(PathBuf::from);
            let Ok(exe) = std::env::current_exe().and_then(|e| e.canonicalize()) else {
                return;
            };
            let Some((bundle, _)) = bundle_of(&exe) else {
                return;
            };
            let Some(record) = record_for(
                &exe,
                home.as_deref(),
                explicit,
                &version,
                team_id(&bundle),
                nu9ve_progress::now_utc(),
            ) else {
                return;
            };
            if let Err(error) = nu9ve_ipc::installed::publish_with_color(&dir, &record, Some(COLOR))
            {
                eprintln!("curado could not publish its installed record: {error}");
            }
        })
        .map(|_| ())
        .unwrap_or_else(|error| eprintln!("curado installed record thread: {error}"));
    #[cfg(windows)]
    if let Err(e) = std::thread::Builder::new()
        .name("curado-installed".into())
        .spawn(move || {
            let Some((bundle, publisher)) = package() else {
                return;
            };
            let Some(dir) = nu9ve_ipc::installed::default_dir() else {
                return;
            };
            let record = windows_record(bundle, publisher, version);
            if let Err(error) = nu9ve_ipc::installed::publish_with_color(&dir, &record, Some(COLOR))
            {
                eprintln!("curado could not publish its installed record: {error}");
            }
        })
    {
        eprintln!("curado installed record thread: {e}");
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    let _ = version;
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn lines(input: &str) -> Vec<Value> {
        let mut out = Vec::new();
        serve(input.as_bytes(), &mut out).unwrap();
        String::from_utf8(out)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect()
    }

    #[test]
    fn packaged_engine_uses_the_package_publisher_and_lines() {
        let record = windows_record(std::env::temp_dir(), "8b124fd5admty".into(), "0.2.0".into());
        let parsed = nu9ve_ipc::installed::parse(
            "curado.json",
            &serde_json::to_vec(&record.to_json()).unwrap(),
        )
        .unwrap();
        assert_eq!(parsed.team_id, record.team_id);
        assert_eq!(parsed.engine, "curado.exe");
        assert_eq!(parsed.serve, nu9ve_ipc::installed::Serve::Lines);
        assert!(!parsed.profile_arg);
    }
    #[test]
    fn the_engine_answers_engine_info_and_refuses_the_rest() {
        let replies = lines(
            "{\"id\":\"h\",\"method\":\"engine_info\",\"params\":{}}\n\n{\"id\":7,\"method\":\"deck.play\",\"params\":{}}\n",
        );
        assert_eq!(replies.len(), 2, "the blank line has no reply");
        assert_eq!(replies[0]["id"], "h");
        assert_eq!(replies[0]["ok"], true);
        let data = &replies[0]["data"];
        assert_eq!(data["contract"], "nu9ve-engine/1");
        assert_eq!(data["protocol"], PROTOCOL);
        assert_eq!(data["native"], serde_json::json!(["engine_info"]));
        assert_eq!(data["ported"], serde_json::json!([]));
        assert_eq!(replies[1]["id"], 7);
        assert_eq!(replies[1]["ok"], false);
        assert_eq!(replies[1]["error"]["code"], "unknown_method");
    }

    #[test]
    fn the_bundle_comes_from_the_executable() {
        let (bundle, engine) =
            bundle_of(Path::new("/Applications/curado.app/Contents/MacOS/curado")).unwrap();
        assert_eq!(bundle, Path::new("/Applications/curado.app"));
        assert_eq!(engine, "Contents/MacOS/curado");
        assert!(bundle_of(Path::new("/Users/a/code/curado/target/release/curado")).is_none());
        assert!(bundle_of(Path::new("/x/curado/Contents/MacOS/curado")).is_none());
    }

    #[test]
    fn only_an_installed_copy_writes_without_an_explicit_folder() {
        let home = Path::new("/Users/a");
        let at = |exe: &str, explicit: bool| {
            record_for(
                Path::new(exe),
                Some(home),
                explicit,
                "0.1.0",
                None,
                "2026-12-14T00:00:00Z".into(),
            )
        };
        assert!(at("/Applications/curado.app/Contents/MacOS/curado", false).is_some());
        // A drive-less /Users/a is rooted but not absolute on Windows. Only an
        // absolute home may contribute a second Applications folder.
        for exe in [
            "/Users/a/Applications/curado.app/Contents/MacOS/curado",
            "/Users/a/Applications/Music/curado.app/Contents/MacOS/curado",
        ] {
            assert_eq!(at(exe, false).is_some(), cfg!(unix));
        }
        assert!(at(
            "/Applications/Music/curado.app/Contents/MacOS/curado",
            false
        )
        .is_some());
        assert!(at(
            "/Applications/Music/Sub/curado.app/Contents/MacOS/curado",
            false
        )
        .is_none());
        let build =
            "/Users/a/code/curado/target/release/bundle/macos/curado.app/Contents/MacOS/curado";
        assert!(
            at(build, false).is_none(),
            "a build folder is not installed"
        );
        assert!(
            at(build, true).is_some(),
            "an explicit folder takes any bundle"
        );
        assert!(at(
            "/Users/a/Applications/../curado.app/Contents/MacOS/curado",
            false
        )
        .is_none());
        assert!(
            at("/Users/a/code/curado/target/debug/curado", true).is_none(),
            "no bundle, no record"
        );
    }

    #[test]
    fn the_record_reads_back_with_its_color() {
        let dir = std::env::temp_dir().join(format!("curado-installed-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let record = record_for(
            Path::new("/Applications/curado.app/Contents/MacOS/curado"),
            None,
            false,
            "0.1.0",
            Some("CL6T53DD56".into()),
            "2026-12-14T00:00:00Z".into(),
        )
        .unwrap();
        let publish = |r: &nu9ve_ipc::installed::Installed| {
            nu9ve_ipc::installed::publish_with_color(&dir, r, Some(COLOR)).unwrap()
        };
        assert!(publish(&record), "first write");
        let later = nu9ve_ipc::installed::Installed {
            written_at: "2026-12-15T00:00:00Z".into(),
            ..record.clone()
        };
        assert!(
            !publish(&later),
            "only the time changed: nothing is rewritten"
        );
        let read = nu9ve_ipc::installed::read(&dir, APP)
            .unwrap()
            .unwrap()
            .unwrap();
        assert_eq!(read, record);
        assert_eq!(nu9ve_ipc::installed::color(&dir, APP), Some(COLOR));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The record curado would write for its installed copy passes a client's checks (§10.4: the engine
    /// inside the bundle, the signature and its team) and launches an engine that answers `engine_info`.
    /// `cargo test -p curado --lib installed_copy -- --ignored` after `bun run desktop:install`.
    #[cfg(target_os = "macos")]
    #[test]
    #[ignore = "needs curado installed in ~/Applications"]
    fn installed_copy_passes_the_clients_checks() {
        use std::io::{BufRead, Write};
        let home = PathBuf::from(std::env::var_os("HOME").unwrap());
        let exe = home
            .join("Applications/curado.app/Contents/MacOS/curado")
            .canonicalize()
            .unwrap();
        let (bundle, _) = bundle_of(&exe).unwrap();
        let team = team_id(&bundle);
        assert!(team.is_some(), "the installed copy is signed by a team");
        let record = record_for(
            &exe,
            Some(&home),
            false,
            "0.1.0",
            team,
            nu9ve_progress::now_utc(),
        )
        .expect("an installed location");
        let dir =
            std::env::temp_dir().join(format!("curado-installed-copy-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        nu9ve_ipc::installed::publish_with_color(&dir, &record, Some(COLOR)).unwrap();
        let found = nu9ve_ipc::installed::find(None, Some(&dir), APP, None);
        std::fs::remove_dir_all(&dir).unwrap();
        let Ok(nu9ve_ipc::installed::Found::Installed(launch)) = found else {
            panic!("not launchable: {found:?}");
        };
        assert!(launch.signed);
        let mut child = std::process::Command::new(&launch.program)
            .args(&launch.args)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let mut stdin = child.stdin.take().unwrap();
        stdin
            .write_all(b"{\"id\":1,\"method\":\"engine_info\",\"params\":{}}\n")
            .unwrap();
        drop(stdin);
        let mut line = String::new();
        std::io::BufReader::new(child.stdout.take().unwrap())
            .read_line(&mut line)
            .unwrap();
        assert!(child.wait().unwrap().success());
        let reply: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(reply["data"]["protocol"], PROTOCOL);
    }
}
