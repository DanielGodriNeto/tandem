//! Phase 0 spike: one winit window, Servo paints the left half,
//! a WebView2 (Chromium) child view covers the right half.

use std::cell::RefCell;
use std::error::Error;
use std::rc::Rc;

use servo::{
    EventLoopWaker, RenderingContext, Servo, ServoBuilder, WebView, WebViewBuilder,
    WindowRenderingContext,
};
use url::Url;
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalPosition, LogicalSize, PhysicalSize};
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy};
use winit::raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use winit::window::{Window, WindowId};

const SERVO_URL: &str = "https://servo.org/";
const CHROMIUM_URL: &str = "https://docs.google.com/";

fn main() -> Result<(), Box<dyn Error>> {
    rustls::crypto::aws_lc_rs::default_provider()
        .install_default()
        .map_err(|_| "crypto provider already installed")?;
    let event_loop = EventLoop::with_user_event().build()?;
    let mut app = App::Initial(Waker(event_loop.create_proxy()));
    Ok(event_loop.run_app(&mut app)?)
}

struct AppState {
    window: Window,
    servo: Servo,
    rendering_context: Rc<WindowRenderingContext>,
    servo_view: RefCell<Option<WebView>>,
    chromium_view: wry::WebView,
}

impl servo::WebViewDelegate for AppState {
    fn notify_new_frame_ready(&self, _: WebView) {
        self.window.request_redraw();
    }
}

enum App {
    Initial(Waker),
    Running(Rc<AppState>),
}

fn half_bounds(size: LogicalSize<f64>) -> wry::Rect {
    let half = size.width / 2.0;
    wry::Rect {
        position: LogicalPosition::new(half, 0.0).into(),
        size: LogicalSize::new(half, size.height).into(),
    }
}

fn start(event_loop: &ActiveEventLoop, waker: &Waker) -> Rc<AppState> {
    let attrs = Window::default_attributes()
        .with_title("Tandem — fase 0 (Servo | Chromium)")
        .with_inner_size(LogicalSize::new(1400.0, 860.0));
    let window = event_loop.create_window(attrs).expect("window");
    let display = event_loop.display_handle().expect("display handle");
    let handle = window.window_handle().expect("window handle");
    let rendering_context = Rc::new(
        WindowRenderingContext::new(display, handle, window.inner_size())
            .expect("servo rendering context"),
    );
    let _ = rendering_context.make_current();

    let servo = ServoBuilder::default()
        .event_loop_waker(Box::new(waker.clone()))
        .build();
    servo.setup_logging();

    let logical = window.inner_size().to_logical::<f64>(window.scale_factor());
    let chromium_view = wry::WebViewBuilder::new()
        .with_url(CHROMIUM_URL)
        .with_bounds(half_bounds(logical))
        .build_as_child(&window)
        .expect("webview2 child");

    let state = Rc::new(AppState {
        window,
        servo,
        rendering_context,
        servo_view: RefCell::new(None),
        chromium_view,
    });
    let view = WebViewBuilder::new(&state.servo, state.rendering_context.clone())
        .url(Url::parse(SERVO_URL).expect("static url"))
        .delegate(state.clone())
        .build();
    *state.servo_view.borrow_mut() = Some(view);
    state
}

fn on_resize(state: &AppState, size: PhysicalSize<u32>) {
    if let Some(view) = state.servo_view.borrow().as_ref() {
        view.resize(size);
    }
    let logical = size.to_logical::<f64>(state.window.scale_factor());
    let _ = state.chromium_view.set_bounds(half_bounds(logical));
}

impl ApplicationHandler<WakerEvent> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if let Self::Initial(waker) = self {
            *self = Self::Running(start(event_loop, waker));
        }
    }

    fn user_event(&mut self, _: &ActiveEventLoop, _: WakerEvent) {
        if let Self::Running(state) = self {
            state.servo.spin_event_loop();
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Self::Running(state) = self else { return };
        state.servo.spin_event_loop();
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => {
                if let Some(view) = state.servo_view.borrow().as_ref() {
                    view.paint();
                }
                state.rendering_context.present();
            }
            WindowEvent::Resized(size) => on_resize(state, size),
            _ => {}
        }
    }
}

#[derive(Clone)]
struct Waker(EventLoopProxy<WakerEvent>);

#[derive(Debug)]
struct WakerEvent;

impl EventLoopWaker for Waker {
    fn clone_box(&self) -> Box<dyn EventLoopWaker> {
        Box::new(self.clone())
    }

    fn wake(&self) {
        let _ = self.0.send_event(WakerEvent);
    }
}
