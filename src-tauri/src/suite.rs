//! The suite page of the nu9ve agent (nu9ve-surface-v1 §12.3, ADR-056): the actions it may send curado
//! with `via: "suite"`, when curado connects to the agent for them, and the start hidden that the agent
//! asks for with `open -g -j`.
//!
//! Two actions, a proof of concept the maintainer chose: play a playlist in order, or shuffled. Each
//! takes the playlist's name as its text argument and starts the player queue, as the library's queue
//! button does, without a dialog.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// The app's name in the suite registry and in `suite.app.action` (registry §2).
pub const APP: &str = "curado";
/// Plays a playlist from its first track.
pub const PLAY: &str = "playlist.play";
/// Plays a playlist in a new random order each time.
pub const SHUFFLE: &str = "playlist.shuffle";
/// The queue repeats the playlist: the suite page starts music to listen to, not a set that ends.
pub const REPEAT: &str = "all";
/// A queue longer than this is refused, as `play_queue` refuses it.
pub const MAX_QUEUE: usize = 2000;

/// What a suite action asks curado to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Playlist {
    pub name: String,
    pub shuffle: bool,
}

/// Where an action from the agent goes.
#[derive(Debug, PartialEq, Eq)]
pub enum Route {
    /// A press on curado's own grid page (`via` `page` or `zone`): the grid resolves it by its control.
    Grid,
    /// An action of the suite page, carried out like the tray's items.
    Suite(Playlist),
    /// A suite action curado does not know or whose argument does not read: dropped, never sent to the
    /// grid, since its control is a control of the suite page, not of curado's.
    Ignore,
}

/// How curado is connected to the agent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Link {
    /// Not connected.
    None,
    /// For the grid: curado's map is on and the agent gives it a page.
    Grid,
    /// Only for the suite page's actions: the map file says `"enabled": false`, so the agent opens no
    /// device for curado and gives it no page (§8).
    SuiteOnly,
}

/// §8: curado connects for its grid when the grid is on and has a preset, and otherwise only when an
/// enabled suite page sends it actions. Without the agent's folder or the controllers folder, never.
pub fn link(grid_on: bool, has_preset: bool, suite_sends: bool, reachable: bool) -> Link {
    match (reachable, grid_on && has_preset, suite_sends) {
        (false, _, _) => Link::None,
        (true, true, _) => Link::Grid,
        (true, false, true) => Link::SuiteOnly,
        (true, false, false) => Link::None,
    }
}

/// Reads one action from the agent.
pub fn route(via: &str, action: &str, argument: Option<&str>) -> Route {
    if via != "suite" {
        return Route::Grid;
    }
    let shuffle = match action {
        PLAY => false,
        SHUFFLE => true,
        _ => return Route::Ignore,
    };
    match argument.map(str::trim).filter(|n| !n.is_empty()) {
        Some(name) => Route::Suite(Playlist {
            name: name.to_string(),
            shuffle,
        }),
        None => Route::Ignore,
    }
}

/// The text of an argument; an object argument is not one of these actions'.
pub fn text(argument: Option<&nu9ve_surface::Argument>) -> Option<&str> {
    match argument {
        Some(nu9ve_surface::Argument::Text(t)) => Some(t),
        _ => None,
    }
}

/// The two actions curado declares for the suite page. Plain triggers (no `momentary`): the suite page
/// sends a single press without `value` (§12.3). Their argument is free text, the playlist's name.
pub fn catalog() -> Vec<nu9ve_surface::Item> {
    vec![
        nu9ve_surface::Item::trigger(PLAY, "Reproducir playlist", "playlist"),
        nu9ve_surface::Item::trigger(SHUFFLE, "Reproducir playlist en aleatorio", "playlist"),
    ]
}

/// The playlist a name means: the first, by id, whose name is that text, else the first whose name is
/// that text ignoring case. Names are not unique in the library.
pub fn find(playlists: &[(i64, String)], name: &str) -> Option<i64> {
    let name = name.trim();
    playlists
        .iter()
        .find(|(_, n)| n.trim() == name)
        .or_else(|| {
            let lower = name.to_lowercase();
            playlists
                .iter()
                .find(|(_, n)| n.trim().to_lowercase() == lower)
        })
        .map(|(id, _)| *id)
}

/// The queue for a playlist: its tracks in order, or shuffled with `seed`. An empty or oversized one is
/// refused with the reason, in Spanish, as the interface shows queue errors.
pub fn queue(mut tracks: Vec<u64>, shuffle: bool, seed: u64) -> Result<Vec<u64>, String> {
    if tracks.is_empty() {
        return Err("La playlist no tiene pistas".into());
    }
    if tracks.len() > MAX_QUEUE {
        return Err(format!("La playlist pasa de {MAX_QUEUE} pistas"));
    }
    if shuffle {
        shuffle_tracks(&mut tracks, seed);
    }
    Ok(tracks)
}

pub fn shuffle_tracks(tracks: &mut [u64], seed: u64) {
    // Fisher–Yates with xorshift64*. Only the playback order depends on this.
    let mut state = seed | 1;
    for i in (1..tracks.len()).rev() {
        state ^= state >> 12;
        state ^= state << 25;
        state ^= state >> 27;
        let r = state.wrapping_mul(0x2545_f491_4f6c_dd1d);
        tracks.swap(i, (r % (i as u64 + 1)) as usize);
    }
}

/// A seed that changes from one press to the next.
pub fn seed() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x9e37_79b9_7f4a_7c15)
}

/// The agent opened curado hidden (`open -g -j`, §12.3): it says `"hidden": true` in its `hello` until
/// its window opens.
static START_HIDDEN: AtomicBool = AtomicBool::new(false);

pub fn set_start_hidden(hidden: bool) {
    START_HIDDEN.store(hidden, Ordering::Relaxed);
}

pub fn start_hidden() -> bool {
    START_HIDDEN.load(Ordering::Relaxed)
}

/// Windows activates the package with exactly this flag for a suite action.
/// The single-instance plugin includes the executable in argv.
pub fn background(args: impl IntoIterator<Item = impl AsRef<std::ffi::OsStr>>) -> bool {
    let mut args = args.into_iter().skip(1);
    args.next()
        .is_some_and(|arg| arg.as_ref() == "--background")
        && args.next().is_none()
}

/// Whether the suite launched curado hidden. Read when launching finishes: `NSApp.isHidden` is `true` after
/// `open -g -j` and `false` after an open to the front (macos-app-v1 §8). Windows uses the explicit activation flag.
pub fn launched_hidden() -> bool {
    #[cfg(target_os = "macos")]
    {
        use objc2::runtime::AnyObject;
        use objc2::{class, msg_send};
        // SAFETY: called on the main thread from Tauri's setup; `sharedApplication` exists by then and
        // `isHidden` is a plain BOOL getter.
        unsafe {
            let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
            if app.is_null() {
                return false;
            }
            let hidden: bool = msg_send![app, isHidden];
            hidden
        }
    }
    #[cfg(windows)]
    {
        background(std::env::args_os())
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_background_activation_stays_hidden() {
        assert!(background(["curado.exe", "--background"]));
        assert!(!background(["curado.exe"]));
        assert!(!background(["curado.exe", "serve"]));
        assert!(!background(["curado.exe", "--background", "extra"]));
    }
    #[test]
    fn curado_connects_for_its_grid_or_only_for_the_suite_page() {
        assert_eq!(link(true, true, false, true), Link::Grid);
        assert_eq!(link(true, true, true, true), Link::Grid);
        // The grid off, or no preset: only when the suite page sends curado actions.
        assert_eq!(link(false, true, true, true), Link::SuiteOnly);
        assert_eq!(link(true, false, true, true), Link::SuiteOnly);
        assert_eq!(link(false, true, false, true), Link::None);
        assert_eq!(link(false, false, false, true), Link::None);
        // Without the agent's folder or the controllers folder, never.
        assert_eq!(link(true, true, true, false), Link::None);
        assert_eq!(link(false, false, true, false), Link::None);
    }

    #[test]
    fn the_link_follows_suite_json() {
        let page = |enabled: &str, app: &str| {
            format!(
                r#"{{"schemaVersion":1,"suitePage":{{{enabled}"devices":[{{"match":"Launchpad Pro","mappings":[
                {{"control":"pad-8-8","action":"suite.app.action","argument":{{"app":"{app}","action":"playlist.play","argument":"Domingo"}}}}]}}]}}}}"#
            )
        };
        let sends = |json: String| nu9ve_surface::suite_link::sends_actions(APP, json.as_bytes());
        assert!(sends(page("", APP)));
        assert!(sends(page(r#""enabled":true,"#, APP)));
        assert!(!sends(page(r#""enabled":false,"#, APP)));
        assert!(!sends(page("", "recorder")));
    }

    #[test]
    fn suite_actions_go_to_the_queue_and_page_actions_to_the_grid() {
        assert_eq!(
            route("suite", PLAY, Some("Domingo")),
            Route::Suite(Playlist {
                name: "Domingo".into(),
                shuffle: false
            })
        );
        assert_eq!(
            route("suite", SHUFFLE, Some("  Correr ")),
            Route::Suite(Playlist {
                name: "Correr".into(),
                shuffle: true
            })
        );
        // The grid's own presses keep their path, whatever their action.
        assert_eq!(route("page", "deck.play", None), Route::Grid);
        assert_eq!(route("zone", PLAY, Some("Domingo")), Route::Grid);
        // A suite action curado does not know, or without a name, never reaches the grid.
        assert_eq!(route("suite", "deck.play", None), Route::Ignore);
        assert_eq!(route("suite", PLAY, None), Route::Ignore);
        assert_eq!(route("suite", SHUFFLE, Some("   ")), Route::Ignore);
    }

    #[test]
    fn only_a_text_argument_names_a_playlist() {
        use nu9ve_surface::Argument;
        assert_eq!(
            text(Some(&Argument::Text("Domingo".into()))),
            Some("Domingo")
        );
        assert_eq!(text(Some(&Argument::Object(Default::default()))), None);
        assert_eq!(text(None), None);
    }

    #[test]
    fn the_catalog_has_both_actions_as_plain_triggers() {
        let items = catalog();
        let ids: Vec<&str> = items.iter().map(|i| i.id.as_str()).collect();
        assert_eq!(ids, [PLAY, SHUFFLE]);
        assert!(items.iter().all(|i| !i.momentary));
    }

    #[test]
    fn a_name_finds_the_first_playlist_exactly_then_ignoring_case() {
        let lists = vec![
            (1, "Set".to_string()),
            (2, "domingo".to_string()),
            (3, "Domingo".to_string()),
            (4, "Domingo".to_string()),
        ];
        assert_eq!(find(&lists, "Domingo"), Some(3));
        assert_eq!(find(&lists, "DOMINGO"), Some(2));
        assert_eq!(find(&lists, " Set "), Some(1));
        assert_eq!(find(&lists, "Lunes"), None);
    }

    #[test]
    fn the_queue_keeps_the_order_or_shuffles_every_track_once() {
        let tracks: Vec<u64> = (1..=50).collect();
        assert_eq!(queue(tracks.clone(), false, 7).unwrap(), tracks);
        let a = queue(tracks.clone(), true, 7).unwrap();
        let b = queue(tracks.clone(), true, 8).unwrap();
        assert_ne!(a, tracks);
        assert_ne!(a, b);
        assert_eq!(a, queue(tracks.clone(), true, 7).unwrap());
        let mut sorted = a.clone();
        sorted.sort();
        assert_eq!(sorted, tracks);
        assert!(queue(Vec::new(), true, 1).is_err());
        assert!(queue(vec![1; MAX_QUEUE + 1], false, 1).is_err());
        assert_eq!(queue(vec![9], true, 1).unwrap(), [9]);
    }
}
