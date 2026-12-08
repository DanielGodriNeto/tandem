//! WebView2 features wry does not wrap: page capture. Every
//! function takes the wry view and goes through its raw WebView2 objects.

use std::ffi::c_void;

use webview2_com::Microsoft::Web::WebView2::Win32::{
    COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_JPEG, COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG,
};
use webview2_com::{CallDevToolsProtocolMethodCompletedHandler, CapturePreviewCompletedHandler};
use windows::core::HSTRING;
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

/// Like `capture`, but through the DevTools protocol (PNG only). Unlike
/// `CapturePreview` it also works while the view is hidden, which is where an
/// agent's tabs live.
pub fn capture_hidden(view: &wry::WebView, done: Box<dyn FnOnce(Option<Vec<u8>>)>) -> bool {
    let handler = CallDevToolsProtocolMethodCompletedHandler::create(Box::new(move |result, json| {
        done(result.ok().and_then(|()| png_from_reply(&json)));
        Ok(())
    }));
    let (method, params) = (HSTRING::from("Page.captureScreenshot"), HSTRING::from(r#"{"format":"png"}"#));
    // SAFETY: the strings and handler outlive the call; WebView2 keeps its own references.
    unsafe { view.webview().CallDevToolsProtocolMethod(&method, &params, &handler) }.is_ok()
}

/// The image in a `Page.captureScreenshot` reply (`{"data":"<base64>"}`).
fn png_from_reply(json: &str) -> Option<Vec<u8>> {
    let reply: serde_json::Value = serde_json::from_str(json).ok()?;
    let bytes = crate::capture::decode_base64(reply.get("data")?.as_str()?)?;
    (u64::try_from(bytes.len()).ok()? <= MAX_CAPTURE && !bytes.is_empty()).then_some(bytes)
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
