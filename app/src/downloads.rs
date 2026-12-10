//! Downloads started by Chromium tabs. Kept in memory only; files go to the
//! user's Downloads folder and never overwrite an existing file.

use std::path::{Path, PathBuf};

use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DownloadState {
    Running,
    Done,
    Failed,
}

#[derive(Clone, Debug, Serialize)]
pub struct Download {
    pub id: u32,
    pub url: String,
    pub file: String,
    pub state: DownloadState,
}

#[derive(Default)]
pub struct Downloads {
    items: Vec<Download>,
    next_id: u32,
    /// The folder the user chose; `None` means the default Downloads folder.
    folder: Option<PathBuf>,
}

/// Names `unique_path` tries before it gives up.
const MAX_UNIQUE_TRIES: u32 = 1000;

/// First free path for `name` in `dir`: `x.zip`, `x (1).zip`, `x (2).zip`, ...
/// `None` when every candidate is taken: the caller must refuse, never reuse a name.
/// `taken` is asked in order and never again after the first free answer, so it may
/// claim the name as a side effect.
pub fn unique_path(dir: &Path, name: &str, taken: impl Fn(&Path) -> bool) -> Option<PathBuf> {
    let first = dir.join(name);
    if !taken(&first) {
        return Some(first);
    }
    let as_path = Path::new(name);
    let stem = as_path.file_stem().and_then(|s| s.to_str()).unwrap_or(name);
    let extension = as_path.extension().and_then(|e| e.to_str());
    (1u32..=MAX_UNIQUE_TRIES)
        .map(|n| match extension {
            Some(ext) => dir.join(format!("{stem} ({n}).{ext}")),
            None => dir.join(format!("{stem} ({n})")),
        })
        .find(|candidate| !taken(candidate))
}

/// Claims `path` by creating it empty. True when the name is NOT ours: it exists,
/// or the file cannot be created (fail closed, so the next name is tried).
pub fn claim_fails(path: &Path) -> bool {
    use std::fs::OpenOptions;
    OpenOptions::new().write(true).create_new(true).open(path).is_err()
}

/// The name to save under: a reserved Windows device name (`CON.txt`, `nul`, `COM1`, ...)
/// would open a device instead of a file, so it gets a `_` in front.
pub fn safe_name(name: &str) -> String {
    if crate::print::is_reserved_name(name) { format!("_{name}") } else { name.to_string() }
}

/// Where files go: the folder the user chose when it is still a usable local folder, else the
/// user's Downloads folder; the engine's own suggestion is the last fallback.
pub fn downloads_dir(chosen: Option<&Path>, suggested: &Path) -> PathBuf {
    let chosen = chosen.and_then(|dir| crate::download_dir::resolve(&dir.to_string_lossy()).ok());
    let home = std::env::var_os("USERPROFILE").map(|h| PathBuf::from(h).join("Downloads"));
    chosen
        .or_else(|| home.filter(|d| d.is_dir()))
        .or_else(|| suggested.parent().map(Path::to_path_buf))
        .unwrap_or_default()
}

impl Downloads {
    /// Remembers the folder from the settings; text that is not a valid path clears it.
    pub fn set_folder(&mut self, text: Option<&str>) {
        self.folder = text.and_then(|t| crate::download_dir::validate(t).ok());
    }

    /// The folder for the next download or PDF.
    pub fn dir(&self, suggested: &Path) -> PathBuf {
        downloads_dir(self.folder.as_deref(), suggested)
    }

    /// True while any download has not finished.
    pub fn any_running(&self) -> bool {
        self.items.iter().any(|d| d.state == DownloadState::Running)
    }

    pub fn items(&self) -> &[Download] {
        &self.items
    }

    pub fn file_of(&self, id: u32) -> Option<&str> {
        self.items.iter().find(|d| d.id == id).map(|d| d.file.as_str())
    }

    /// Picks a free target for a new download and records it as running.
    /// `exists` tells whether a path is already on disk (or claims it).
    /// `None` when no free name exists: the download must be cancelled.
    pub fn start(&mut self, url: &str, dir: &Path, name: &str, exists: impl Fn(&Path) -> bool) -> Option<PathBuf> {
        let reserved = |p: &Path| self.items.iter().any(|d| Path::new(&d.file) == p) || exists(p);
        let name = safe_name(name);
        let target = unique_path(dir, &name, reserved)?;
        self.next_id += 1;
        let file = target.to_string_lossy().into_owned();
        self.items.push(Download { id: self.next_id, url: url.into(), file, state: DownloadState::Running });
        Some(target)
    }

    /// Marks the matching running download as finished. True when one matched.
    pub fn finish(&mut self, url: &str, path: Option<&Path>, ok: bool) -> bool {
        let matches = |d: &Download| {
            d.state == DownloadState::Running
                && d.url == url
                && path.is_none_or(|p| Path::new(&d.file) == p)
        };
        let Some(item) = self.items.iter_mut().rev().find(|d| matches(d)) else { return false };
        item.state = if ok { DownloadState::Done } else { DownloadState::Failed };
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn taken(set: &[&str]) -> impl Fn(&Path) -> bool {
        let set: HashSet<PathBuf> = set.iter().map(PathBuf::from).collect();
        move |p| set.contains(p)
    }

    #[test]
    fn free_name_is_kept() {
        let dir = Path::new("D");
        assert_eq!(unique_path(dir, "x.zip", taken(&[])), Some(dir.join("x.zip")));
    }

    #[test]
    fn counter_goes_before_the_extension() {
        let dir = Path::new("D");
        let used = taken(&["D\\x.zip", "D\\x (1).zip"]);
        let got = unique_path(dir, "x.zip", used);
        assert_eq!(got, Some(dir.join("x (2).zip")));
    }

    #[test]
    fn names_without_extension_work() {
        let dir = Path::new("D");
        let got = unique_path(dir, "README", taken(&["D\\README"]));
        assert_eq!(got, Some(dir.join("README (1)")));
    }

    #[test]
    fn a_chosen_folder_wins_only_while_it_is_a_usable_folder() {
        let temp = std::env::temp_dir();
        let mut d = Downloads::default();
        assert_ne!(d.dir(Path::new("")), temp, "no choice yet");
        d.set_folder(Some(&temp.to_string_lossy()));
        assert_eq!(d.dir(Path::new("")), temp);
        let gone = temp.join("godri-no-such-folder-xyz");
        d.set_folder(Some(&gone.to_string_lossy()));
        assert_ne!(d.dir(Path::new("")), gone, "a missing folder falls back");
        d.set_folder(Some(r"\\server\share"));
        assert_ne!(d.dir(Path::new("")), Path::new(r"\\server\share"));
        d.set_folder(None);
        assert_eq!(d.dir(Path::new("a.zip")), downloads_dir(None, Path::new("a.zip")));
    }

    #[test]
    fn any_running_is_true_only_until_every_download_finishes() {
        let mut d = Downloads::default();
        assert!(!d.any_running());
        d.start("https://a/x.zip", Path::new("D"), "x.zip", |_| false).unwrap();
        assert!(d.any_running());
        d.finish("https://a/x.zip", None, true);
        assert!(!d.any_running());
    }

    #[test]
    fn device_names_get_a_prefix() {
        for name in ["CON", "nul.txt", "COM1.zip", "lpt\u{00B2}.pdf", "CONOUT$"] {
            assert_eq!(safe_name(name), format!("_{name}"));
        }
        for name in ["console.txt", "x.zip", "COM10", "doc.con"] {
            assert_eq!(safe_name(name), name);
        }
        let mut d = Downloads::default();
        let got = d.start("https://a/con.txt", Path::new("D"), "con.txt", |_| false).unwrap();
        assert_eq!(got, Path::new("D").join("_con.txt"));
    }

    #[test]
    fn no_free_name_gives_none_and_never_reuses_one() {
        let dir = Path::new("D");
        assert_eq!(unique_path(dir, "x.zip", |_| true), None);
        let mut d = Downloads::default();
        assert_eq!(d.start("https://a/x.zip", dir, "x.zip", |_| true), None);
        assert!(d.items().is_empty());
    }

    #[test]
    fn claiming_creates_the_file_once() {
        let dir = std::env::temp_dir().join(format!("godri-claim-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let first = unique_path(&dir, "x.zip", claim_fails).unwrap();
        let second = unique_path(&dir, "x.zip", claim_fails).unwrap();
        assert_ne!(first, second);
        assert!(first.exists() && second.exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn parallel_downloads_of_one_name_do_not_collide() {
        let mut d = Downloads::default();
        let dir = Path::new("D");
        let a = d.start("https://a/x.zip", dir, "x.zip", |_| false).unwrap();
        let b = d.start("https://b/x.zip", dir, "x.zip", |_| false).unwrap();
        assert_ne!(a, b);
        assert_eq!(d.items().len(), 2);
        assert_eq!(d.items()[0].id, 1);
    }

    #[test]
    fn finish_marks_the_matching_download() {
        let mut d = Downloads::default();
        let dir = Path::new("D");
        let a = d.start("https://a/x.zip", dir, "x.zip", |_| false).unwrap();
        d.start("https://b/y.zip", dir, "y.zip", |_| false).unwrap();
        assert!(d.finish("https://a/x.zip", Some(&a), true));
        assert!(!d.finish("https://a/x.zip", Some(&a), true));
        assert!(d.finish("https://b/y.zip", None, false));
        assert_eq!(d.items()[0].state, DownloadState::Done);
        assert_eq!(d.items()[1].state, DownloadState::Failed);
        assert_eq!(d.file_of(1), Some(a.to_string_lossy().as_ref()));
    }
}
