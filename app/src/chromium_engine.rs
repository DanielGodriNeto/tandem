//! Chromium engine: one WebView2 child view per tab.

use std::cell::RefCell;
use std::rc::Rc;

use winit::dpi::{LogicalPosition, LogicalSize};
use winit::event_loop::EventLoopProxy;
use winit::window::Window;

use crate::engine::{Bounds, Engine, EngineKind};
use crate::UserEvent;

pub fn to_rect(b: Bounds) -> wry::Rect {
    wry::Rect {
        position: LogicalPosition::new(b.x, b.y).into(),
        size: LogicalSize::new(b.width, b.height).into(),
    }
}

#[derive(Default)]
struct PageInfo {
    url: Option<String>,
    title: Option<String>,
}

pub struct ChromiumEngine {
    view: wry::WebView,
    info: Rc<RefCell<PageInfo>>,
}

impl ChromiumEngine {
    /// `cookies` (Set-Cookie strings) are installed before the page loads,
    /// so a login carried over from Servo is in place on the first request.
    pub fn new(
        window: &Window,
        url: &str,
        cookies: &[String],
        bounds: Bounds,
        proxy: EventLoopProxy<UserEvent>,
    ) -> wry::Result<Self> {
        let first_url = if cookies.is_empty() { url } else { "about:blank" };
        let info = Rc::new(RefCell::new(PageInfo::default()));
        let (title_info, title_proxy) = (info.clone(), proxy.clone());
        let (load_info, load_proxy) = (info.clone(), proxy);
        let view = wry::WebViewBuilder::new()
            .with_url(first_url)
            .with_bounds(to_rect(bounds))
            .with_document_title_changed_handler(move |title| {
                title_info.borrow_mut().title = Some(title);
                let _ = title_proxy.send_event(UserEvent::PageChanged);
            })
            .with_on_page_load_handler(move |_, url| {
                load_info.borrow_mut().url = Some(url);
                let _ = load_proxy.send_event(UserEvent::PageChanged);
            })
            .build_as_child(window)?;
        if !cookies.is_empty() {
            for raw in cookies {
                if let Ok(cookie) = cookie::Cookie::parse(raw.as_str()) {
                    let _ = view.set_cookie(&cookie);
                }
            }
            view.load_url(url)?;
        }
        Ok(Self { view, info })
    }

    fn run(&self, js: &str) {
        let _ = self.view.evaluate_script(js);
    }
}

impl Engine for ChromiumEngine {
    fn kind(&self) -> EngineKind {
        EngineKind::Chromium
    }

    fn load(&self, url: &str) {
        let _ = self.view.load_url(url);
    }

    fn back(&self) {
        self.run("history.back()");
    }

    fn forward(&self) {
        self.run("history.forward()");
    }

    fn reload(&self) {
        let _ = self.view.reload();
    }

    fn set_visible(&self, visible: bool) {
        let _ = self.view.set_visible(visible);
    }

    fn set_bounds(&self, bounds: Bounds) {
        let _ = self.view.set_bounds(to_rect(bounds));
    }

    fn snapshot(&self) -> (Option<String>, Option<String>) {
        let info = self.info.borrow();
        (info.url.clone(), info.title.clone())
    }

    fn cookies(&self, url: &str) -> Vec<String> {
        self.view
            .cookies_for_url(url)
            .map(|list| list.iter().map(ToString::to_string).collect())
            .unwrap_or_default()
    }
}
