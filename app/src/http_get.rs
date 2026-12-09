//! A blocking HTTPS GET through Windows' WinHTTP (no extra crate). Certificates are checked by
//! the system, redirects are followed but never from HTTPS down to HTTP (the WinHTTP default),
//! and the body is capped. Call it from a worker thread, never the event loop.

use std::ffi::c_void;

use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Networking::WinHttp::{
    WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest,
    WinHttpSetTimeouts, INTERNET_DEFAULT_HTTPS_PORT, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE, WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE,
};

const TIMEOUT_MS: i32 = 30_000;
const CHUNK: usize = 64 * 1024;

#[derive(Debug, PartialEq, Eq)]
pub enum HttpError {
    Network,
    Status(u32),
    TooBig,
}

/// A WinHTTP handle that closes itself.
struct Handle(*mut c_void);

impl Handle {
    fn open(raw: *mut c_void) -> Result<Self, HttpError> {
        if raw.is_null() { Err(HttpError::Network) } else { Ok(Self(raw)) }
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: the handle came from WinHTTP and is closed exactly once, here.
        let _ = unsafe { WinHttpCloseHandle(self.0) };
    }
}

fn status_of(request: &Handle) -> Result<u32, HttpError> {
    let (mut status, mut size) = (0u32, 4u32);
    // SAFETY: `status` is 4 writable bytes and `size` says so.
    unsafe {
        WinHttpQueryHeaders(request.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, PCWSTR::null(), Some(std::ptr::from_mut(&mut status).cast()), &mut size, std::ptr::null_mut())
    }
    .map_err(|_| HttpError::Network)?;
    Ok(status)
}

fn send(request: &Handle) -> Result<(), HttpError> {
    // SAFETY: the request handle is open; no body, no extra headers.
    unsafe {
        WinHttpSendRequest(request.0, None, None, 0, 0, 0).map_err(|_| HttpError::Network)?;
        WinHttpReceiveResponse(request.0, std::ptr::null_mut()).map_err(|_| HttpError::Network)
    }
}

fn read_body(request: &Handle, max: usize) -> Result<Vec<u8>, HttpError> {
    let (mut body, mut chunk) = (Vec::new(), vec![0u8; CHUNK]);
    loop {
        let mut read = 0u32;
        // SAFETY: `chunk` is CHUNK writable bytes.
        unsafe { WinHttpReadData(request.0, chunk.as_mut_ptr().cast(), CHUNK as u32, &mut read) }.map_err(|_| HttpError::Network)?;
        if read == 0 {
            return Ok(body);
        }
        if body.len() + read as usize > max {
            return Err(HttpError::TooBig);
        }
        body.extend_from_slice(&chunk[..read as usize]);
    }
}

/// Fetches `https://host/path_and_query` and returns the body of a 200 answer.
pub fn get(host: &str, path_and_query: &str, max: usize) -> Result<Vec<u8>, HttpError> {
    // SAFETY: plain WinHTTP calls; every handle is owned by a `Handle` and closed on drop.
    let (_session, _connection, request) = unsafe {
        let session = Handle::open(WinHttpOpen(&HSTRING::from("Godri"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, PCWSTR::null(), PCWSTR::null(), 0))?;
        let _ = WinHttpSetTimeouts(session.0, TIMEOUT_MS, TIMEOUT_MS, TIMEOUT_MS, TIMEOUT_MS);
        let connection = Handle::open(WinHttpConnect(session.0, &HSTRING::from(host), INTERNET_DEFAULT_HTTPS_PORT, 0))?;
        let request = Handle::open(WinHttpOpenRequest(connection.0, &HSTRING::from("GET"), &HSTRING::from(path_and_query), PCWSTR::null(), PCWSTR::null(), std::ptr::null(), WINHTTP_FLAG_SECURE))?;
        (session, connection, request)
    };
    send(&request)?;
    match status_of(&request)? {
        200 => read_body(&request, max),
        other => Err(HttpError::Status(other)),
    }
}
