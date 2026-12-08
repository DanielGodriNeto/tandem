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
}

/// Names `unique_path` tries before it gives up and returns the first one.
const MAX_UNIQUE_TRIES: u32 = 1000;

/// First free path for `name` in `dir`: `x.zip`, `x (1).zip`, `x (2).zip`, ...
pub fn unique_path(dir: &Path, name: &str, taken: impl Fn(&Path) -> bool) -> PathBuf {
    let first = dir.join(name);
    if !taken(&first) {
        return first;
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
        .unwrap_or(first)
}

/// The user's Downloads folder; the engine's own suggestion is the fallback.
pub fn downloads_dir(suggested: &Path) -> PathBuf {
    let home = std::env::var_os("USERPROFILE").map(|h| PathBuf::from(h).join("Downloads"));
    home.filter(|d| d.is_dir())
        .or_else(|| suggested.parent().map(Path::to_path_buf))
        .unwrap_or_default()
}

impl Downloads {
    pub fn items(&self) -> &[Download] {
        &self.items
    }

    pub fn file_of(&self, id: u32) -> Option<&str> {
        self.items.iter().find(|d| d.id == id).map(|d| d.file.as_str())
    }

    /// Picks a free target for a new download and records it as running.
    /// `exists` tells whether a path is already on disk.
    pub fn start(&mut self, url: &str, dir: &Path, name: &str, exists: impl Fn(&Path) -> bool) -> PathBuf {
        let reserved = |p: &Path| exists(p) || self.items.iter().any(|d| Path::new(&d.file) == p);
        let target = unique_path(dir, name, reserved);
        self.next_id += 1;
        let file = target.to_string_lossy().into_owned();
        self.items.push(Download { id: self.next_id, url: url.into(), file, state: DownloadState::Running });
        target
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
        assert_eq!(unique_path(dir, "x.zip", taken(&[])), dir.join("x.zip"));
    }

    #[test]
    fn counter_goes_before_the_extension() {
        let dir = Path::new("D");
        let used = taken(&["D\\x.zip", "D\\x (1).zip"]);
        let got = unique_path(dir, "x.zip", used);
        assert_eq!(got, dir.join("x (2).zip"));
    }

    #[test]
    fn names_without_extension_work() {
        let dir = Path::new("D");
        let got = unique_path(dir, "README", taken(&["D\\README"]));
        assert_eq!(got, dir.join("README (1)"));
    }

    #[test]
    fn parallel_downloads_of_one_name_do_not_collide() {
        let mut d = Downloads::default();
        let dir = Path::new("D");
        let a = d.start("https://a/x.zip", dir, "x.zip", |_| false);
        let b = d.start("https://b/x.zip", dir, "x.zip", |_| false);
        assert_ne!(a, b);
        assert_eq!(d.items().len(), 2);
        assert_eq!(d.items()[0].id, 1);
    }

    #[test]
    fn finish_marks_the_matching_download() {
        let mut d = Downloads::default();
        let dir = Path::new("D");
        let a = d.start("https://a/x.zip", dir, "x.zip", |_| false);
        d.start("https://b/y.zip", dir, "y.zip", |_| false);
        assert!(d.finish("https://a/x.zip", Some(&a), true));
        assert!(!d.finish("https://a/x.zip", Some(&a), true));
        assert!(d.finish("https://b/y.zip", None, false));
        assert_eq!(d.items()[0].state, DownloadState::Done);
        assert_eq!(d.items()[1].state, DownloadState::Failed);
        assert_eq!(d.file_of(1), Some(a.to_string_lossy().as_ref()));
    }
}
