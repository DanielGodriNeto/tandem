//! Builds a rendering engine for a tab.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use winit::event_loop::EventLoopProxy;
use winit::window::Window;

use crate::blocker::Blocker;
use crate::chromium_engine::ChromiumEngine;
use crate::downloads::Downloads;
use crate::engine::{Bounds, Engine, EngineKind};
use crate::gesture::ViewRole;
use crate::servo_engine::{ServoEngine, ServoHost};
use crate::site_prefs::SitePrefs;
use crate::UserEvent;

pub struct EngineFactory {
    pub window: Rc<Window>,
    pub servo: Rc<ServoHost>,
    pub proxy: EventLoopProxy<UserEvent>,
    /// Where new Chromium views are placed until the UI reports a layout.
    pub bounds: Cell<Bounds>,
    /// The user's gesture setting. Kept in Rust only; pages cannot reach it.
    pub gestures: Cell<bool>,
    /// The user's "save and fill passwords" setting; only user tabs ever get it.
    pub passwords: Cell<bool>,
    /// The user's "only HTTPS" setting; shared with the navigation handlers of normal tabs.
    pub https_only: Rc<Cell<bool>>,
    pub downloads: Rc<RefCell<Downloads>>,
    /// Drops ad and tracker requests in normal Chromium tabs.
    pub blocker: Arc<Blocker>,
    /// Per-site preferences (zoom, images, scripts); the model changes them, the tabs read them.
    pub sites: Rc<RefCell<SitePrefs>>,
    /// Remembered site permissions and the prompts waiting for the user.
    pub permissions: crate::permissions::Shared,
}

impl EngineFactory {
    /// New engine on `url`; `cookies` (Set-Cookie strings) are installed first.
    /// `role` decides the view's powers: agent views ask the human before
    /// downloads, and only normal tabs get mouse gestures.
    /// An error (WebView2 missing or out of resources) is returned, never a panic.
    pub fn create(&self, kind: EngineKind, url: &str, cookies: &[String], role: ViewRole) -> wry::Result<Box<dyn Engine>> {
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
                    role,
                    self.blocker.clone(),
                    self.sites.clone(),
                    self.passwords.get(),
                    self.https_only.clone(),
                    self.permissions.clone(),
                )?;
                Ok(Box::new(engine))
            }
        }
    }
}
