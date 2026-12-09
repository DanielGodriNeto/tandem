//! The downloads folder the user picked: checked as text first (`validate`), then against the
//! disk at the moment of use (`resolve`). Only absolute local drive paths pass.

use std::path::{Path, PathBuf};

use crate::print::is_reserved_name;

const BACKSLASH: char = '\\';
const MAX_LEN: usize = 240;
const FORBIDDEN: &[char] = &['<', '>', '"', '|', '?', '*'];

/// A normalised absolute path like `C:\Data\x\Downloads`, or why the text is refused.
/// No UNC, no device paths, no `..`, no relative paths, no reserved names.
pub fn validate(text: &str) -> Result<PathBuf, &'static str> {
    let text = text.trim();
    if text.is_empty() {
        return Err("empty");
    }
    if text.chars().count() > MAX_LEN {
        return Err("too long");
    }
    if text.chars().any(|c| c.is_control() || FORBIDDEN.contains(&c)) {
        return Err("bad character");
    }
    let unified = text.replace('/', r"\");
    let (drive, rest) = split_drive(&unified)?;
    let mut parts = Vec::new();
    for part in rest.split(BACKSLASH).filter(|p| !p.is_empty()) {
        check_part(part)?;
        parts.push(part);
    }
    Ok(PathBuf::from(format!(r"{}:\{}", drive.to_ascii_uppercase(), parts.join(r"\"))))
}

fn split_drive(text: &str) -> Result<(char, &str), &'static str> {
    let mut chars = text.chars();
    let drive = chars.next().filter(char::is_ascii_alphabetic).ok_or("not a drive path")?;
    if chars.next() != Some(':') {
        return Err("not a drive path");
    }
    let rest = &text[2..];
    if !rest.starts_with(BACKSLASH) {
        return Err("not absolute");
    }
    if rest.starts_with(r"\\") {
        return Err("doubled separator");
    }
    Ok((drive, rest))
}

fn check_part(part: &str) -> Result<(), &'static str> {
    if part.contains(':') {
        return Err("bad character");
    }
    if part == "." || part == ".." {
        return Err("traversal");
    }
    if part.ends_with('.') || part.ends_with(' ') {
        return Err("trailing dot or space");
    }
    if is_reserved_name(part) {
        return Err("reserved name");
    }
    Ok(())
}

/// The folder to write into right now: `validate`d, an existing directory, and not a network
/// share. The path is canonicalised, so a mapped network drive shows up as `\\?\UNC\...` and
/// is refused; a junction pointing at a share is refused the same way.
pub fn resolve(text: &str) -> Result<PathBuf, &'static str> {
    let wanted = validate(text)?;
    if !wanted.is_dir() {
        return Err("not a folder");
    }
    let real = wanted.canonicalize().map_err(|_| "not reachable")?;
    if is_network(&real) {
        return Err("network path");
    }
    Ok(wanted)
}

fn is_network(real: &Path) -> bool {
    let text = real.to_string_lossy().to_ascii_uppercase();
    text.starts_with(r"\\?\UNC\") || (text.starts_with(r"\\") && !text.starts_with(r"\\?\"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_absolute_drive_paths_and_normalises_them() {
        let cases = [
            (r"C:\Data\x\Downloads", r"C:\Data\x\Downloads"),
            ("D:/Dl", r"D:\Dl"),
            (r"  e:\a\b\  ", r"E:\a\b"),
            (r"C:\", r"C:\"),
            (r"C:\My Files\ação", r"C:\My Files\ação"),
        ];
        for (input, want) in cases {
            assert_eq!(validate(input), Ok(PathBuf::from(want)), "{input}");
        }
    }

    #[test]
    fn refuses_network_device_relative_and_traversal_paths() {
        let cases = [
            r"\\server\share",
            "//server/share",
            r"\\?\C:\x",
            r"\\.\C:\",
            r"C:\a\..\b",
            r"C:\..",
            r"C:\a\.\b",
            r"relative\path",
            r"\rooted",
            "C:",
            "C:a",
            r"C:\a:b",
            r"C:\a:stream",
            r"C:\con",
            r"C:\x\NUL.txt",
            r"C:\a\<b",
            r"C:\a\b?",
            r"C:\a. ",
            r"C:\a.",
            "",
            "   ",
            "C:\\a\u{0}b",
            "C:\\a\nb",
            r"1:\a",
        ];
        for input in cases {
            assert!(validate(input).is_err(), "{input:?}");
        }
        assert!(validate(&format!(r"C:\{}", "a".repeat(300))).is_err());
    }

    #[test]
    fn resolve_needs_an_existing_folder() {
        let text = std::env::temp_dir().to_string_lossy().to_string();
        assert!(resolve(&text).is_ok(), "{text}");
        assert_eq!(resolve(&format!(r"{text}\godri-no-such-folder-xyz")), Err("not a folder"));
        assert_eq!(resolve(r"\\server\share"), Err("not a drive path"));
    }

    #[test]
    fn network_paths_are_recognised_after_canonicalising() {
        assert!(is_network(Path::new(r"\\?\UNC\server\share\x")));
        assert!(is_network(Path::new(r"\\server\share")));
        assert!(!is_network(Path::new(r"\\?\C:\Data")));
        assert!(!is_network(Path::new(r"C:\Data")));
    }
}
