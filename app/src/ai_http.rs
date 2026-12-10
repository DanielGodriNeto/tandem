//! One blocking HTTP POST for the AI layer, through WinHTTP. HTTPS for remote hosts; plain HTTP
//! only when the caller says so (validated loopback, see `ai_provider`). No cookies, no
//! redirects (a key must never follow one), capped body. Call it from a worker thread.
//! Nothing here logs or returns the request or response text in an error.

use std::ffi::c_void;

use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Networking::WinHttp::{
    WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse,
    WinHttpSendRequest, WinHttpSetOption, WinHttpSetTimeouts, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_ACCESS_TYPE_NO_PROXY,
    WINHTTP_DISABLE_COOKIES, WINHTTP_DISABLE_REDIRECTS, WINHTTP_FLAG_SECURE, WINHTTP_OPTION_DISABLE_FEATURE, WINHTTP_QUERY_FLAG_NUMBER,
    WINHTTP_QUERY_STATUS_CODE,
};

use crate::ai_provider::Endpoint;

const TIMEOUT_MS: i32 = 120_000;
const CHUNK: usize = 64 * 1024;

#[derive(Debug, PartialEq, Eq)]
pub enum HttpError {
    Network,
    TooBig,
}

pub struct Response {
    pub status: u32,
    pub body: Vec<u8>,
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

/// `POST endpoint + path` with `headers` (name, value) and `body`; the answer's status and body.
pub fn post(endpoint: &Endpoint, path: &str, headers: &[(String, String)], body: &[u8], max_response: usize) -> Result<Response, HttpError> {
    let header_text: String = headers.iter().map(|(k, v)| format!("{k}: {v}\r\n")).collect();
    let wide: Vec<u16> = header_text.encode_utf16().collect();
    let access = if endpoint.https { WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY } else { WINHTTP_ACCESS_TYPE_NO_PROXY };
    let flags = if endpoint.https { WINHTTP_FLAG_SECURE } else { Default::default() };
    // SAFETY: plain WinHTTP calls; every handle is owned by a `Handle`, every pointer outlives its call.
    let request = unsafe {
        let session = Handle::open(WinHttpOpen(&HSTRING::from("Tandem"), access, PCWSTR::null(), PCWSTR::null(), 0))?;
        let _ = WinHttpSetTimeouts(session.0, TIMEOUT_MS, TIMEOUT_MS, TIMEOUT_MS, TIMEOUT_MS);
        let connection = Handle::open(WinHttpConnect(session.0, &HSTRING::from(endpoint.host.as_str()), endpoint.port, 0))?;
        let request = Handle::open(WinHttpOpenRequest(connection.0, &HSTRING::from("POST"), &HSTRING::from(path), PCWSTR::null(), PCWSTR::null(), std::ptr::null(), flags))?;
        let off = (WINHTTP_DISABLE_COOKIES | WINHTTP_DISABLE_REDIRECTS).to_ne_bytes();
        WinHttpSetOption(Some(request.0), WINHTTP_OPTION_DISABLE_FEATURE, Some(&off)).map_err(|_| HttpError::Network)?;
        let length = body.len() as u32;
        WinHttpSendRequest(request.0, Some(&wide), Some(body.as_ptr().cast()), length, length, 0).map_err(|_| HttpError::Network)?;
        WinHttpReceiveResponse(request.0, std::ptr::null_mut()).map_err(|_| HttpError::Network)?;
        (session, connection, request)
    };
    let (status, body) = (status_of(&request.2)?, read_body(&request.2, max_response)?);
    Ok(Response { status, body })
}
