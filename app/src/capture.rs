//! Page-capture helpers that need no WebView2: data URLs for the UI and the
//! rules for where an agent may save a screenshot.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const MAX_PATH_CHARS: usize = 240;

/// `data:<mime>;base64,<bytes>` for handing an image to the UI.
pub fn data_url(mime: &str, bytes: &[u8]) -> String {
    let mut out = String::with_capacity(mime.len() + 13 + bytes.len().div_ceil(3) * 4);
    out.push_str("data:");
    out.push_str(mime);
    out.push_str(";base64,");
    for chunk in bytes.chunks(3) {
        let n = (u32::from(chunk[0]) << 16) | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8) | u32::from(*chunk.get(2).unwrap_or(&0));
        out.push(B64[(n >> 18) as usize & 63] as char);
        out.push(B64[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { B64[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { B64[n as usize & 63] as char } else { '=' });
    }
    out
}

/// Decodes standard base64 (padding optional); `None` on any other character.
pub fn decode_base64(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    let (mut bits, mut count) = (0u32, 0u32);
    for byte in text.trim_end_matches('=').bytes() {
        let value = B64.iter().position(|&c| c == byte)? as u32;
        bits = (bits << 6) | value;
        count += 6;
        if count >= 8 {
            count -= 8;
            out.push((bits >> count) as u8);
            bits &= (1 << count) - 1;
        }
    }
    Some(out)
}

/// Checks a screenshot destination: an absolute local `.png` path, with no
/// parent segments, no network share and no alternate data stream.
pub fn check_screenshot_path(text: &str) -> Result<PathBuf, &'static str> {
    let path = Path::new(text);
    let drive_colon = text.char_indices().filter(|&(_, c)| c == ':').map(|(i, _)| i).collect::<Vec<_>>();
    let ok = text.chars().count() <= MAX_PATH_CHARS
        && path.is_absolute()
        && !text.starts_with("\\\\")
        && !text.starts_with("//")
        && drive_colon == [1]
        && !text.contains('\0')
        && text.split(['\\', '/']).all(|part| part != "." && part != "..")
        && path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("png"))
        && path.file_name().is_some();
    ok.then(|| path.to_path_buf()).ok_or("bad_path")
}

/// Writes `bytes` to `path`. Without `force` an existing file is never touched.
pub fn save_screenshot(path: &Path, bytes: &[u8], force: bool) -> Result<(), &'static str> {
    let mut options = OpenOptions::new();
    options.write(true);
    if force {
        options.create(true).truncate(true);
    } else {
        options.create_new(true);
    }
    let mut file = options.open(path).map_err(|e| match e.kind() {
        std::io::ErrorKind::AlreadyExists => "file_exists",
        _ => "write_failed",
    })?;
    file.write_all(bytes).map_err(|_| "write_failed")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_known_vectors() {
        assert_eq!(data_url("x/y", b""), "data:x/y;base64,");
        assert_eq!(data_url("x/y", b"f"), "data:x/y;base64,Zg==");
        assert_eq!(data_url("x/y", b"fo"), "data:x/y;base64,Zm8=");
        assert_eq!(data_url("x/y", b"foo"), "data:x/y;base64,Zm9v");
        assert_eq!(data_url("x/y", b"foobar"), "data:x/y;base64,Zm9vYmFy");
    }

    #[test]
    fn base64_round_trips_and_rejects_junk() {
        for sample in [&b""[..], b"f", b"fo", b"foo", b"foob", &[0u8, 255, 254, 32, 98][..]] {
            let url = data_url("x/y", sample);
            let text = url.strip_prefix("data:x/y;base64,").unwrap();
            assert_eq!(decode_base64(text).as_deref(), Some(sample));
        }
        assert_eq!(decode_base64("Zm9v!"), None);
    }

    #[test]
    fn accepts_absolute_png_paths() {
        assert!(check_screenshot_path(r"C:\Users\a\shots\page.png").is_ok());
        assert!(check_screenshot_path(r"D:\x.PNG").is_ok());
    }

    #[test]
    fn rejects_unsafe_paths() {
        for bad in [
            "page.png",
            r"shots\page.png",
            r"C:\a\..\b.png",
            r"\server\share\a.png",
            r"C:\a\b.png:stream",
            r"C:\a\b.txt",
            r"C:\a\b",
            r"C:\a\.\b.png",
            r"\a\b.png",
            "",
        ] {
            assert_eq!(check_screenshot_path(bad), Err("bad_path"), "{bad}");
        }
        assert!(check_screenshot_path(&format!(r"C:\{}.png", "a".repeat(300))).is_err());
    }

    #[test]
    fn never_overwrites_without_force() {
        let dir = std::env::temp_dir().join(format!("tandem-shot-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("a.png");
        save_screenshot(&file, b"one", false).unwrap();
        assert_eq!(save_screenshot(&file, b"two", false), Err("file_exists"));
        assert_eq!(std::fs::read(&file).unwrap(), b"one");
        save_screenshot(&file, b"two", true).unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), b"two");
        assert_eq!(save_screenshot(&dir.join("missing").join("b.png"), b"x", false), Err("write_failed"));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
