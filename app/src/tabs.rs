//! Tab list and the factory that builds an engine for a tab.

use std::cell::Cell;
use std::rc::Rc;

use serde::Serialize;
use winit::event_loop::EventLoopProxy;
use winit::window::Window;

use crate::chromium_engine::ChromiumEngine;
use crate::engine::{Bounds, Engine, EngineKind};
use crate::servo_engine::{ServoEngine, ServoHost};
use crate::UserEvent;

pub struct EngineFactory {
    pub window: Rc<Window>,
    pub servo: Rc<ServoHost>,
    pub proxy: EventLoopProxy<UserEvent>,
    pub bounds: Cell<Bounds>,
}

impl EngineFactory {
    pub fn create(&self, kind: EngineKind, url: &str) -> Box<dyn Engine> {
        match kind {
            EngineKind::Servo => Box::new(ServoEngine::new(self.servo.clone(), url)),
            EngineKind::Chromium => Box::new(
                ChromiumEngine::new(&self.window, url, self.bounds.get(), self.proxy.clone())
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
    tabs: Vec<Tab>,
    active: usize,
    next_id: u32,
}

impl Tabs {
    pub fn new(factory: EngineFactory) -> Self {
        Self { factory, tabs: Vec::new(), active: 0, next_id: 1 }
    }

    pub fn servo_host(&self) -> &ServoHost {
        &self.factory.servo
    }

    pub fn open(&mut self, url: &str) {
        let kind = crate::router::pick_engine(url);
        let engine = self.factory.create(kind, url);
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

    /// Rebuilds the active tab on the other engine, keeping its URL.
    pub fn swap_engine(&mut self) {
        let Some(tab) = self.tabs.get_mut(self.active) else { return };
        let kind = tab.engine.kind().other();
        tab.engine = self.factory.create(kind, &tab.url);
        self.activate(self.active);
    }

    pub fn navigate(&mut self, text: &str) {
        let url = crate::router::to_url(text);
        let Some(tab) = self.tabs.get_mut(self.active) else { return };
        let wanted = crate::router::pick_engine(&url);
        tab.url = url.clone();
        if wanted != tab.engine.kind() {
            tab.engine = self.factory.create(wanted, &url);
            self.activate(self.active);
            return;
        }
        tab.engine.load(&url);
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
            if let Some(url) = url.filter(|u| *u != tab.url) {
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
