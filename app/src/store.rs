//! Disk persistence under `%APPDATA%\Tandem\` (the I/O edge). Pure data
//! types live elsewhere; this module only reads and writes JSON files.

use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::Serialize;

fn data_dir() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA")?;
    Some(PathBuf::from(base).join("Tandem"))
}

/// Reads and parses `name`; `None` when missing or corrupt.
pub fn load<T: DeserializeOwned>(name: &str) -> Option<T> {
    let text = std::fs::read_to_string(data_dir()?.join(name)).ok()?;
    serde_json::from_str(&text).ok()
}

/// Serializes `value` and writes it to `name` atomically.
pub fn save<T: Serialize>(name: &str, value: &T) {
    let Some(dir) = data_dir() else { return };
    let Ok(text) = serde_json::to_vec(value) else { return };
    let _ = std::fs::create_dir_all(&dir);
    let _ = write_atomic(&dir.join(name), &text);
}

/// Writes to a sibling temp file, then renames over `path`, so a crash
/// never leaves a half-written file behind.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut temp = path.as_os_str().to_owned();
    temp.push(".tmp");
    let temp = PathBuf::from(temp);
    std::fs::write(&temp, bytes)?;
    std::fs::rename(&temp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atomic_write_replaces_content_and_leaves_no_temp() {
        let dir = std::env::temp_dir().join(format!("tandem-store-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("a.json");
        write_atomic(&file, b"one").unwrap();
        write_atomic(&file, b"two").unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), b"two");
        assert!(!dir.join("a.json.tmp").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
