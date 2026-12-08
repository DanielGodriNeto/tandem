//! Builds a rendering engine for a tab.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use winit::event_loop::EventLoopProxy;
use winit::window::Window;

use crate::chromium_engine::ChromiumEngine;
use crate::downloads::Downloads;
use crate::engine::{Bounds, Engine, EngineKind};
use crate::servo_engine::{ServoEngine, ServoHost};
use crate::UserEvent;

pub struct EngineFactory {
    pub window: Rc<Window>,
    pub servo: Rc<ServoHost>,
    pub proxy: EventLoopProxy<UserEvent>,
    /// Where new Chromium views are placed until the UI reports a layout.
    pub bounds: Cell<Bounds>,
    pub downloads: Rc<RefCell<Downloads>>,
}

impl EngineFactory {
    /// New engine on `url`; `cookies` (Set-Cookie strings) are installed first.
    /// `for_agent` makes downloads from this tab ask the human first.
    pub fn create(&self, kind: EngineKind, url: &str, cookies: &[String], for_agent: bool) -> Box<dyn Engine> {
        match kind {
            EngineKind::Servo => Box::new(ServoEngine::new(self.servo.clone(), url, cookies)),
            EngineKind::Chromium => Box::new(
                ChromiumEngine::new(
                    &self.window,
                    url,
                    cookies,
                    self.bounds.get(),
                    self.proxy.clone(),
                    self.downloads.clone(),
                    for_agent,
                )
                .expect("webview2 tab"),
            ),
        }
    }
}
