//! WebView2 features wry does not wrap: page capture and tab audio. Every
//! function takes the wry view and goes through its raw WebView2 objects.

use std::ffi::c_void;

use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2_8, COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_JPEG, COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG,
};
use webview2_com::{CapturePreviewCompletedHandler, IsDocumentPlayingAudioChangedEventHandler};
use windows::core::{Interface, BOOL};
use windows::Win32::System::Com::{IStream, STATFLAG_NONAME, STATSTG, STREAM_SEEK_SET};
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
