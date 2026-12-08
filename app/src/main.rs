//! Tandem: browser chrome in a WebView2 UI layer, page content in Servo
//! or Chromium depending on the site.

#![windows_subsystem = "windows"]

mod chromium_engine;
mod cookie_transfer;
mod engine;
mod router;
mod rules;
mod servo_engine;
mod tabs;

use std::cell::Cell;
use std::error::Error;
use std::rc::Rc;

use serde::Deserialize;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy};
use winit::window::{Window, WindowId};

use engine::Bounds;
use servo_engine::ServoHost;
use tabs::{EngineFactory, Tabs};

const SIDEBAR: f64 = 240.0;
const TOPBAR: f64 = 48.0;
const HOME: &str = "https://servo.org/";
const UI_HTML: &str = include_str!("../ui/index.html");

#[derive(Debug)]
pub enum UserEvent {
    ServoWake,
    ServoFrame,
    PageChanged,
    /// Servo crashed or showed nothing; the reason is user-facing text.
    ServoFailed(servo::WebViewId, &'static str),
    Ui(String),
}

#[derive(Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
enum UiCommand {
    Navigate { text: String },
    NewTab,
    Select { id: u32 },
    Close { id: u32 },
    Swap,
    Back,
    Forward,
    Reload,
}

fn content_bounds(window: &Window) -> Bounds {
    let size: LogicalSize<f64> = window.inner_size().to_logical(window.scale_factor());
    Bounds {
        x: SIDEBAR,
        y: TOPBAR,
        width: (size.width - SIDEBAR).max(1.0),
        height: (size.height - TOPBAR).max(1.0),
    }
}

fn full_rect(window: &Window) -> wry::Rect {
    let size: LogicalSize<f64> = window.inner_size().to_logical(window.scale_factor());
    chromium_engine::to_rect(Bounds { x: 0.0, y: 0.0, width: size.width, height: size.height })
}

/// The UI layer covers the whole window; it must stay below the content views.
mod zorder {
    use std::ffi::c_void;
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use winit::window::Window;

    type Hwnd = *mut c_void;
    const HWND_BOTTOM: Hwnd = 1 as Hwnd;
    const FLAGS: u32 = 0x0001 | 0x0002 | 0x0010; // NOSIZE | NOMOVE | NOACTIVATE

    #[link(name = "user32")]
    extern "system" {
        fn FindWindowExW(parent: Hwnd, after: Hwnd, class: *const u16, title: *const u16) -> Hwnd;
        fn SetWindowPos(h: Hwnd, after: Hwnd, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
    }

    /// First WebView2 host created under `window`: the UI layer.
    pub fn first_webview(window: &Window) -> Option<isize> {
        let RawWindowHandle::Win32(h) = window.window_handle().ok()?.as_raw() else { return None };
        let class: Vec<u16> = "WRY_WEBVIEW\0".encode_utf16().collect();
        // SAFETY: valid parent HWND and NUL-terminated class name.
        let found = unsafe {
            FindWindowExW(h.hwnd.get() as Hwnd, std::ptr::null_mut(), class.as_ptr(), std::ptr::null())
        };
        (!found.is_null()).then_some(found as isize)
    }

    pub fn send_to_bottom(hwnd: isize) {
        // SAFETY: hwnd came from FindWindowExW and lives as long as the UI view.
        unsafe { SetWindowPos(hwnd as Hwnd, HWND_BOTTOM, 0, 0, 0, 0, FLAGS) };
    }
}

struct Browser {
    window: Rc<Window>,
    ui: wry::WebView,
    ui_hwnd: Option<isize>,
    tabs: Tabs,
}

impl Browser {
    fn new(event_loop: &ActiveEventLoop, proxy: EventLoopProxy<UserEvent>) -> Self {
        let attrs = Window::default_attributes()
            .with_title("Tandem")
            .with_inner_size(LogicalSize::new(1400.0, 880.0));
        let window = Rc::new(event_loop.create_window(attrs).expect("main window"));
        let ui_proxy = proxy.clone();
        let ui = wry::WebViewBuilder::new()
            .with_html(UI_HTML)
            .with_bounds(full_rect(&window))
            .with_ipc_handler(move |req| {
                let _ = ui_proxy.send_event(UserEvent::Ui(req.body().clone()));
            })
            .build_as_child(&*window)
            .expect("ui webview");
        let ui_hwnd = zorder::first_webview(&window);
        let bounds = content_bounds(&window);
        let servo = ServoHost::new(event_loop, &window, bounds, proxy.clone());
        let factory = EngineFactory { window: window.clone(), servo, proxy, bounds: Cell::new(bounds) };
        let mut tabs = Tabs::new(factory);
        let urls: Vec<String> = std::env::args().skip(1).map(|a| router::to_url(&a)).collect();
        if urls.is_empty() {
            tabs.open(HOME);
        }
        for url in &urls {
            tabs.open(url);
        }
        let browser = Self { window, ui, ui_hwnd, tabs };
        browser.lower_ui();
        browser
    }

    fn lower_ui(&self) {
        if let Some(hwnd) = self.ui_hwnd {
            zorder::send_to_bottom(hwnd);
        }
    }

    fn push_state(&self) {
        self.lower_ui();
        let json = serde_json::to_string(&self.tabs.view()).unwrap_or_else(|_| "[]".into());
        let _ = self.ui.evaluate_script(&format!("window.render && window.render({json})"));
    }

    fn toast(&self, message: &str) {
        let json = serde_json::to_string(message).unwrap_or_else(|_| "\"\"".into());
        let _ = self.ui.evaluate_script(&format!("window.toast && window.toast({json})"));
    }

    fn on_ui(&mut self, body: &str) {
        let Ok(cmd) = serde_json::from_str::<UiCommand>(body) else { return };
        match cmd {
            UiCommand::Navigate { text } => self.tabs.navigate(&text),
            UiCommand::NewTab => self.tabs.open(HOME),
            UiCommand::Select { id } => self.tabs.select(id),
            UiCommand::Close { id } => self.tabs.close(id),
            UiCommand::Swap => self.tabs.swap_engine(),
            UiCommand::Back => self.tabs.with_active(|e| e.back()),
            UiCommand::Forward => self.tabs.with_active(|e| e.forward()),
            UiCommand::Reload => self.tabs.with_active(|e| e.reload()),
        }
        self.push_state();
    }

    fn on_resize(&mut self) {
        let _ = self.ui.set_bounds(full_rect(&self.window));
        self.tabs.set_bounds(content_bounds(&self.window));
    }
}

enum App {
    Initial(EventLoopProxy<UserEvent>),
    Running(Box<Browser>),
}

impl ApplicationHandler<UserEvent> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if let Self::Initial(proxy) = self {
            *self = Self::Running(Box::new(Browser::new(event_loop, proxy.clone())));
        }
    }

    fn user_event(&mut self, _: &ActiveEventLoop, event: UserEvent) {
        let Self::Running(b) = self else { return };
        match event {
            UserEvent::ServoWake => b.tabs.servo_host().spin(),
            UserEvent::ServoFrame => b.tabs.servo_host().window.request_redraw(),
            UserEvent::PageChanged => {
                if b.tabs.refresh() {
                    b.push_state();
                }
            }
            UserEvent::ServoFailed(id, reason) => {
                if let Some(message) = b.tabs.on_servo_failed(id, reason) {
                    b.push_state();
                    b.toast(&message);
                }
            }
            UserEvent::Ui(body) => b.on_ui(&body),
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Self::Running(b) = self else { return };
        b.tabs.servo_host().spin();
        if id == b.tabs.servo_host().window_id() {
            b.tabs.servo_host().handle_event(&event);
            return;
        }
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(_) => b.on_resize(),
            _ => {}
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    rustls::crypto::aws_lc_rs::default_provider()
        .install_default()
        .map_err(|_| "crypto provider already installed")?;
    let event_loop = EventLoop::<UserEvent>::with_user_event().build()?;
    let mut app = App::Initial(event_loop.create_proxy());
    Ok(event_loop.run_app(&mut app)?)
}
