//! The one interface every rendering engine implements.

use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum EngineKind {
    Servo,
    Chromium,
}

impl EngineKind {
    pub fn other(self) -> Self {
        match self {
            Self::Servo => Self::Chromium,
            Self::Chromium => Self::Servo,
        }
    }
}

/// Content area in logical pixels, relative to the main window.
#[derive(Clone, Copy, Debug)]
pub struct Bounds {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

pub trait Engine {
    fn kind(&self) -> EngineKind;
    fn load(&self, url: &str);
    fn back(&self);
    fn forward(&self);
    fn reload(&self);
    fn set_visible(&self, visible: bool);
    fn set_bounds(&self, bounds: Bounds);
    /// Latest URL and title the engine knows, if it tracks them itself.
    fn snapshot(&self) -> (Option<String>, Option<String>);
}
