//! Filter lists for the blocker: where they are cached, the download over
//! HTTPS, and the checks a list must pass before it replaces the cached copy.
//! Files live in `%APPDATA%\Tandem\filters\`.

use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime};

use crate::blocker::{Lists, Mode};
use crate::store;

/// Largest list accepted, in bytes (EasyList is about 2.5 MB).
pub const MAX_BYTES: u64 = 12 * 1024 * 1024;
/// A cached list older than this is downloaded again.
pub const MAX_AGE: Duration = Duration::from_secs(7 * 24 * 3600);
/// How often the app checks whether the cached lists are due for a new download.
pub const RECHECK: Duration = Duration::from_secs(24 * 3600);
/// Fewest rules a real list has; a smaller file is an error page or a truncated download.
const MIN_RULES: usize = 200;
const DOWNLOAD_SECONDS: &str = "60";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const FALLBACK: &str = include_str!("../assets/filters/fallback.txt");

/// A list we download: cache name and its fixed HTTPS address.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Source {
    pub file: &'static str,
    pub url: &'static str,
}

pub const ADS: Source = Source { file: "easylist.txt", url: "https://easylist.to/easylist/easylist.txt" };
pub const PRIVACY: Source = Source { file: "easyprivacy.txt", url: "https://easylist.to/easylist/easyprivacy.txt" };

/// uBlock Origin's own lists (GPL-3, never stored in this repo): the only source of scriptlet rules.
pub const UBO: Source = Source { file: "ublock-filters.txt", url: "https://ublockorigin.github.io/uAssets/filters/filters.min.txt" };
pub const UBO_QUICK: Source = Source { file: "ublock-quick-fixes.txt", url: "https://ublockorigin.github.io/uAssets/filters/quick-fixes.min.txt" };

/// The lists a mode uses.
pub fn needed(mode: Mode) -> Vec<Source> {
    match mode {
        Mode::Off => Vec::new(),
        Mode::Trackers => vec![PRIVACY],
        Mode::Ads => vec![ADS, PRIVACY, UBO, UBO_QUICK],
    }
}

/// True when `text` looks like a real filter list: right size, a list header
/// and enough rules, and not an HTML page.
pub fn is_valid(text: &str) -> bool {
    if text.len() as u64 > MAX_BYTES {
        return false;
    }
    let head: String = text.chars().take(300).collect();
    let head_ok = head.trim_start().starts_with("[Adblock") || head.contains("! Title:");
    if !head_ok || head.to_ascii_lowercase().contains("<html") {
        return false;
    }
    let rules = text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('!') && !l.starts_with('[')).count();
    rules >= MIN_RULES
}

/// True when the file is missing or older than `MAX_AGE`.
pub fn is_stale(modified: Option<SystemTime>, now: SystemTime) -> bool {
    modified.and_then(|m| now.duration_since(m).ok()).is_none_or(|age| age > MAX_AGE)
}

/// True when the last check of the lists is unknown or at least `RECHECK` ago.
pub fn recheck_due(last: Option<Instant>, now: Instant) -> bool {
    last.is_none_or(|t| now.duration_since(t) >= RECHECK)
}

/// `curl` arguments for a safe download: HTTPS only, at most 3 redirects, size and time capped.
pub fn curl_args(url: &str, out: &Path) -> Vec<String> {
    let mut args: Vec<String> = ["-q", "--silent", "--show-error", "--fail", "--location", "--proto", "=https", "--proto-redir", "=https", "--tlsv1.2", "--max-redirs", "3"]
        .into_iter()
        .map(String::from)
        .collect();
    args.extend(["--max-filesize".into(), MAX_BYTES.to_string(), "--max-time".into(), DOWNLOAD_SECONDS.into(), "--output".into(), out.to_string_lossy().into_owned(), url.into()]);
    args
}

/// Downloads `source` with the system's own `curl.exe` (Windows 10 and later;
/// TLS through Schannel, no console window) and keeps it only if it is a valid list.
pub fn download(source: Source) -> Result<(), &'static str> {
    let target = store::path(&format!("filters/{}", source.file)).ok_or("no_data_dir")?;
    let dir = target.parent().ok_or("no_data_dir")?;
    std::fs::create_dir_all(dir).map_err(|_| "no_data_dir")?;
    let part = target.with_extension("txt.part");
    let system32 = Path::new(&std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into())).join("System32");
    // Fixed working directory: curl must not pick up a certificate bundle from wherever Godri was started.
    let status = Command::new(system32.join("curl.exe")).current_dir(&system32).args(curl_args(source.url, &part)).creation_flags(CREATE_NO_WINDOW).status();
    let outcome = match status {
        Ok(s) if s.success() => accept(&part, &target),
        _ => Err("download_failed"),
    };
    let _ = std::fs::remove_file(&part);
    outcome
}

/// Moves a downloaded file over the cached list when it passes `is_valid`.
fn accept(part: &Path, target: &Path) -> Result<(), &'static str> {
    let bytes = std::fs::read(part).map_err(|_| "read_failed")?;
    let text = String::from_utf8(bytes).map_err(|_| "not_text")?;
    if !is_valid(&text) {
        return Err("invalid_list");
    }
    store::write_atomic(target, text.as_bytes()).map_err(|_| "write_failed")
}

fn cached(source: Source) -> Option<String> {
    let text = std::fs::read_to_string(store::path(&format!("filters/{}", source.file))?).ok()?;
    is_valid(&text).then_some(text)
}

fn modified(source: Source) -> Option<SystemTime> {
    std::fs::metadata(store::path(&format!("filters/{}", source.file))?).ok()?.modified().ok()
}

/// Cached lists plus the bundled fallback, for the lists `mode` needs.
pub fn load_cached() -> Lists {
    Lists { ads: cached(ADS), privacy: cached(PRIVACY), ubo: [UBO, UBO_QUICK].into_iter().filter_map(cached).collect(), fallback: FALLBACK.to_string() }
}

/// One refresh at a time: two of them would share the same `.part` and `.tmp` files.
static REFRESHING: Mutex<()> = Mutex::new(());

fn refresh_lock() -> MutexGuard<'static, ()> {
    REFRESHING.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Downloads the lists `mode` needs that are missing or stale. Blocks; run it off the UI thread.
/// A failed download keeps the older copy (or the fallback). Returns how many were fetched.
pub fn refresh(mode: Mode) -> usize {
    let _one_at_a_time = refresh_lock();
    let now = SystemTime::now();
    needed(mode).into_iter().filter(|s| is_stale(modified(*s), now)).filter(|s| download(*s).is_ok()).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(rules: usize) -> String {
        let body: String = (0..rules).map(|i| format!("||host{i}.example^\n")).collect();
        format!("[Adblock Plus 2.0]\n! Title: Test\n{body}")
    }

    #[test]
    fn a_real_looking_list_is_valid() {
        assert!(is_valid(&list(MIN_RULES)));
        assert!(is_valid(&format!("! Title: X\n{}", "||a.example^\n".repeat(MIN_RULES))));
    }

    #[test]
    fn short_html_empty_and_headerless_files_are_refused() {
        assert!(!is_valid(&list(MIN_RULES - 1)));
        assert!(!is_valid(""));
        assert!(!is_valid(&format!("<html>\n{}", "||a.example^\n".repeat(500))));
        assert!(!is_valid(&"||a.example^\n".repeat(500)));
        assert!(!is_valid(&format!("[Adblock Plus 2.0]\n<HTML>{}", "||a.example^\n".repeat(500))));
    }

    #[test]
    fn a_list_over_the_cap_is_refused() {
        let huge = format!("[Adblock Plus 2.0]\n{}", "||aaaaaaaaaaaaaaaa.example^\n".repeat(MAX_BYTES as usize / 20));
        assert!(huge.len() as u64 > MAX_BYTES);
        assert!(!is_valid(&huge));
    }

    #[test]
    fn staleness_follows_the_file_age() {
        let now = SystemTime::now();
        assert!(is_stale(None, now));
        assert!(!is_stale(Some(now - Duration::from_secs(3600)), now));
        assert!(is_stale(Some(now - MAX_AGE - Duration::from_secs(1)), now));
        assert!(is_stale(Some(now + Duration::from_secs(60)), now), "a file from the future is suspect");
    }

    #[test]
    fn lists_are_rechecked_daily() {
        let now = Instant::now();
        assert!(recheck_due(None, now));
        assert!(!recheck_due(Some(now), now));
        assert!(recheck_due(Some(now), now + RECHECK));
    }

    #[test]
    fn modes_need_the_right_lists() {
        assert!(needed(Mode::Off).is_empty());
        assert_eq!(needed(Mode::Trackers), vec![PRIVACY]);
        assert_eq!(needed(Mode::Ads), vec![ADS, PRIVACY, UBO, UBO_QUICK]);
    }

    #[test]
    fn every_source_is_https_with_its_own_cache_file() {
        let all = [ADS, PRIVACY, UBO, UBO_QUICK];
        for source in all {
            assert!(source.url.starts_with("https://"), "{}", source.url);
            assert!(source.file.ends_with(".txt") && !source.file.contains(['/', '\\']), "{}", source.file);
        }
        let mut files: Vec<_> = all.iter().map(|s| s.file).collect();
        files.sort_unstable();
        files.dedup();
        assert_eq!(files.len(), all.len(), "two sources share a cache file");
    }

    #[test]
    fn download_is_https_only_and_capped() {
        let args = curl_args(ADS.url, Path::new("x.part"));
        let joined = args.join(" ");
        assert_eq!(args.first().map(String::as_str), Some("-q"), "-q must come first or curl reads .curlrc");
        assert!(joined.contains("--proto =https") && joined.contains("--proto-redir =https"));
        assert!(joined.contains("--max-filesize 12582912") && joined.contains("--max-redirs 3"));
        assert_eq!(args.last().map(String::as_str), Some(ADS.url));
        assert!(ADS.url.starts_with("https://") && PRIVACY.url.starts_with("https://"));
    }

    #[test]
    fn refreshes_wait_for_each_other() {
        let first = refresh_lock();
        assert!(REFRESHING.try_lock().is_err(), "a second refresh must wait");
        drop(first);
        assert!(REFRESHING.try_lock().is_ok());
    }

    #[test]
    fn the_bundled_fallback_is_a_valid_rule_file() {
        assert!(FALLBACK.starts_with("[Adblock"));
        assert!(FALLBACK.lines().filter(|l| l.starts_with("||")).count() >= 20);
    }
}
