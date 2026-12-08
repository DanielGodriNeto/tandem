//! Everything the browser remembers and shows, apart from the windows:
//! tabs, library, settings and downloads.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use crate::agent::Gateway;
use crate::downloads::Downloads;
use crate::library::{self, Dirty, Library};
use crate::memory;
use crate::saved_sessions::SavedSessions;
use crate::settings::Settings;
use crate::state::{AgentView, Memory, State};
use crate::tabs::{PageEvent, Tabs};
use crate::tile_layouts::TileLayouts;
use crate::webpanels::WebPanels;

pub struct Model {
    pub tabs: Tabs,
    pub library: Library,
    pub settings: Settings,
    /// Sessions the user saved by name.
    pub sessions: SavedSessions,
    /// Sites pinned to the side panel.
    pub webpanels: WebPanels,
    /// Tile layouts the user saved, per workspace.
    pub tile_layouts: TileLayouts,
    pub downloads: Rc<RefCell<Downloads>>,
    /// `None` when the pipe could not start (for example another Godri owns it).
    /// The pipe exists from launch but refuses everything until agent mode is on.
    pub agent: Option<Arc<Gateway>>,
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
            sessions: self.sessions.summaries(),
            memory: Memory { app_mb: memory::app_megabytes(), live_tabs, hibernated_tabs },
            settings: self.settings.value(),
            web_panels: self.webpanels.items(),
            web_panel: self.tabs.panel_id(),
            panel_unread: self.tabs.panel_unread().into_iter().collect(),
            tile: self.tabs.tile_view(),
            tile_layouts: self.tile_layouts.views(),
            agent: AgentView { enabled: self.settings.agent_mode() && self.agent.is_some(), active: self.agent.as_ref().is_some_and(|a| a.active()) },
        };
        serde_json::to_string(&state).unwrap_or_else(|_| "{}".into())
    }
}
