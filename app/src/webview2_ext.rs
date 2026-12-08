//! WebView2 features wry does not wrap: page capture, tab audio and key events. Every
//! function takes the wry view and goes through its raw WebView2 objects.

use std::ffi::c_void;

use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2_8, COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_JPEG, COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG,
    COREWEBVIEW2_KEY_EVENT_KIND, COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN, COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN,
};
use webview2_com::{AcceleratorKeyPressedEventHandler, CapturePreviewCompletedHandler, FocusChangedEventHandler, IsDocumentPlayingAudioChangedEventHandler};
use windows::core::{Interface, BOOL};
use windows::Win32::System::Com::{IStream, STATFLAG_NONAME, STATSTG, STREAM_SEEK_SET};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VIRTUAL_KEY, VK_CONTROL, VK_MENU, VK_SHIFT};
use windows::Win32::UI::Shell::SHCreateMemStream;
use wry::WebViewExtWindows;

/// Largest capture accepted, in bytes.
const MAX_CAPTURE: u64 = 16 * 1024 * 1024;

/// Takes a picture of the visible page. `done` gets the image bytes, or `None`
/// when the capture failed. Runs on the event-loop thread. False when the
/// capture could not even start.
pub fn capture(view: &wry::WebView, png: bool, done: Box<dyn FnOnce(Option<Vec<u8>>)>) -> bool {
    // SAFETY: SHCreateMemStream(None) makes an empty, growable in-memory stream.
    let Some(stream) = (unsafe { SHCreateMemStream(None) }) else { return false };
    let format = if png { COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG } else { COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_JPEG };
    let reader = stream.clone();
    let handler = CapturePreviewCompletedHandler::create(Box::new(move |result| {
        done(result.ok().and_then(|()| read_all(&reader)));
        Ok(())
    }));
    // SAFETY: the stream and handler outlive the call; WebView2 holds its own references.
    unsafe { view.webview().CapturePreview(format, &stream, &handler) }.is_ok()
}

/// Everything in `stream`, from the start; `None` when empty or too large.
fn read_all(stream: &IStream) -> Option<Vec<u8>> {
    // SAFETY: plain COM calls on a stream we own; `buffer` is as long as the size we pass.
    unsafe {
        let mut stat = STATSTG::default();
        stream.Stat(&mut stat, STATFLAG_NONAME).ok()?;
        if stat.cbSize == 0 || stat.cbSize > MAX_CAPTURE {
            return None;
        }
        stream.Seek(0, STREAM_SEEK_SET, None).ok()?;
        let mut buffer = vec![0u8; stat.cbSize as usize];
        let mut read = 0u32;
        let size = u32::try_from(buffer.len()).ok()?;
        stream.Read(buffer.as_mut_ptr() as *mut c_void, size, Some(&mut read)).ok().ok()?;
        buffer.truncate(read as usize);
        Some(buffer)
    }
}

fn audio_view(view: &wry::WebView) -> Option<ICoreWebView2_8> {
    view.webview().cast::<ICoreWebView2_8>().ok()
}

/// True while the page is producing sound (even when muted).
pub fn playing_audio(view: &wry::WebView) -> bool {
    let Some(core) = audio_view(view) else { return false };
    let mut flag = BOOL(0);
    // SAFETY: `flag` is a valid out pointer for the call.
    unsafe { core.IsDocumentPlayingAudio(&mut flag) }.is_ok() && flag.as_bool()
}

/// True while the page is muted.
pub fn is_muted(view: &wry::WebView) -> bool {
    let Some(core) = audio_view(view) else { return false };
    let mut flag = BOOL(0);
    // SAFETY: `flag` is a valid out pointer for the call.
    unsafe { core.IsMuted(&mut flag) }.is_ok() && flag.as_bool()
}

/// Mutes or unmutes the page's sound.
pub fn set_muted(view: &wry::WebView, muted: bool) {
    if let Some(core) = audio_view(view) {
        // SAFETY: plain property set on a live view.
        let _ = unsafe { core.SetIsMuted(muted) };
    }
}

/// Calls `changed` whenever the page starts or stops making sound.
pub fn on_audio_change(view: &wry::WebView, changed: impl Fn() + 'static) {
    let Some(core) = audio_view(view) else { return };
    let handler = IsDocumentPlayingAudioChangedEventHandler::create(Box::new(move |_, _| {
        changed();
        Ok(())
    }));
    let mut token = 0i64;
    // SAFETY: the handler is reference counted by WebView2 for the life of the view.
    let _ = unsafe { core.add_IsDocumentPlayingAudioChanged(&handler, &mut token) };
}

/// Calls `pressed` with the key code and modifiers for every key-down the
/// page is about to receive; `pressed` returns true to keep the page from
/// seeing it. Runs on the event-loop thread.
pub fn on_key_down(view: &wry::WebView, pressed: impl Fn(u32, bool, bool, bool) -> bool + 'static) {
    let handler = AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
        let Some(args) = args else { return Ok(()) };
        let mut kind = COREWEBVIEW2_KEY_EVENT_KIND(0);
        let mut vk = 0u32;
        // SAFETY: plain out-parameter reads on the event args WebView2 passed in.
        unsafe {
            args.KeyEventKind(&mut kind)?;
            args.VirtualKey(&mut vk)?;
        }
        let down = kind == COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN || kind == COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN;
        if down && pressed(vk, held(VK_CONTROL), held(VK_SHIFT), held(VK_MENU)) {
            // SAFETY: the event args are valid for the duration of the callback.
            unsafe { args.SetHandled(true)? };
        }
        Ok(())
    }));
    let mut token = 0i64;
    // SAFETY: the handler is reference counted by WebView2 for the life of the view.
    let _ = unsafe { view.controller().add_AcceleratorKeyPressed(&handler, &mut token) };
}

/// Calls `got` whenever the view takes the keyboard focus (a click inside the
/// page does it). Runs on the event-loop thread.
pub fn on_got_focus(view: &wry::WebView, got: impl Fn() + 'static) {
    let handler = FocusChangedEventHandler::create(Box::new(move |_, _| {
        got();
        Ok(())
    }));
    let mut token = 0i64;
    // SAFETY: the handler is reference counted by WebView2 for the life of the view.
    let _ = unsafe { view.controller().add_GotFocus(&handler, &mut token) };
}

/// True while the virtual key `vk` is held down.
fn held(vk: VIRTUAL_KEY) -> bool {
    // SAFETY: GetKeyState has no preconditions.
    unsafe { GetKeyState(i32::from(vk.0)) < 0 }
}
