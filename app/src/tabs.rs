//! Tab list and the factory that builds an engine for a tab.

use std::cell::Cell;
use std::rc::Rc;

use serde::Serialize;
use winit::event_loop::EventLoopProxy;
use winit::window::Window;

use crate::chromium_engine::ChromiumEngine;
use crate::engine::{Bounds, Engine, EngineKind};
use crate::router::{pick_engine, to_url};
use crate::rules::{self, Rules};
use crate::servo_engine::{ServoEngine, ServoHost};
use crate::UserEvent;

pub struct EngineFactory {
    pub window: Rc<Window>,
    pub servo: Rc<ServoHost>,
    pub proxy: EventLoopProxy<UserEvent>,
    pub bounds: Cell<Bounds>,
}

impl EngineFactory {
    fn create(&self, kind: EngineKind, url: &str, cookies: &[String]) -> Box<dyn Engine> {
        match kind {
            EngineKind::Servo => Box::new(ServoEngine::new(self.servo.clone(), url, cookies)),
            EngineKind::Chromium => Box::new(
                ChromiumEngine::new(&self.window, url, cookies, self.bounds.get(), self.proxy.clone())
                    .expect("webview2 tab"),
            ),
        }
    }
}

struct Tab {
    id: u32,
    url: String,
    title: String,
    engine: Box<dyn Engine>,
}

#[derive(Serialize)]
pub struct TabView {
    id: u32,
    url: String,
    title: String,
    engine: EngineKind,
    active: bool,
}

pub struct Tabs {
    factory: EngineFactory,
    rules: Rules,
    tabs: Vec<Tab>,
    active: usize,
    next_id: u32,
}

impl Tabs {
    pub fn new(factory: EngineFactory) -> Self {
        Self { factory, rules: rules::load(), tabs: Vec::new(), active: 0, next_id: 1 }
    }

    pub fn servo_host(&self) -> &ServoHost {
        &self.factory.servo
    }

    pub fn open(&mut self, url: &str) {
        let engine = self.factory.create(pick_engine(url, &self.rules), url, &[]);
        self.tabs.push(Tab { id: self.next_id, url: url.into(), title: url.into(), engine });
        self.next_id += 1;
        self.activate(self.tabs.len() - 1);
    }

    pub fn select(&mut self, id: u32) {
        if let Some(i) = self.tabs.iter().position(|t| t.id == id) {
            self.activate(i);
        }
    }

    pub fn close(&mut self, id: u32) {
        let Some(i) = self.tabs.iter().position(|t| t.id == id) else { return };
        self.tabs.remove(i);
        if self.tabs.is_empty() {
            self.open("https://servo.org/");
            return;
        }
        self.activate(self.active.min(self.tabs.len() - 1));
    }

    /// Manual swap of the active tab; the choice is remembered for the site.
    pub fn swap_engine(&mut self) {
        let Some(tab) = self.tabs.get(self.active) else { return };
        let kind = tab.engine.kind().other();
        self.move_tab(self.active, kind);
    }

    /// Servo could not show a page: move that tab to Chromium for good.
    /// Returns a message for the user when a tab was moved.
    pub fn on_servo_failed(&mut self, id: servo::WebViewId, reason: &str) -> Option<String> {
        let index = self.tabs.iter().position(|t| t.engine.servo_id() == Some(id))?;
        let host = rules::host_of(&self.tabs[index].url).unwrap_or_default();
        self.move_tab(index, EngineKind::Chromium);
        Some(format!("O Servo {reason} em {host}; a aba foi para o Chromium."))
    }

    /// Rebuilds a tab on `kind`, carrying the URL and the site's cookies.
    fn move_tab(&mut self, index: usize, kind: EngineKind) {
        let tab = &mut self.tabs[index];
        let cookies = crate::cookie_transfer::scoped_for(&tab.url, &tab.engine.cookies(&tab.url));
        tab.engine = self.factory.create(kind, &tab.url, &cookies);
        if self.rules.remember(&tab.url, kind) {
            rules::save(&self.rules);
        }
        if index == self.active {
            self.activate(index);
        } else {
            tab.engine.set_visible(false);
        }
    }

    pub fn navigate(&mut self, text: &str) {
        let url = to_url(text);
        let wanted = pick_engine(&url, &self.rules);
        let Some(tab) = self.tabs.get_mut(self.active) else { return };
        tab.url = url.clone();
        if wanted == tab.engine.kind() {
            tab.engine.load(&url);
            return;
        }
        tab.engine = self.factory.create(wanted, &url, &[]);
        self.activate(self.active);
    }

    pub fn with_active(&self, f: impl FnOnce(&dyn Engine)) {
        if let Some(tab) = self.tabs.get(self.active) {
            f(tab.engine.as_ref());
        }
    }

    pub fn set_bounds(&mut self, bounds: Bounds) {
        self.factory.bounds.set(bounds);
        for tab in &self.tabs {
            tab.engine.set_bounds(bounds);
        }
    }

    /// Pulls URL and title from every engine; true when something changed.
    pub fn refresh(&mut self) -> bool {
        let mut changed = false;
        for tab in &mut self.tabs {
            let (url, title) = tab.engine.snapshot();
            if let Some(url) = url.filter(|u| *u != tab.url && u != "about:blank") {
                tab.url = url;
                changed = true;
            }
            if let Some(title) = title.filter(|t| !t.is_empty() && *t != tab.title) {
                tab.title = title;
                changed = true;
            }
        }
        changed
    }

    pub fn view(&self) -> Vec<TabView> {
        self.tabs
            .iter()
            .enumerate()
            .map(|(i, t)| TabView {
                id: t.id,
                url: t.url.clone(),
                title: t.title.clone(),
                engine: t.engine.kind(),
                active: i == self.active,
            })
            .collect()
    }

    fn activate(&mut self, index: usize) {
        self.active = index;
        let bounds = self.factory.bounds.get();
        for (i, tab) in self.tabs.iter().enumerate() {
            if i != index {
                tab.engine.set_visible(false);
            }
        }
        let Some(tab) = self.tabs.get(index) else { return };
        tab.engine.set_bounds(bounds);
        if tab.engine.kind() == EngineKind::Chromium {
            self.factory.servo.window.set_visible(false);
        }
        tab.engine.set_visible(true);
    }
}
