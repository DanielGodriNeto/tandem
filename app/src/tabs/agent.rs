//! Tabs created for AI agents (docs/AI-MODE.md). Lives inside `tabs` so it
//! can use the private tab list; everything an agent may do goes through here.

use super::*;

/// Agent-specific state of a tab.
#[derive(Default)]
pub struct AgentTab {
    /// Set while the human has the tab (captcha, login, payment); the reason is shown in the UI.
    pub waiting: Option<String>,
    /// URL the human handed back on; the page is not flagged again until it changes.
    pub resumed_url: Option<String>,
}

/// What the agent is told about one of its tabs.
pub struct AgentInfo {
    pub id: u32,
    pub url: String,
    pub title: String,
    pub loading: bool,
    pub waiting: Option<String>,
}

/// The URL without its fragment, to tell pages apart.
fn page_key(url: &str) -> String {
    url.split('#').next().unwrap_or(url).to_string()
}

impl Tabs {
    /// The tab, only when an agent may address it.
    fn agent_tab(&self, id: u32) -> Option<&Tab> {
        self.tabs.iter().find(|t| t.id == id && scope::addressable(&t.workspace, t.agent.is_some()))
    }

    /// Opens `url` in a new background Chromium tab of the agent workspace.
    /// The user's active tab stays as it is.
    pub fn agent_open(&mut self, url: &str) -> u32 {
        self.push_tab(url.to_string(), initial_title(url), scope::WORKSPACE.to_string(), false);
        let index = self.tabs.len() - 1;
        self.tabs[index].agent = Some(AgentTab::default());
        self.spawn_engine(index, EngineKind::Chromium, &[]);
        self.sync_views();
        self.tabs[index].id
    }

    pub fn agent_infos(&self) -> Vec<AgentInfo> {
        self.tabs.iter().filter_map(|t| self.agent_info(t.id)).collect()
    }

    pub fn agent_info(&self, id: u32) -> Option<AgentInfo> {
        let tab = self.agent_tab(id)?;
        Some(AgentInfo {
            id: tab.id,
            url: tab.url.clone(),
            title: tab.title.clone(),
            loading: tab.engine.as_ref().is_some_and(|e| e.loading()),
            waiting: tab.agent.as_ref().and_then(|a| a.waiting.clone()),
        })
    }

    pub fn agent_engine(&self, id: u32) -> Option<&dyn Engine> {
        self.agent_tab(id)?.engine.as_deref()
    }

    /// Loads `url` in an agent tab. False when the tab is not addressable.
    pub fn agent_load(&self, id: u32, url: &str) -> bool {
        let Some(engine) = self.agent_engine(id) else { return false };
        engine.load(url);
        true
    }

    /// Hands the tab to the human: the agent's commands are refused until
    /// it is handed back. The tab is brought to the front so the human sees it.
    pub fn agent_set_waiting(&mut self, id: u32, reason: String, settings: &Settings) -> bool {
        let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) else { return false };
        let Some(agent) = tab.agent.as_mut().filter(|_| scope::addressable(&tab.workspace, true)) else {
            return false;
        };
        agent.waiting = Some(reason);
        self.select(id, settings);
        true
    }

    /// The human is done: the agent may act again. The page is not flagged
    /// again until its URL changes (a login field stays on a page after logging in).
    pub fn agent_resume(&mut self, id: u32) -> bool {
        let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) else { return false };
        let url = page_key(&tab.url);
        let Some(agent) = tab.agent.as_mut().filter(|a| a.waiting.is_some()) else { return false };
        agent.waiting = None;
        agent.resumed_url = Some(url);
        true
    }

    /// True while the page is the one the human handed back on.
    pub fn agent_resumed_here(&self, id: u32) -> bool {
        let Some(tab) = self.agent_tab(id) else { return false };
        let resumed = tab.agent.as_ref().and_then(|a| a.resumed_url.as_deref());
        resumed == Some(page_key(&tab.url).as_str())
    }

    /// Closes an agent tab without putting it on the reopen stack.
    pub fn agent_close(&mut self, id: u32, settings: &Settings) -> bool {
        if self.agent_tab(id).is_none() {
            return false;
        }
        self.close_tab(id, settings, false);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::page_key;

    #[test]
    fn pages_are_told_apart_ignoring_the_fragment() {
        assert_eq!(page_key("https://a.com/x#top"), "https://a.com/x");
        assert_eq!(page_key("https://a.com/x"), "https://a.com/x");
        assert_ne!(page_key("https://a.com/x?step=2"), page_key("https://a.com/x"));
    }
}
