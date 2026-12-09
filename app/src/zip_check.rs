//! Reads a zip's central directory (no inflate) to vet it before anything is written to disk:
//! entry names must stay inside the target folder, no links, no encryption, no zip64, and sane
//! totals. Pure.

const EOCD_SIG: u32 = 0x0605_4b50;
const ENTRY_SIG: u32 = 0x0201_4b50;
const EOCD_LEN: usize = 22;
const ENTRY_LEN: usize = 46;
const MAX_COMMENT: usize = 65_535;
pub const MAX_ENTRIES: usize = 5_000;
pub const MAX_UNPACKED: u64 = 200 * 1024 * 1024;
const S_IFMT: u32 = 0o170_000;
const S_IFLNK: u32 = 0o120_000;
const MADE_BY_UNIX: u8 = 3;

#[derive(Debug, PartialEq, Eq)]
pub enum ZipError {
    Malformed,
    Unsafe,
    TooBig,
}

fn u16_at(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?))
}

fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

/// A relative path made of plain segments: no `..`, no drive, no root, no backslash.
pub fn safe_entry_name(name: &str) -> bool {
    let body = name.strip_suffix('/').unwrap_or(name);
    !body.is_empty()
        && name.len() <= 260
        && !name.chars().any(|c| c.is_control() || matches!(c, '\\' | ':'))
        && body.split('/').all(|segment| !segment.is_empty() && segment != "." && segment != "..")
}

fn find_eocd(zip: &[u8]) -> Option<usize> {
    let earliest = zip.len().saturating_sub(EOCD_LEN + MAX_COMMENT);
    (earliest..=zip.len().checked_sub(EOCD_LEN)?).rev().find(|at| u32_at(zip, *at) == Some(EOCD_SIG))
}

/// One entry: checks it and returns (its size once unpacked, the offset of the next entry).
fn check_entry(cd: &[u8], at: usize) -> Result<(u64, usize), ZipError> {
    let bad = ZipError::Malformed;
    if u32_at(cd, at) != Some(ENTRY_SIG) {
        return Err(bad);
    }
    let flags = u16_at(cd, at + 8).ok_or(ZipError::Malformed)?;
    let size = u32_at(cd, at + 24).ok_or(ZipError::Malformed)?;
    let (name_len, extra_len, comment_len) = (u16_at(cd, at + 28), u16_at(cd, at + 30), u16_at(cd, at + 32));
    let (Some(name_len), Some(extra_len), Some(comment_len)) = (name_len, extra_len, comment_len) else { return Err(bad) };
    let attributes = u32_at(cd, at + 38).ok_or(ZipError::Malformed)? >> 16;
    let made_by_unix = cd.get(at + 5).copied() == Some(MADE_BY_UNIX);
    let name = cd.get(at + ENTRY_LEN..at + ENTRY_LEN + usize::from(name_len)).ok_or(ZipError::Malformed)?;
    let name = std::str::from_utf8(name).map_err(|_| ZipError::Unsafe)?;
    if flags & 1 != 0 || size == u32::MAX || (made_by_unix && attributes & S_IFMT == S_IFLNK) || !safe_entry_name(name) {
        return Err(ZipError::Unsafe);
    }
    Ok((u64::from(size), at + ENTRY_LEN + usize::from(name_len) + usize::from(extra_len) + usize::from(comment_len)))
}

/// Vets the archive; returns the number of entries.
pub fn check(zip: &[u8]) -> Result<usize, ZipError> {
    let eocd = find_eocd(zip).ok_or(ZipError::Malformed)?;
    let count = usize::from(u16_at(zip, eocd + 10).ok_or(ZipError::Malformed)?);
    let (size, offset) = (u32_at(zip, eocd + 12).ok_or(ZipError::Malformed)? as usize, u32_at(zip, eocd + 16).ok_or(ZipError::Malformed)? as usize);
    if count == usize::from(u16::MAX) || offset == u32::MAX as usize {
        return Err(ZipError::Unsafe);
    }
    if count > MAX_ENTRIES {
        return Err(ZipError::TooBig);
    }
    let cd = offset.checked_add(size).and_then(|end| zip.get(offset..end)).ok_or(ZipError::Malformed)?;
    let (mut at, mut total) = (0, 0u64);
    for _ in 0..count {
        let (unpacked, next) = check_entry(cd, at)?;
        total += unpacked;
        at = next;
        if total > MAX_UNPACKED {
            return Err(ZipError::TooBig);
        }
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stored-only zip: central directory entries only (offsets are not followed).
    fn zip_of(entries: &[(&str, u32, u32, u8)]) -> Vec<u8> {
        let mut cd = Vec::new();
        for (name, size, attributes, made_by) in entries {
            let mut e = vec![0u8; ENTRY_LEN];
            e[..4].copy_from_slice(&ENTRY_SIG.to_le_bytes());
            e[5] = *made_by;
            e[24..28].copy_from_slice(&size.to_le_bytes());
            e[28..30].copy_from_slice(&(name.len() as u16).to_le_bytes());
            e[38..42].copy_from_slice(&attributes.to_le_bytes());
            e.extend_from_slice(name.as_bytes());
            cd.extend(e);
        }
        let mut eocd = vec![0u8; EOCD_LEN];
        eocd[..4].copy_from_slice(&EOCD_SIG.to_le_bytes());
        eocd[10..12].copy_from_slice(&(entries.len() as u16).to_le_bytes());
        eocd[12..16].copy_from_slice(&(cd.len() as u32).to_le_bytes());
        eocd[16..20].copy_from_slice(&0u32.to_le_bytes());
        [cd, eocd].concat()
    }

    #[test]
    fn a_normal_extension_passes() {
        let zip = zip_of(&[("manifest.json", 300, 0, 0), ("_locales/en/messages.json", 50, 0, 0), ("icons/", 0, 0, 0)]);
        assert_eq!(check(&zip), Ok(3));
    }

    #[test]
    fn names_that_climb_out_or_name_a_drive_are_unsafe() {
        for name in ["../evil.dll", "a/../../b", "/abs.js", "C:/x.js", "a\\b.js", "a//b", "./a", "", "a/\u{0}b"] {
            assert!(!safe_entry_name(name), "{name:?}");
            assert_eq!(check(&zip_of(&[(name, 1, 0, 0)])), Err(ZipError::Unsafe), "{name:?}");
        }
        assert!(safe_entry_name("a/b.c/d"));
    }

    #[test]
    fn symlinks_are_refused() {
        let attributes = (S_IFLNK | 0o777) << 16;
        assert_eq!(check(&zip_of(&[("link", 1, attributes, MADE_BY_UNIX)])), Err(ZipError::Unsafe));
        assert_eq!(check(&zip_of(&[("file", 1, (0o100_000 | 0o644) << 16, MADE_BY_UNIX)])), Ok(1));
    }

    #[test]
    fn huge_archives_are_refused() {
        assert_eq!(check(&zip_of(&[("a", 150 * 1024 * 1024, 0, 0), ("b", 150 * 1024 * 1024, 0, 0)])), Err(ZipError::TooBig));
    }

    #[test]
    fn garbage_and_truncation_are_malformed_not_a_panic() {
        assert_eq!(check(b""), Err(ZipError::Malformed));
        assert_eq!(check(b"not a zip at all, just text"), Err(ZipError::Malformed));
        let zip = zip_of(&[("manifest.json", 1, 0, 0)]);
        let mut lying = zip;
        let at = lying.len() - EOCD_LEN + 12;
        lying[at..at + 4].copy_from_slice(&1_000_000u32.to_le_bytes());
        assert_eq!(check(&lying), Err(ZipError::Malformed));
    }
}
