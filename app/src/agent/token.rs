//! The agent token: 32 random bytes as hex in `%APPDATA%\Tandem\agent.token`,
//! readable only by the current user, compared in constant time.

use std::io::{self, Write};
use std::path::PathBuf;

use super::winsec;

const FILE_NAME: &str = "agent.token";
const TOKEN_BYTES: usize = 32;

/// Where the token lives; the CLI reads the same file.
pub fn path() -> io::Result<PathBuf> {
    crate::store::path(FILE_NAME).ok_or_else(|| io::Error::other("APPDATA is not set"))
}

pub fn is_well_formed(token: &str) -> bool {
    token.len() == TOKEN_BYTES * 2 && token.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Equal strings take the same time to compare as unequal ones of the same length.
pub fn ct_eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut diff = a.len() ^ b.len();
    for (i, x) in a.iter().enumerate() {
        let y = if b.is_empty() { 0 } else { b[i % b.len()] };
        diff |= usize::from(x ^ y);
    }
    diff == 0
}

/// True when `offered` is the expected token. A damaged or cleared token accepts nothing.
pub fn accepts(expected: &str, offered: &str) -> bool {
    is_well_formed(expected) && ct_eq(expected, offered)
}

fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Reads the token, creating the file on first run (or when it is damaged).
pub fn load_or_create() -> io::Result<String> {
    let path = path()?;
    if let Ok(text) = std::fs::read_to_string(&path) {
        let token = text.trim().to_string();
        if is_well_formed(&token) {
            return Ok(token);
        }
    }
    rotate()
}

/// Replaces the token with a fresh one; the old value stops working.
pub fn rotate() -> io::Result<String> {
    let path = path()?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let _ = std::fs::remove_file(&path);
    let token = to_hex(&winsec::random_bytes(TOKEN_BYTES)?);
    let mut file = winsec::create_user_only_file(&path)?;
    file.write_all(token.as_bytes())?;
    Ok(token)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_tokens_match_and_different_ones_do_not() {
        let a = "ab".repeat(32);
        assert!(ct_eq(&a, &a.clone()));
        assert!(!ct_eq(&a, &"ac".repeat(32)));
    }

    #[test]
    fn length_differences_never_match() {
        assert!(!ct_eq("abc", "abcd"));
        assert!(!ct_eq("abcd", "abc"));
        assert!(!ct_eq("", "a"));
        assert!(!ct_eq("a", ""));
        assert!(ct_eq("", ""));
    }

    #[test]
    fn a_cleared_token_accepts_nothing() {
        assert!(!accepts("", ""));
        assert!(!accepts("short", "short"));
        let good = "ab".repeat(32);
        assert!(accepts(&good, &good.clone()));
        assert!(!accepts(&good, ""));
    }

    #[test]
    fn well_formed_means_64_hex_characters() {
        assert!(is_well_formed(&"0f".repeat(32)));
        assert!(!is_well_formed(&"0f".repeat(31)));
        assert!(!is_well_formed(&"zz".repeat(32)));
    }

    #[test]
    fn hex_encoding_is_two_digits_per_byte() {
        assert_eq!(to_hex(&[0, 15, 255]), "000fff");
    }

    #[test]
    fn random_bytes_have_the_requested_length_and_differ() {
        let a = winsec::random_bytes(32).unwrap();
        let b = winsec::random_bytes(32).unwrap();
        assert_eq!(a.len(), 32);
        assert_ne!(a, b);
    }
}
