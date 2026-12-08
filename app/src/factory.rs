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
    /// Whether new Chromium views start with mouse gestures on.
    pub gestures: Cell<bool>,
    pub downloads: Rc<RefCell<Downloads>>,
}

impl EngineFactory {
    /// New engine on `url`; `cookies` (Set-Cookie strings) are installed first.
    /// `for_agent` makes downloads from this tab ask the human first.
    /// An error (WebView2 missing or out of resources) is returned, never a panic.
    pub fn create(&self, kind: EngineKind, url: &str, cookies: &[String], for_agent: bool) -> wry::Result<Box<dyn Engine>> {
        match kind {
            EngineKind::Servo => Ok(Box::new(ServoEngine::new(self.servo.clone(), url, cookies))),
            EngineKind::Chromium => {
                let engine = ChromiumEngine::new(
                    &self.window,
                    url,
                    cookies,
                    self.bounds.get(),
                    self.proxy.clone(),
                    self.downloads.clone(),
                    for_agent,
                    self.gestures.get(),
                )?;
                Ok(Box::new(engine))
            }
        }
    }
}
