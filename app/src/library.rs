//! Bookmarks, history, notes and the reading list: pure data plus a thin
//! load/save edge. Never holds cookies or page content.

use serde::{Deserialize, Serialize};

use crate::store;

const HISTORY_CAP: usize = 5000;
/// How many history entries the UI state carries.
pub const HISTORY_SENT: usize = 300;
const DEFAULT_FOLDER: &str = "Favoritos";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bookmark {
    pub id: u64,
    pub url: String,
    pub title: String,
    pub folder: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: u64,
    pub url: String,
    pub title: String,
    pub time: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Note {
    pub id: u64,
    pub text: String,
    pub url: Option<String>,
    pub time: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReadingItem {
    pub id: u64,
    pub url: String,
    pub title: String,
    pub time: i64,
}

/// Which file changed and must be written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dirty {
    Bookmarks,
    History,
    Notes,
    Reading,
}

#[derive(Default)]
pub struct Library {
    pub bookmarks: Vec<Bookmark>,
    /// Newest first.
    pub history: Vec<HistoryEntry>,
    pub notes: Vec<Note>,
    pub reading: Vec<ReadingItem>,
    next_id: u64,
}

/// Pages worth remembering: real web or file addresses only.
fn is_recordable(url: &str) -> bool {
    !url.is_empty() && url != "about:blank" && !url.starts_with("tandem://")
}

impl Library {
    pub fn new(
        bookmarks: Vec<Bookmark>,
        history: Vec<HistoryEntry>,
        notes: Vec<Note>,
        reading: Vec<ReadingItem>,
    ) -> Self {
        let ids = bookmarks
            .iter()
            .map(|b| b.id)
            .chain(history.iter().map(|h| h.id))
            .chain(notes.iter().map(|n| n.id))
            .chain(reading.iter().map(|r| r.id));
        let next_id = ids.max().map_or(1, |m| m + 1);
        Self { bookmarks, history, notes, reading, next_id }
    }

    fn take_id(&mut self) -> u64 {
        let id = self.next_id.max(1);
        self.next_id = id + 1;
        id
    }

    /// Adds a bookmark, or updates the one that already has this URL.
    pub fn add_bookmark(&mut self, url: &str, title: &str, folder: Option<&str>) -> bool {
        if url.is_empty() {
            return false;
        }
        let folder = folder.filter(|f| !f.is_empty()).unwrap_or(DEFAULT_FOLDER).to_string();
        if let Some(existing) = self.bookmarks.iter_mut().find(|b| b.url == url) {
            existing.title = title.to_string();
            existing.folder = folder;
            return true;
        }
        let id = self.take_id();
        self.bookmarks.push(Bookmark { id, url: url.into(), title: title.into(), folder });
        true
    }

    pub fn remove_bookmark(&mut self, id: u64) -> bool {
        remove_by(&mut self.bookmarks, |b| b.id == id)
    }

    /// Updates note `id` when it exists, otherwise creates a new note.
    pub fn save_note(&mut self, id: Option<u64>, text: &str, url: Option<String>, now: i64) -> bool {
        let existing = id.and_then(|id| self.notes.iter_mut().find(|n| n.id == id));
        if let Some(note) = existing {
            note.text = text.into();
            note.url = url;
            note.time = now;
            return true;
        }
        let id = self.take_id();
        self.notes.push(Note { id, text: text.into(), url, time: now });
        true
    }

    pub fn remove_note(&mut self, id: u64) -> bool {
        remove_by(&mut self.notes, |n| n.id == id)
    }

    /// Adds to the reading list unless the URL is already there.
    pub fn add_reading(&mut self, url: &str, title: &str, now: i64) -> bool {
        if url.is_empty() || self.reading.iter().any(|r| r.url == url) {
            return false;
        }
        let id = self.take_id();
        self.reading.push(ReadingItem { id, url: url.into(), title: title.into(), time: now });
        true
    }

    pub fn remove_reading(&mut self, id: u64) -> bool {
        remove_by(&mut self.reading, |r| r.id == id)
    }

    /// Records a committed page. A repeat of the newest URL only refreshes
    /// its title. True when something changed.
    pub fn record_visit(&mut self, url: &str, title: &str, now: i64) -> bool {
        if !is_recordable(url) {
            return false;
        }
        if let Some(last) = self.history.first_mut().filter(|h| h.url == url) {
            let retitled = !title.is_empty() && last.title != title;
            if retitled {
                last.title = title.to_string();
            }
            return retitled;
        }
        let id = self.take_id();
        self.history.insert(0, HistoryEntry { id, url: url.into(), title: title.into(), time: now });
        self.history.truncate(HISTORY_CAP);
        true
    }

    /// Updates the title of the newest entry for `url` (title-only change).
    pub fn retitle(&mut self, url: &str, title: &str) -> bool {
        let entry = self.history.iter_mut().find(|h| h.url == url);
        match entry {
            Some(h) if !title.is_empty() && h.title != title => {
                h.title = title.to_string();
                true
            }
            _ => false,
        }
    }

    pub fn clear_history(&mut self) -> bool {
        let had = !self.history.is_empty();
        self.history.clear();
        had
    }

    pub fn remove_history(&mut self, id: u64) -> bool {
        remove_by(&mut self.history, |h| h.id == id)
    }

    /// Newest entries first, at most `HISTORY_SENT`.
    pub fn recent_history(&self) -> &[HistoryEntry] {
        &self.history[..self.history.len().min(HISTORY_SENT)]
    }
}

fn remove_by<T>(items: &mut Vec<T>, matches: impl Fn(&T) -> bool) -> bool {
    let before = items.len();
    items.retain(|item| !matches(item));
    items.len() != before
}

// ---- persistence (I/O edge) ----

pub fn load() -> Library {
    Library::new(
        store::load("bookmarks.json").unwrap_or_default(),
        store::load("history.json").unwrap_or_default(),
        store::load("notes.json").unwrap_or_default(),
        store::load("reading.json").unwrap_or_default(),
    )
}

pub fn save(library: &Library, dirty: Dirty) {
    match dirty {
        Dirty::Bookmarks => store::save("bookmarks.json", &library.bookmarks),
        Dirty::History => store::save("history.json", &library.history),
        Dirty::Notes => store::save("notes.json", &library.notes),
        Dirty::Reading => store::save("reading.json", &library.reading),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_dedupes_consecutive_urls_and_updates_title() {
        let mut lib = Library::default();
        assert!(lib.record_visit("https://a.com/", "A", 1));
        assert!(!lib.record_visit("https://a.com/", "A", 2));
        assert!(lib.record_visit("https://a.com/", "A2", 3));
        assert_eq!(lib.history.len(), 1);
        assert_eq!(lib.history[0].title, "A2");
        assert!(lib.record_visit("https://b.com/", "B", 4));
        assert!(lib.record_visit("https://a.com/", "A", 5));
        assert_eq!(lib.history.len(), 3);
        assert_eq!(lib.history[0].url, "https://a.com/");
    }

    #[test]
    fn history_ignores_internal_and_blank_pages() {
        let mut lib = Library::default();
        assert!(!lib.record_visit("about:blank", "", 1));
        assert!(!lib.record_visit("tandem://start", "Nova aba", 1));
        assert!(lib.history.is_empty());
    }

    #[test]
    fn history_is_capped_and_sends_newest_300() {
        let mut lib = Library::default();
        for i in 0..(HISTORY_CAP + 10) {
            lib.record_visit(&format!("https://s.com/{i}"), "t", i as i64);
        }
        assert_eq!(lib.history.len(), HISTORY_CAP);
        assert!(lib.history[0].url.ends_with(&format!("/{}", HISTORY_CAP + 9)));
        assert_eq!(lib.recent_history().len(), HISTORY_SENT);
    }

    #[test]
    fn retitle_changes_only_the_matching_entry() {
        let mut lib = Library::default();
        lib.record_visit("https://a.com/", "A", 1);
        lib.record_visit("https://b.com/", "B", 2);
        assert!(lib.retitle("https://a.com/", "A new"));
        assert!(!lib.retitle("https://a.com/", "A new"));
        assert!(!lib.retitle("https://zzz.com/", "x"));
        assert_eq!(lib.history.len(), 2);
        assert_eq!(lib.history[1].title, "A new");
    }

    #[test]
    fn history_remove_and_clear() {
        let mut lib = Library::default();
        lib.record_visit("https://a.com/", "A", 1);
        lib.record_visit("https://b.com/", "B", 2);
        let id = lib.history[0].id;
        assert!(lib.remove_history(id));
        assert!(!lib.remove_history(id));
        assert!(lib.clear_history());
        assert!(!lib.clear_history());
    }

    #[test]
    fn bookmarks_update_instead_of_duplicate() {
        let mut lib = Library::default();
        assert!(lib.add_bookmark("https://a.com/", "A", None));
        assert!(lib.add_bookmark("https://a.com/", "A!", Some("Dev")));
        assert_eq!(lib.bookmarks.len(), 1);
        assert_eq!(lib.bookmarks[0].folder, "Dev");
        assert!(!lib.add_bookmark("", "x", None));
        assert!(lib.add_bookmark("https://b.com/", "B", Some("")));
        assert_eq!(lib.bookmarks[1].folder, "Favoritos");
        assert!(lib.remove_bookmark(lib.bookmarks[0].id));
    }

    #[test]
    fn notes_create_then_update_by_id() {
        let mut lib = Library::default();
        lib.save_note(None, "one", None, 1);
        let id = lib.notes[0].id;
        lib.save_note(Some(id), "two", Some("https://a.com".into()), 2);
        assert_eq!(lib.notes.len(), 1);
        assert_eq!((lib.notes[0].text.as_str(), lib.notes[0].time), ("two", 2));
        lib.save_note(Some(999), "new", None, 3);
        assert_eq!(lib.notes.len(), 2);
        assert!(lib.remove_note(id));
    }

    #[test]
    fn reading_list_skips_duplicates() {
        let mut lib = Library::default();
        assert!(lib.add_reading("https://a.com/", "A", 1));
        assert!(!lib.add_reading("https://a.com/", "A", 2));
        assert!(lib.remove_reading(lib.reading[0].id));
    }

    #[test]
    fn ids_continue_after_loading() {
        let lib = Library::new(
            vec![Bookmark { id: 7, url: "u".into(), title: "t".into(), folder: "f".into() }],
            Vec::new(),
            Vec::new(),
            Vec::new(),
        );
        let mut lib = lib;
        lib.add_reading("https://a.com/", "A", 1);
        assert_eq!(lib.reading[0].id, 8);
    }
}
