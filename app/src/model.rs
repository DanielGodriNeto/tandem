//! Everything the browser remembers and shows, apart from the windows:
//! tabs, library, settings and downloads.

use std::cell::RefCell;
use std::rc::Rc;

use crate::downloads::Downloads;
use crate::library::{self, Dirty, Library};
use crate::memory;
use crate::settings::Settings;
use crate::state::{Memory, State};
use crate::tabs::{PageEvent, Tabs};

pub struct Model {
    pub tabs: Tabs,
    pub library: Library,
    pub settings: Settings,
    pub downloads: Rc<RefCell<Downloads>>,
}

impl Model {
    /// Pulls page changes from the engines into tabs and history.
    /// True when the UI needs a new snapshot.
    pub fn refresh(&mut self, now: i64) -> bool {
        let refresh = self.tabs.refresh();
        let mut history_changed = false;
        for event in refresh.events {
            history_changed |= match event {
                PageEvent::Committed { url, title } => self.library.record_visit(&url, &title, now),
                PageEvent::Retitled { url, title } => self.library.retitle(&url, &title),
            };
        }
        if history_changed {
            library::save(&self.library, Dirty::History);
        }
        let grouped = self.settings.auto_group() && self.tabs.suggest_groups();
        refresh.changed || grouped
    }

    /// Hibernates idle tabs; true when any engine was unloaded.
    pub fn tick(&mut self) -> bool {
        self.tabs.hibernate_idle(self.settings.hibernate_minutes())
    }

    /// The full state as the JSON the UI expects.
    pub fn state_json(&self) -> String {
        let downloads = self.downloads.borrow();
        let (live_tabs, hibernated_tabs) = self.tabs.counts();
        let state = State {
            tabs: self.tabs.view(),
            closed_count: self.tabs.closed_count(),
            workspaces: self.tabs.workspaces(),
            groups: self.tabs.groups(),
            bookmarks: &self.library.bookmarks,
            history: self.library.recent_history(),
            notes: &self.library.notes,
            reading: &self.library.reading,
            downloads: downloads.items(),
            memory: Memory { app_mb: memory::app_megabytes(), live_tabs, hibernated_tabs },
            settings: self.settings.value(),
        };
        serde_json::to_string(&state).unwrap_or_else(|_| "{}".into())
    }
}
