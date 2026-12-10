//! "Clear on close": what to erase when Godri quits (opt-in, off by default). This module is the
//! pure part: the plan, the marker that survives a clear that did not finish, and the rules for
//! who may clear. The WebView2 call lives in `webview2_ext`, the wiring in `main`.
//!
//! Order of events, so nothing races:
//! 1. On quit the plan is written to `pending-clear.json` BEFORE anything is erased.
//! 2. The async WebView2 clear runs; the app waits for it, at most `WAIT_AT_EXIT`.
//! 3. Done: the Godri files are erased and the marker is removed. Timed out: the marker stays.
//! 4. On the next start, with a marker present, the clear runs (and finishes, at most
//!    `WAIT_AT_START`) before the session is restored or any tab is created.
//!
//! Only the Godri profile is touched: the WebView2 profile of this app, and files under its own
//! data folder. Servo tabs keep no profile on disk (default `ServoBuilder`, no config directory),
//! so there is nothing of theirs to clear; their cookies and storage live in memory and end with
//! the process.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::store;

const MARKER: &str = "pending-clear.json";
/// How long quitting waits for WebView2 to finish clearing.
pub const WAIT_AT_EXIT: Duration = Duration::from_secs(6);
/// How long a start waits for a leftover clear before it gives up and skips the session restore.
pub const WAIT_AT_START: Duration = Duration::from_secs(20);

/// What the user chose to erase. Every field is off until the user turns it on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Plan {
    pub cookies: bool,
    pub cache: bool,
    /// Godri's own history (and the site-reuse memory), plus the engine's browsing history.
    pub history: bool,
    /// Local storage, IndexedDB, service workers and the like.
    pub site_data: bool,
    /// The remembered site permissions. Never part of any other choice.
    pub permissions: bool,
}

impl Plan {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// Which WebView2 data kinds a plan covers (`COREWEBVIEW2_BROWSING_DATA_KINDS` bit flags).
/// Passwords, autofill, download history and settings are never in the list.
pub fn engine_kinds(plan: &Plan) -> i32 {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_BROWSING_DATA_KINDS_BROWSING_HISTORY as HISTORY, COREWEBVIEW2_BROWSING_DATA_KINDS_CACHE_STORAGE as CACHE_STORAGE,
        COREWEBVIEW2_BROWSING_DATA_KINDS_COOKIES as COOKIES, COREWEBVIEW2_BROWSING_DATA_KINDS_DISK_CACHE as DISK_CACHE,
        COREWEBVIEW2_BROWSING_DATA_KINDS_FILE_SYSTEMS as FILE_SYSTEMS, COREWEBVIEW2_BROWSING_DATA_KINDS_INDEXED_DB as INDEXED_DB,
        COREWEBVIEW2_BROWSING_DATA_KINDS_LOCAL_STORAGE as LOCAL_STORAGE, COREWEBVIEW2_BROWSING_DATA_KINDS_SERVICE_WORKERS as SERVICE_WORKERS,
        COREWEBVIEW2_BROWSING_DATA_KINDS_WEB_SQL as WEB_SQL,
    };
    let mut kinds = 0;
    if plan.cookies {
        kinds |= COOKIES.0;
    }
    if plan.cache {
        kinds |= DISK_CACHE.0 | CACHE_STORAGE.0;
    }
    if plan.history {
        kinds |= HISTORY.0;
    }
    if plan.site_data {
        kinds |= FILE_SYSTEMS.0 | INDEXED_DB.0 | LOCAL_STORAGE.0 | WEB_SQL.0 | SERVICE_WORKERS.0;
    }
    kinds
}

/// What a start does about a clear a previous run left unfinished.
#[derive(Debug, PartialEq, Eq)]
pub enum StartAction {
    /// Nothing pending.
    Normal,
    /// Clear this first, before the session is restored or any tab exists.
    ClearFirst(Plan),
    /// Something is pending but another Godri is running on this profile: leave it alone (a
    /// clear would wipe that one's pages) and let the marker wait for a start with no other.
    Wait,
}

pub fn at_start_in(marker: &Path, first_instance: bool) -> StartAction {
    match (pending_in(marker), first_instance) {
        (None, _) => StartAction::Normal,
        (Some(plan), true) => StartAction::ClearFirst(plan),
        (Some(_), false) => StartAction::Wait,
    }
}

/// May this process clear at exit? Not while another Godri runs on the same profile.
pub fn may_clear(first_instance: bool) -> bool {
    first_instance
}

/// Writes the marker (atomically). Called before anything is erased.
pub fn mark_pending_in(marker: &Path, plan: &Plan) {
    if let Ok(bytes) = serde_json::to_vec(plan) {
        if let Some(dir) = marker.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = store::write_atomic(marker, &bytes);
    }
}

/// The plan a previous run left unfinished. A missing, empty or corrupt marker is nothing (a
/// corrupt one is set aside, not deleted).
pub fn pending_in(marker: &Path) -> Option<Plan> {
    let text = std::fs::read_to_string(marker).ok()?;
    match serde_json::from_str::<Plan>(&text) {
        Ok(plan) => Some(plan).filter(|p| !p.is_empty()),
        Err(_) => {
            store::set_aside(marker);
            None
        }
    }
}

/// Removes the marker once everything in it was erased.
pub fn mark_done_in(marker: &Path) {
    let _ = std::fs::remove_file(marker);
}

/// After the exit-time clear: finished means the marker goes; timed out means it stays.
pub fn after_exit_in(marker: &Path, finished: bool) {
    if finished {
        mark_done_in(marker);
    }
}

/// Path of the marker in the Godri data folder.
pub fn marker_path() -> Option<PathBuf> {
    store::path(MARKER)
}

/// Erases the Godri files a plan names, under `dir` (each with its `.corrupt` and `.tmp` copies).
/// `history` takes everything that records where the user went: the history file, the site-reuse
/// memory, the last session (`session.json`, whose tabs are not restored afterwards) and the
/// engine choices learned per site. `permissions` takes the permission file and nothing else.
/// Kept on purpose, because the user made or asked for them: bookmarks, notes, the reading list,
/// named sessions, tile layouts, web panels, per-site zoom and settings, the tab-grouping model and
/// the agent audit log (`agent.log`). Never touches anything outside `dir`.
pub fn erase_files_in(dir: &Path, plan: &Plan) {
    let mut names: Vec<&str> = Vec::new();
    if plan.history {
        names.extend(["history.json", crate::reuse::FILE_NAME, crate::session::FILE, crate::rules::FILE]);
    }
    if plan.permissions {
        names.push(crate::permissions::FILE);
    }
    for name in names {
        crate::reuse::erase_at(&dir.join(name));
    }
}

/// `erase_files_in` on the Godri data folder.
pub fn erase_files(plan: &Plan) {
    if let Some(dir) = store::data_dir() {
        erase_files_in(&dir, plan);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;
    use serde_json::json;

    #[test]
    fn off_by_default_and_when_nothing_is_chosen() {
        assert_eq!(Settings::default().clear_on_close(), None);
        let on_but_empty = Settings::from_value(json!({"clearOnClose": {"enabled": true}})).unwrap();
        assert_eq!(on_but_empty.clear_on_close(), None);
        let chosen_but_off = Settings::from_value(json!({"clearOnClose": {"enabled": false, "cookies": true}})).unwrap();
        assert_eq!(chosen_but_off.clear_on_close(), None);
        let not_a_bool = Settings::from_value(json!({"clearOnClose": {"enabled": "yes", "cookies": true}})).unwrap();
        assert_eq!(not_a_bool.clear_on_close(), None);
    }

    #[test]
    fn the_plan_holds_only_what_was_chosen() {
        let s = Settings::from_value(json!({"clearOnClose": {"enabled": true, "cookies": true, "siteData": true}})).unwrap();
        let plan = s.clear_on_close().unwrap();
        assert!(plan.cookies && plan.site_data);
        assert!(!plan.cache && !plan.history && !plan.permissions);
    }

    #[test]
    fn permissions_are_never_implied_by_another_choice() {
        let all_but = Plan { cookies: true, cache: true, history: true, site_data: true, permissions: false };
        assert!(!all_but.permissions);
        let only_permissions = Plan { permissions: true, ..Plan::default() };
        assert_eq!(engine_kinds(&only_permissions), 0);
    }

    #[test]
    fn engine_kinds_never_include_passwords_autofill_or_downloads() {
        use webview2_com::Microsoft::Web::WebView2::Win32::*;
        let everything = Plan { cookies: true, cache: true, history: true, site_data: true, permissions: true };
        let kinds = engine_kinds(&everything);
        for forbidden in [
            COREWEBVIEW2_BROWSING_DATA_KINDS_PASSWORD_AUTOSAVE.0,
            COREWEBVIEW2_BROWSING_DATA_KINDS_GENERAL_AUTOFILL.0,
            COREWEBVIEW2_BROWSING_DATA_KINDS_DOWNLOAD_HISTORY.0,
            COREWEBVIEW2_BROWSING_DATA_KINDS_SETTINGS.0,
            COREWEBVIEW2_BROWSING_DATA_KINDS_ALL_PROFILE.0,
        ] {
            assert_eq!(kinds & forbidden, 0, "bit {forbidden} must stay out");
        }
        assert_ne!(kinds & COREWEBVIEW2_BROWSING_DATA_KINDS_COOKIES.0, 0);
    }

    const ALL_FILES: [&str; 12] = [
        "history.json", "site-reuse.json", "session.json", "engine-rules.json", "permissions.json", "bookmarks.json", "notes.json", "reading.json", "sessions.json", "tilelayouts.json", "webpanels.json", "site_prefs.json",
    ];

    /// A data folder with every file (and a `.corrupt` and `.tmp` copy of each) present.
    fn full_folder(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("tandem-erase-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for name in ALL_FILES.into_iter().chain(["groups.json", "agent.log", "settings.json"]) {
            for suffix in ["", ".corrupt", ".tmp"] {
                std::fs::write(dir.join(format!("{name}{suffix}")), "https://secret.example/").unwrap();
            }
        }
        dir
    }

    fn left(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        names.sort();
        names
    }

    #[test]
    fn history_takes_the_session_and_every_leftover_copy() {
        let dir = full_folder("history");
        erase_files_in(&dir, &Plan { history: true, ..Plan::default() });
        let kept = left(&dir);
        for gone in ["history.json", "site-reuse.json", "session.json", "engine-rules.json"] {
            assert!(!kept.iter().any(|n| n.starts_with(gone)), "{gone} must go, with its .tmp and .corrupt");
        }
        for stay in ["permissions.json", "bookmarks.json", "notes.json", "reading.json", "sessions.json", "tilelayouts.json", "webpanels.json", "site_prefs.json", "groups.json", "agent.log", "settings.json"] {
            assert!(kept.contains(&stay.to_string()), "{stay} must stay");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn permissions_take_only_their_own_file() {
        let dir = full_folder("perm");
        erase_files_in(&dir, &Plan { permissions: true, ..Plan::default() });
        let kept = left(&dir);
        assert!(!kept.iter().any(|n| n.starts_with("permissions.json")));
        assert!(kept.contains(&"session.json".to_string()) && kept.contains(&"history.json".to_string()));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn cookies_cache_and_site_data_touch_no_godri_file() {
        let dir = full_folder("engine-only");
        let before = left(&dir);
        erase_files_in(&dir, &Plan { cookies: true, cache: true, site_data: true, ..Plan::default() });
        assert_eq!(left(&dir), before);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    fn temp_marker(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("tandem-clear-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir.join("pending-clear.json")
    }

    #[test]
    fn a_clear_that_timed_out_runs_first_on_the_next_start() {
        let marker = temp_marker("timeout");
        let plan = Plan { cookies: true, cache: true, ..Plan::default() };
        mark_pending_in(&marker, &plan);
        after_exit_in(&marker, false); // timed out: the marker must stay
        assert_eq!(at_start_in(&marker, true), StartAction::ClearFirst(plan));
        mark_done_in(&marker); // the start finished it
        assert_eq!(at_start_in(&marker, true), StartAction::Normal);
        std::fs::remove_dir_all(marker.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_finished_clear_leaves_no_marker() {
        let marker = temp_marker("done");
        mark_pending_in(&marker, &Plan { history: true, ..Plan::default() });
        after_exit_in(&marker, true);
        assert!(!marker.exists());
        assert_eq!(at_start_in(&marker, true), StartAction::Normal);
        std::fs::remove_dir_all(marker.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_second_instance_never_clears_and_keeps_the_marker() {
        assert!(may_clear(true));
        assert!(!may_clear(false));
        let marker = temp_marker("second");
        mark_pending_in(&marker, &Plan { cookies: true, ..Plan::default() });
        assert_eq!(at_start_in(&marker, false), StartAction::Wait);
        assert!(marker.exists());
        std::fs::remove_dir_all(marker.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_corrupt_or_empty_marker_is_nothing_and_is_kept_aside() {
        let marker = temp_marker("corrupt");
        std::fs::write(&marker, "{not json").unwrap();
        assert_eq!(at_start_in(&marker, true), StartAction::Normal);
        assert!(!marker.exists());
        assert!(marker.with_extension("json.corrupt").exists());
        std::fs::write(&marker, "{}").unwrap();
        assert_eq!(at_start_in(&marker, true), StartAction::Normal);
        std::fs::remove_dir_all(marker.parent().unwrap()).unwrap();
    }
}
