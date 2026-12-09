//! One small HTTPS GET through WinHTTP (already part of Windows, no extra crate). No cookies,
//! no redirects, no credentials, short timeouts, a capped body. Used for search suggestions.

use std::ffi::c_void;
use std::time::{Duration, Instant};

use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Networking::WinHttp::{
    WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryHeaders, WinHttpReadData,
    WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetOption, WinHttpSetTimeouts, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
    WINHTTP_DISABLE_COOKIES, WINHTTP_DISABLE_REDIRECTS, WINHTTP_FLAG_SECURE, WINHTTP_OPTION_DISABLE_FEATURE,
    WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE,
};

const TIMEOUT: Duration = Duration::from_secs(1);
const TIMEOUT_MS: i32 = 1000;
const MAX_BODY: usize = 64 * 1024;
const HTTPS_PORT: u16 = 443;

/// A WinHTTP handle that closes itself.
struct Handle(*mut c_void);

impl Handle {
    fn open(raw: *mut c_void) -> Option<Self> {
        (!raw.is_null()).then_some(Self(raw))
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: `self.0` came from a WinHTTP open call and is closed once, here.
        let _ = unsafe { WinHttpCloseHandle(self.0) };
    }
}

/// The body of `https://host/path` when the answer is 200 and fits, within about one second.
pub fn get(host: &str, path: &str) -> Option<Vec<u8>> {
    let deadline = Instant::now() + TIMEOUT;
    // SAFETY: plain WinHTTP calls on handles owned by `Handle`; every pointer outlives its call.
    unsafe {
        let session = Handle::open(WinHttpOpen(w!("Mozilla/5.0"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, PCWSTR::null(), PCWSTR::null(), 0))?;
        WinHttpSetTimeouts(session.0, TIMEOUT_MS, TIMEOUT_MS, TIMEOUT_MS, TIMEOUT_MS).ok()?;
        let connection = Handle::open(WinHttpConnect(session.0, &HSTRING::from(host), HTTPS_PORT, 0))?;
        let request = Handle::open(WinHttpOpenRequest(connection.0, w!("GET"), &HSTRING::from(path), PCWSTR::null(), PCWSTR::null(), std::ptr::null(), WINHTTP_FLAG_SECURE))?;
        let off = (WINHTTP_DISABLE_COOKIES | WINHTTP_DISABLE_REDIRECTS).to_ne_bytes();
        WinHttpSetOption(Some(request.0), WINHTTP_OPTION_DISABLE_FEATURE, Some(&off)).ok()?;
        WinHttpSendRequest(request.0, None, None, 0, 0, 0).ok()?;
        WinHttpReceiveResponse(request.0, std::ptr::null_mut()).ok()?;
        (status(&request) == Some(200)).then_some(())?;
        read_body(&request, deadline)
    }
}

/// SAFETY: `request` must be a request handle whose response has arrived.
unsafe fn status(request: &Handle) -> Option<u32> {
    let mut code = 0u32;
    let mut size = size_of::<u32>() as u32;
    let flags = WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER;
    WinHttpQueryHeaders(request.0, flags, PCWSTR::null(), Some(&mut code as *mut u32 as *mut c_void), &mut size, std::ptr::null_mut()).ok()?;
    Some(code)
}

/// SAFETY: `request` must be a request handle whose response has arrived.
unsafe fn read_body(request: &Handle, deadline: Instant) -> Option<Vec<u8>> {
    let mut body = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        if Instant::now() > deadline {
            return None;
        }
        let mut read = 0u32;
        WinHttpReadData(request.0, chunk.as_mut_ptr() as *mut c_void, chunk.len() as u32, &mut read).ok()?;
        if read == 0 {
            return Some(body);
        }
        body.extend_from_slice(&chunk[..read as usize]);
        if body.len() > MAX_BODY {
            return None;
        }
    }
}
