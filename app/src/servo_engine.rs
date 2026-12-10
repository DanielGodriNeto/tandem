//! Servo engine: one Servo instance and one child window shared by all
//! Servo tabs; only the active tab is painted.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::Arc;
use std::rc::Rc;

use euclid::Scale;
use servo::{
    EventLoopWaker, InputEvent, Key, KeyState, KeyboardEvent, Modifiers, MouseButton,
    MouseButtonAction, MouseButtonEvent, MouseMoveEvent, NamedKey, RenderingContext, Servo,
    ServoBuilder, WebView, WebViewBuilder, WebViewDelegate, WheelDelta, WheelEvent, WheelMode,
    WindowRenderingContext,
};
use servo::{Code, CookieSource, DevicePoint, JSValue, LoadStatus, Location};
use url::Url;
use winit::dpi::{LogicalPosition, LogicalSize, PhysicalPosition};
use winit::event::{ElementState, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoopProxy};
use winit::keyboard::{Key as WKey, NamedKey as WNamed};
use winit::raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use winit::window::{Window, WindowId};

use crate::blocker::{self, Blocker, Load, Notifier};
use crate::engine::{Bounds, Engine, EngineKind};
use crate::servo_menu::{self, Do, Entry, Native};
use crate::site_actions::drops_for_site;
use crate::site_prefs::SitePrefs;
use crate::UserEvent;

#[derive(Clone)]
pub struct Waker(pub EventLoopProxy<UserEvent>);

impl EventLoopWaker for Waker {
    fn clone_box(&self) -> Box<dyn EventLoopWaker> {
        Box::new(self.clone())
    }

    fn wake(&self) {
        let _ = self.0.send_event(UserEvent::ServoWake);
    }
}

struct Delegate {
    proxy: EventLoopProxy<UserEvent>,
    blocker: Arc<Blocker>,
    /// Per-site choices; images off drops the site's image requests.
    sites: Rc<RefCell<SitePrefs>>,
    notifier: Notifier,
    /// The link under the mouse in each tab, cleaned.
    hover: RefCell<HashMap<servo::WebViewId, String>>,
    /// Requests dropped on each tab's current page.
    blocked: RefCell<HashMap<servo::WebViewId, u32>>,
    /// The page menu waiting for the user's choice. A new one replaces (and so dismisses) it.
    menu: RefCell<Option<PendingMenu>>,
    /// Numbers the menus, so a late answer about the selection cannot reach a newer menu.
    menu_seq: Cell<u64>,
}

/// A Servo context menu Godri shows in its own UI, and what each line does.
struct PendingMenu {
    seq: u64,
    webview: servo::WebViewId,
    menu: servo::ContextMenu,
    input: servo_menu::Input,
    /// Empty until the page has said what is selected.
    entries: Vec<Entry>,
}

/// Asks the page for the selected text, capped; empty when nothing is selected.
const SELECTION_SCRIPT: &str = "(function(){var s=String(window.getSelection?window.getSelection():'');return s.length>2000?s.slice(0,2000):s})()";

/// Servo's preferences: the defaults, plus the network proxy of this run when the settings
/// chose one (Servo's own default reads the proxy variables, which "system" keeps).
///
/// Known limit: Servo's proxy connector tunnels every request with `CONNECT`, and for a plain
/// `http://` address without a port it asks for port 443. A manual proxy therefore works for
/// https pages only; http pages need Chromium.
fn servo_preferences() -> servo::Preferences {
    let mut preferences = servo::Preferences::default();
    if let Some((http, https)) = crate::net_proxy::current().servo_uris() {
        preferences.network_http_proxy_uri = http;
        preferences.network_https_proxy_uri = https;
        preferences.network_http_no_proxy = "localhost,127.0.0.1,::1".into();
    }
    preferences
}

/// The selected text out of the script's answer; `None` when the script failed or gave no text.
fn selection_of(result: &Result<JSValue, servo::JavaScriptEvaluationError>) -> Option<String> {
    match result {
        Ok(JSValue::String(text)) if !text.trim().is_empty() => Some(text.clone()),
        _ => None,
    }
}

/// The class names and ids out of the answer of `cosmetic::COLLECT_SCRIPT`.
fn names_of(result: &Result<JSValue, servo::JavaScriptEvaluationError>) -> Option<(Vec<String>, Vec<String>)> {
    match result {
        Ok(JSValue::String(json)) => crate::cosmetic::parse_names(json),
        _ => None,
    }
}

/// Runs the scriptlets of the page showing now (ads mode only). Servo 0.8 can add scripts that
/// run at document start only for the next load, and the right ones depend on the address, so
/// this runs when the head has been parsed: the page's scripts in the head are already done.
fn run_scriptlets(webview: &WebView, blocker: &Blocker) {
    let Some(uri) = webview.url() else { return };
    if let Some(script) = blocker.scriptlet_js(uri.as_str()) {
        webview.evaluate_javascript(script, |_| {});
    }
}

/// Hides ad elements on the page showing now (ads mode only): the site's own rules when `site`
/// is set, then the generic rules for the classes and ids the page uses. Main document only.
/// A pass whose page has been left by the time the page answers is dropped. Servo has no page
/// observer here, so elements added after the load event are caught only by a later pass.
fn hide_elements(webview: &WebView, blocker: &Arc<Blocker>, site: bool) {
    if blocker.mode() != blocker::Mode::Ads {
        return;
    }
    let Some(uri) = webview.url().map(|u| u.to_string()) else { return };
    if site {
        if let Some(css) = blocker.cosmetic_css(&uri, None) {
            webview.evaluate_javascript(crate::cosmetic::inject_script(0, &css), |_| {});
        }
    }
    let (view, blocker) = (webview.clone(), blocker.clone());
    webview.evaluate_javascript(crate::cosmetic::COLLECT_SCRIPT, move |result| {
        let same_page = view.url().is_some_and(|u| u.as_str() == uri);
        let Some((classes, ids)) = names_of(&result).filter(|_| same_page) else { return };
        if let Some(css) = blocker.cosmetic_css(&uri, Some((&classes, &ids))) {
            view.evaluate_javascript(crate::cosmetic::inject_script(1, &css), |_| {});
        }
    });
}

fn native_of(action: servo::ContextMenuAction) -> Option<Native> {
    use servo::ContextMenuAction as A;
    Some(match action {
        A::GoBack => Native::Back,
        A::GoForward => Native::Forward,
        A::Reload => Native::Reload,
        A::Cut => Native::Cut,
        A::Copy => Native::Copy,
        A::Paste => Native::Paste,
        A::SelectAll => Native::SelectAll,
        _ => return None,
    })
}

fn action_of(native: Native) -> servo::ContextMenuAction {
    use servo::ContextMenuAction as A;
    match native {
        Native::Back => A::GoBack,
        Native::Forward => A::GoForward,
        Native::Reload => A::Reload,
        Native::Cut => A::Cut,
        Native::Copy => A::Copy,
        Native::Paste => A::Paste,
        Native::SelectAll => A::SelectAll,
    }
}

/// What Servo says was clicked and which of its own actions exist.
fn menu_input(menu: &servo::ContextMenu) -> servo_menu::Input {
    let info = menu.element_info();
    let natives = menu
        .items()
        .iter()
        .filter_map(|item| match item {
            servo::ContextMenuItem::Item { action, enabled, .. } => native_of(*action).map(|native| (native, *enabled)),
            servo::ContextMenuItem::Separator => None,
        })
        .collect();
    servo_menu::Input {
        link: info.link_url.as_ref().map(ToString::to_string),
        image: info.image_url.as_ref().map(ToString::to_string),
        editable: info.flags.contains(servo::ContextMenuElementInformationFlags::EditableText),
        selection: None,
        natives,
    }
}

impl Delegate {
    fn hover_of(&self, webview: servo::WebViewId) -> Option<String> {
        self.hover.borrow().get(&webview).cloned()
    }

    fn count(&self, webview: servo::WebViewId) -> u32 {
        self.blocked.borrow().get(&webview).copied().unwrap_or(0)
    }
}

impl WebViewDelegate for Delegate {
    fn notify_status_text_changed(&self, webview: WebView, status: Option<String>) {
        let link = status.as_deref().and_then(crate::hover::clean);
        let mut hover = self.hover.borrow_mut();
        match link {
            Some(link) => hover.insert(webview.id(), link),
            None => hover.remove(&webview.id()),
        };
        drop(hover);
        let _ = self.proxy.send_event(UserEvent::StateChanged);
    }

    /// Drops the images of sites with images off, and ad and tracker requests; the page's own
    /// load only restarts the count.
    fn load_web_resource(&self, webview: WebView, load: servo::WebResourceLoad) {
        if load.request.is_for_main_frame {
            self.blocked.borrow_mut().remove(&webview.id());
            return;
        }
        let Some(page) = webview.url() else { return };
        let kind = blocker::servo_kind(&format!("{:?}", load.request.destination));
        let url = load.request.url.as_url().clone();
        if drops_for_site(&self.sites.borrow(), Some(page.as_str()), Load::Resource(kind)) {
            load.intercept(servo::WebResourceResponse::new(url)).cancel();
            return;
        }
        if self.blocker.mode() == blocker::Mode::Off || !self.blocker.blocks(url.as_str(), page.as_str(), kind) {
            return;
        }
        *self.blocked.borrow_mut().entry(webview.id()).or_insert(0) += 1;
        load.intercept(servo::WebResourceResponse::new(url)).cancel();
        self.notifier.wake();
    }

    /// Right-click menus go to Godri's own menu (`servo_menu`); other controls keep Servo's defaults.
    fn show_embedder_control(&self, webview: WebView, control: servo::EmbedderControl) {
        let servo::EmbedderControl::ContextMenu(menu) = control else { return };
        let seq = self.menu_seq.get() + 1;
        self.menu_seq.set(seq);
        let input = menu_input(&menu);
        *self.menu.borrow_mut() = Some(PendingMenu { seq, webview: webview.id(), menu, input, entries: Vec::new() });
        let proxy = self.proxy.clone();
        webview.evaluate_javascript(SELECTION_SCRIPT, move |result| {
            let _ = proxy.send_event(UserEvent::ServoMenu { seq, selection: selection_of(&result) });
        });
    }

    fn hide_embedder_control(&self, _: WebView, control: servo::EmbedderControlId) {
        let mut pending = self.menu.borrow_mut();
        if pending.as_ref().is_some_and(|p| p.menu.id() == control) {
            *pending = None;
        }
    }

    fn notify_new_frame_ready(&self, _: WebView) {
        let _ = self.proxy.send_event(UserEvent::ServoFrame);
    }

    fn notify_url_changed(&self, _: WebView, _: Url) {
        let _ = self.proxy.send_event(UserEvent::PageChanged);
    }

    fn notify_page_title_changed(&self, _: WebView, _: Option<String>) {
        let _ = self.proxy.send_event(UserEvent::PageChanged);
    }

    fn notify_crashed(&self, webview: WebView, _: String, _: Option<String>) {
        let _ = self.proxy.send_event(UserEvent::ServoFailed(webview.id(), "travou"));
    }

    fn notify_load_status_changed(&self, webview: WebView, status: LoadStatus) {
        let _ = self.proxy.send_event(UserEvent::PageChanged);
        if status == LoadStatus::HeadParsed {
            run_scriptlets(&webview, &self.blocker);
            hide_elements(&webview, &self.blocker, true);
        }
        if status != LoadStatus::Complete {
            return;
        }
        // The head pass can fail while the document is still changing, so the site rules go again.
        hide_elements(&webview, &self.blocker, true);
        let proxy = self.proxy.clone();
        let id = webview.id();
        webview.evaluate_javascript(crate::servo_fallback::PROBE_SCRIPT, move |result| {
            if let Some(reason) = failure_of(&result) {
                let _ = proxy.send_event(UserEvent::ServoFailed(id, reason));
            }
        });
    }
}

/// Why the probed page cannot stay in Servo (see `servo_fallback::verdict`); `None` when it
/// looks fine or the probe gave no usable answer.
fn failure_of(result: &Result<JSValue, servo::JavaScriptEvaluationError>) -> Option<&'static str> {
    let Ok(JSValue::String(json)) = result else { return None };
    crate::servo_fallback::parse(json).and_then(|probe| crate::servo_fallback::verdict(&probe))
}

pub struct ServoHost {
    pub window: Window,
    servo: Servo,
    context: Rc<WindowRenderingContext>,
    delegate: Rc<Delegate>,
    active: RefCell<Option<WebView>>,
    cursor: Cell<PhysicalPosition<f64>>,
    modifiers: Cell<Modifiers>,
    frames: Cell<u32>,
    /// Where the child window sits in the main window, for placing the page menu.
    bounds: Cell<Bounds>,
}

impl ServoHost {
    pub fn new(
        event_loop: &ActiveEventLoop,
        parent: &Window,
        bounds: Bounds,
        proxy: EventLoopProxy<UserEvent>,
        blocker: Arc<Blocker>,
        sites: Rc<RefCell<SitePrefs>>,
    ) -> Rc<Self> {
        let parent_handle = parent.window_handle().expect("parent handle").as_raw();
        // SAFETY: the parent window outlives this child; both live in App.
        let attrs = unsafe {
            Window::default_attributes()
                .with_parent_window(Some(parent_handle))
                .with_decorations(false)
                .with_position(LogicalPosition::new(bounds.x, bounds.y))
                .with_inner_size(LogicalSize::new(bounds.width, bounds.height))
        };
        let window = event_loop.create_window(attrs).expect("servo child window");
        let display = event_loop.display_handle().expect("display handle");
        let handle = window.window_handle().expect("child handle");
        let context = Rc::new(
            WindowRenderingContext::new(display, handle, window.inner_size())
                .expect("servo rendering context"),
        );
        let _ = context.make_current();
        let servo = ServoBuilder::default()
            .preferences(servo_preferences())
            .event_loop_waker(Box::new(Waker(proxy.clone())))
            .build();
        servo.setup_logging();
        Rc::new(Self {
            window,
            servo,
            context,
            delegate: Rc::new(Delegate { notifier: Notifier::new(proxy.clone()), proxy, blocker, sites, blocked: RefCell::new(HashMap::new()), hover: RefCell::new(HashMap::new()), menu: RefCell::new(None), menu_seq: Cell::new(0) }),
            active: RefCell::new(None),
            cursor: Cell::new(PhysicalPosition::new(0.0, 0.0)),
            modifiers: Cell::new(Modifiers::empty()),
            frames: Cell::new(0),
            bounds: Cell::new(bounds),
        })
    }

    pub fn spin(&self) {
        self.servo.spin_event_loop();
    }

    pub fn paint(&self) {
        if let Some(view) = self.active.borrow().as_ref() {
            view.paint();
            self.debug_snapshot();
        }
        self.context.present();
    }

    /// With TANDEM_SNAPSHOT=<file.ppm>, saves the framebuffer after 20 frames.
    /// Window capture tools cannot see GL child windows; this can.
    fn debug_snapshot(&self) {
        let Ok(path) = std::env::var("TANDEM_SNAPSHOT") else { return };
        let frames = self.frames.get() + 1;
        self.frames.set(frames);
        if frames != 20 {
            return;
        }
        let size = self.window.inner_size();
        let rect = servo::DeviceIntRect::from_size(servo::DeviceIntSize::new(
            size.width as i32,
            size.height as i32,
        ));
        let Some(image) = self.context.read_to_image(rect) else { return };
        let mut ppm = format!("P6 {} {} 255\n", image.width(), image.height()).into_bytes();
        for px in image.pixels() {
            ppm.extend_from_slice(&px.0[..3]);
        }
        let _ = std::fs::write(path, ppm);
    }

    fn set_bounds(&self, b: Bounds) {
        self.bounds.set(b);
        self.window.set_outer_position(LogicalPosition::new(b.x, b.y));
        let _ = self
            .window
            .request_inner_size(LogicalSize::new(b.width, b.height));
    }

    fn on_resized(&self) {
        let size = self.window.inner_size();
        self.context.resize(size);
        if let Some(view) = self.active.borrow().as_ref() {
            view.resize(size);
        }
        self.window.request_redraw();
    }

    /// The page has said what is selected: builds the lines of menu `seq`. False (and the menu is
    /// dismissed) when it has nothing to show; false too when `seq` is not the waiting menu.
    pub fn menu_ready(&self, seq: u64, selection: Option<String>) -> bool {
        let mut slot = self.delegate.menu.borrow_mut();
        let Some(pending) = slot.as_mut().filter(|p| p.seq == seq) else { return false };
        pending.input.selection = selection;
        pending.entries = servo_menu::entries(&pending.input);
        if pending.entries.is_empty() {
            *slot = None;
            return false;
        }
        true
    }

    /// The UI closed the menu without a choice: Servo is told the menu is gone.
    pub fn menu_close(&self) {
        *self.delegate.menu.borrow_mut() = None;
    }

    /// The waiting page menu as JSON for the UI: where to draw it (logical pixels of the main
    /// window, at the mouse) and its lines. `None` when no menu waits.
    pub fn menu_json(&self) -> Option<String> {
        let pending = self.delegate.menu.borrow();
        let entries = &pending.as_ref()?.entries;
        let (cursor, scale, bounds) = (self.cursor.get(), self.window.scale_factor(), self.bounds.get());
        let items: Vec<serde_json::Value> = servo_menu::lines(entries)
            .into_iter()
            .map(|(label, enabled, sep)| if sep { serde_json::json!({ "sep": true }) } else { serde_json::json!({ "label": label, "enabled": enabled }) })
            .collect();
        Some(serde_json::json!({ "x": bounds.x + cursor.x / scale, "y": bounds.y + cursor.y / scale, "items": items }).to_string())
    }

    /// The user chose line `index` of the waiting menu. Servo's own actions run here; what Godri
    /// does (open a page, copy) is handed back with the view the menu belongs to. A bad index or a
    /// disabled line just closes the menu.
    pub fn menu_pick(&self, index: usize) -> Option<(servo::WebViewId, Do)> {
        let pending = self.delegate.menu.borrow_mut().take()?;
        let what = servo_menu::chosen(&pending.entries, index)?.clone();
        match what {
            Do::Native(native) => {
                pending.menu.select(action_of(native));
                None
            }
            other => Some((pending.webview, other)),
        }
    }

    pub fn window_id(&self) -> WindowId {
        self.window.id()
    }

    /// Feeds an event of the Servo child window into the active tab.
    pub fn handle_event(&self, event: &WindowEvent) {
        if let WindowEvent::Resized(_) = event {
            self.on_resized();
            return;
        }
        if let WindowEvent::RedrawRequested = event {
            self.paint();
            return;
        }
        let active = self.active.borrow();
        let Some(view) = active.as_ref() else { return };
        if let Some(input) = self.translate(event) {
            view.notify_input_event(input);
        }
    }

    fn point(&self) -> DevicePoint {
        let p = self.cursor.get();
        DevicePoint::new(p.x as f32, p.y as f32)
    }

    fn translate(&self, event: &WindowEvent) -> Option<InputEvent> {
        match event {
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor.set(*position);
                Some(InputEvent::MouseMove(MouseMoveEvent::new(self.point().into())))
            }
            WindowEvent::MouseInput { state, button, .. } => {
                self.window.focus_window();
                Some(InputEvent::MouseButton(MouseButtonEvent::new(
                    mouse_action(*state),
                    mouse_button(*button),
                    self.point().into(),
                )))
            }
            WindowEvent::MouseWheel { delta, .. } => {
                Some(InputEvent::Wheel(WheelEvent::new(wheel_delta(*delta), self.point().into())))
            }
            WindowEvent::ModifiersChanged(m) => {
                self.modifiers.set(modifiers(m.state()));
                None
            }
            WindowEvent::KeyboardInput { event, .. } => self.keyboard(event),
            _ => None,
        }
    }

    fn keyboard(&self, event: &winit::event::KeyEvent) -> Option<InputEvent> {
        let key = logical_key(&event.logical_key)?;
        let state = match event.state {
            ElementState::Pressed => KeyState::Down,
            ElementState::Released => KeyState::Up,
        };
        let kb = keyboard_types::KeyboardEvent {
            state,
            key,
            code: physical_code(&event.physical_key),
            location: key_location(event.location),
            modifiers: self.modifiers.get(),
            repeat: event.repeat,
            is_composing: false,
        };
        Some(InputEvent::Keyboard(KeyboardEvent::new(kb)))
    }
}

fn mouse_action(state: ElementState) -> MouseButtonAction {
    match state {
        ElementState::Pressed => MouseButtonAction::Down,
        ElementState::Released => MouseButtonAction::Up,
    }
}

fn mouse_button(button: winit::event::MouseButton) -> MouseButton {
    match button {
        winit::event::MouseButton::Left => MouseButton::Primary,
        winit::event::MouseButton::Middle => MouseButton::Auxiliary,
        winit::event::MouseButton::Right => MouseButton::Secondary,
        _ => MouseButton::Primary,
    }
}

fn wheel_delta(delta: MouseScrollDelta) -> WheelDelta {
    let (x, y, mode) = match delta {
        MouseScrollDelta::LineDelta(dx, dy) => ((dx * 76.0) as f64, (dy * 76.0) as f64, WheelMode::DeltaLine),
        MouseScrollDelta::PixelDelta(d) => (d.x, d.y, WheelMode::DeltaPixel),
    };
    WheelDelta { x, y, z: 0.0, mode }
}

fn modifiers(state: winit::keyboard::ModifiersState) -> Modifiers {
    let mut m = Modifiers::empty();
    m.set(Modifiers::SHIFT, state.shift_key());
    m.set(Modifiers::CONTROL, state.control_key());
    m.set(Modifiers::ALT, state.alt_key());
    m.set(Modifiers::META, state.super_key());
    m
}

/// winit and keyboard-types both follow the W3C UI Events names
/// ("KeyA", "Enter"), so the Debug name of one parses as the other.
fn logical_key(key: &WKey) -> Option<Key> {
    match key {
        WKey::Character(s) => Some(Key::Character(s.to_string())),
        WKey::Named(WNamed::Space) => Some(Key::Character(" ".into())),
        WKey::Named(n) => format!("{n:?}").parse::<NamedKey>().ok().map(Key::Named),
        WKey::Dead(_) | WKey::Unidentified(_) => None,
    }
}

fn physical_code(key: &winit::keyboard::PhysicalKey) -> Code {
    match key {
        winit::keyboard::PhysicalKey::Code(c) => format!("{c:?}").parse().unwrap_or(Code::Unidentified),
        winit::keyboard::PhysicalKey::Unidentified(_) => Code::Unidentified,
    }
}

fn key_location(location: winit::keyboard::KeyLocation) -> Location {
    match location {
        winit::keyboard::KeyLocation::Standard => Location::Standard,
        winit::keyboard::KeyLocation::Left => Location::Left,
        winit::keyboard::KeyLocation::Right => Location::Right,
        winit::keyboard::KeyLocation::Numpad => Location::Numpad,
    }
}

pub struct ServoEngine {
    host: Rc<ServoHost>,
    view: WebView,
}

impl ServoEngine {
    /// `cookies` (Set-Cookie strings) go into Servo's store before the first request.
    pub fn new(host: Rc<ServoHost>, url: &str, cookies: &[String]) -> Self {
        let url = Url::parse(url).unwrap_or_else(|_| Url::parse("about:blank").expect("static"));
        let store = host.servo.site_data_manager();
        for raw in cookies {
            if let Ok(cookie) = cookie::Cookie::parse(raw.clone()) {
                store.set_cookie_for_url(url.clone(), cookie, None);
            }
        }
        let view = WebViewBuilder::new(&host.servo, host.context.clone())
            .url(url)
            .hidpi_scale_factor(Scale::new(host.window.scale_factor() as f32))
            .delegate(host.delegate.clone())
            .build();
        Self { host, view }
    }
}

impl Engine for ServoEngine {
    fn kind(&self) -> EngineKind {
        EngineKind::Servo
    }

    fn blocked(&self) -> u32 {
        self.host.delegate.count(self.view.id())
    }

    fn hover_url(&self) -> Option<String> {
        self.host.delegate.hover_of(self.view.id())
    }

    fn load(&self, url: &str) {
        if let Ok(url) = Url::parse(url) {
            self.view.load(url);
        }
    }

    fn back(&self) {
        if self.view.can_go_back() {
            self.view.go_back(1);
        }
    }

    fn find(&self, text: &str, backwards: bool, clear: bool, done: Box<dyn Fn(String) + Send>) -> bool {
        self.view.evaluate_javascript(crate::find::servo_script(text, backwards, clear), move |result| {
            if let Ok(JSValue::String(json)) = result {
                done(json);
            }
        });
        true
    }

    fn can_go_back(&self) -> bool {
        self.view.can_go_back()
    }

    fn can_go_forward(&self) -> bool {
        self.view.can_go_forward()
    }

    fn forward(&self) {
        if self.view.can_go_forward() {
            self.view.go_forward(1);
        }
    }

    fn reload(&self) {
        self.view.reload();
    }

    /// Servo has no API to cancel a load.
    fn stop(&self) {}

    fn set_zoom(&self, level: f64) {
        self.view.set_page_zoom(level as f32);
    }

    fn loading(&self) -> bool {
        self.view.load_status() != LoadStatus::Complete
    }

    fn set_visible(&self, visible: bool) {
        if !visible {
            self.view.hide();
            return;
        }
        self.view.show();
        self.view.resize(self.host.window.inner_size());
        self.view.set_focused(true);
        *self.host.active.borrow_mut() = Some(self.view.clone());
        self.host.window.set_visible(true);
        self.host.window.request_redraw();
    }

    fn set_bounds(&self, bounds: Bounds) {
        self.host.set_bounds(bounds);
    }

    fn snapshot(&self) -> (Option<String>, Option<String>) {
        (self.view.url().map(|u| u.to_string()), self.view.page_title())
    }

    fn cookies(&self, url: &str) -> Vec<String> {
        let Ok(url) = Url::parse(url) else { return Vec::new() };
        self.host
            .servo
            .site_data_manager()
            .cookies_for_url(url, CookieSource::HTTP)
            .iter()
            .map(ToString::to_string)
            .collect()
    }

    /// Servo reads the page back from its own render target once the page has painted. PNG only:
    /// the thumbnail path asks for JPEG and keeps going without one.
    fn capture(&self, png: bool, done: Box<dyn FnOnce(Option<Vec<u8>>)>) -> bool {
        if !png {
            return false;
        }
        self.view.take_screenshot(None, move |result| done(result.ok().and_then(|image| crate::capture::encode_png(&image))));
        true
    }

    fn servo_id(&self) -> Option<servo::WebViewId> {
        Some(self.view.id())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use winit::keyboard::{KeyCode, PhysicalKey};

    #[test]
    fn maps_named_and_character_keys() {
        assert_eq!(logical_key(&WKey::Named(WNamed::Enter)), Some(Key::Named(NamedKey::Enter)));
        assert_eq!(logical_key(&WKey::Named(WNamed::F5)), Some(Key::Named(NamedKey::F5)));
        assert_eq!(logical_key(&WKey::Character("á".into())), Some(Key::Character("á".into())));
        assert_eq!(logical_key(&WKey::Named(WNamed::Space)), Some(Key::Character(" ".into())));
    }

    #[test]
    fn collected_names_come_from_a_string_answer_only() {
        let answer = Ok(JSValue::String(r#"{"c":["ad"],"i":["top"]}"#.to_string()));
        assert_eq!(names_of(&answer), Some((vec!["ad".to_string()], vec!["top".to_string()])));
        assert_eq!(names_of(&Ok(JSValue::Number(1.0))), None);
        assert_eq!(names_of(&Ok(JSValue::String("not json".into()))), None);
        assert_eq!(names_of(&Err(servo::JavaScriptEvaluationError::WebViewNotReady)), None);
    }

    #[test]
    fn maps_physical_codes() {
        assert_eq!(physical_code(&PhysicalKey::Code(KeyCode::KeyA)), Code::KeyA);
        assert_eq!(physical_code(&PhysicalKey::Code(KeyCode::Digit1)), Code::Digit1);
        assert_eq!(physical_code(&PhysicalKey::Code(KeyCode::ArrowLeft)), Code::ArrowLeft);
    }
}

impl Drop for ServoEngine {
    fn drop(&mut self) {
        let mut active = self.host.active.borrow_mut();
        if active.as_ref().map(WebView::id) == Some(self.view.id()) {
            *active = None;
        }
    }
}
