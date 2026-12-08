//! Servo engine: one Servo instance and one child window shared by all
//! Servo tabs; only the active tab is painted.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use euclid::Scale;
use servo::{
    EventLoopWaker, InputEvent, Key, KeyState, KeyboardEvent, Modifiers, MouseButton,
    MouseButtonAction, MouseButtonEvent, MouseMoveEvent, NamedKey, RenderingContext, Servo,
    ServoBuilder, WebView, WebViewBuilder, WebViewDelegate, WheelDelta, WheelEvent, WheelMode,
    WindowRenderingContext,
};
use servo::{Code, DevicePoint, Location};
use url::Url;
use winit::dpi::{LogicalPosition, LogicalSize, PhysicalPosition};
use winit::event::{ElementState, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoopProxy};
use winit::keyboard::{Key as WKey, NamedKey as WNamed};
use winit::raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use winit::window::{Window, WindowId};

use crate::engine::{Bounds, Engine, EngineKind};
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

struct Delegate(EventLoopProxy<UserEvent>);

impl WebViewDelegate for Delegate {
    fn notify_new_frame_ready(&self, _: WebView) {
        let _ = self.0.send_event(UserEvent::ServoFrame);
    }

    fn notify_url_changed(&self, _: WebView, _: Url) {
        let _ = self.0.send_event(UserEvent::PageChanged);
    }

    fn notify_page_title_changed(&self, _: WebView, _: Option<String>) {
        let _ = self.0.send_event(UserEvent::PageChanged);
    }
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
}

impl ServoHost {
    pub fn new(
        event_loop: &ActiveEventLoop,
        parent: &Window,
        bounds: Bounds,
        proxy: EventLoopProxy<UserEvent>,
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
            .event_loop_waker(Box::new(Waker(proxy.clone())))
            .build();
        servo.setup_logging();
        Rc::new(Self {
            window,
            servo,
            context,
            delegate: Rc::new(Delegate(proxy)),
            active: RefCell::new(None),
            cursor: Cell::new(PhysicalPosition::new(0.0, 0.0)),
            modifiers: Cell::new(Modifiers::empty()),
            frames: Cell::new(0),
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
            code: Code::Unidentified,
            location: Location::Standard,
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

fn logical_key(key: &WKey) -> Option<Key> {
    let named = match key {
        WKey::Character(s) => return Some(Key::Character(s.to_string())),
        WKey::Named(n) => n,
        _ => return None,
    };
    let mapped = match named {
        WNamed::Enter => NamedKey::Enter,
        WNamed::Backspace => NamedKey::Backspace,
        WNamed::Tab => NamedKey::Tab,
        WNamed::Escape => NamedKey::Escape,
        WNamed::Delete => NamedKey::Delete,
        WNamed::ArrowLeft => NamedKey::ArrowLeft,
        WNamed::ArrowRight => NamedKey::ArrowRight,
        WNamed::ArrowUp => NamedKey::ArrowUp,
        WNamed::ArrowDown => NamedKey::ArrowDown,
        WNamed::Home => NamedKey::Home,
        WNamed::End => NamedKey::End,
        WNamed::PageUp => NamedKey::PageUp,
        WNamed::PageDown => NamedKey::PageDown,
        WNamed::Space => return Some(Key::Character(" ".into())),
        _ => return None,
    };
    Some(Key::Named(mapped))
}

pub struct ServoEngine {
    host: Rc<ServoHost>,
    view: WebView,
}

impl ServoEngine {
    pub fn new(host: Rc<ServoHost>, url: &str) -> Self {
        let url = Url::parse(url).unwrap_or_else(|_| Url::parse("about:blank").expect("static"));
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

    fn forward(&self) {
        if self.view.can_go_forward() {
            self.view.go_forward(1);
        }
    }

    fn reload(&self) {
        self.view.reload();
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
}

impl Drop for ServoEngine {
    fn drop(&mut self) {
        let mut active = self.host.active.borrow_mut();
        if active.as_ref().map(WebView::id) == Some(self.view.id()) {
            *active = None;
        }
    }
}
