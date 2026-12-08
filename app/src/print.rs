//! "Save as PDF": file names and the never-overwrite rule. The printing itself is WebView2's
//! (`webview2_ext::print_to_pdf`).

use std::fs::OpenOptions;
use std::path::{Path, PathBuf};

use crate::downloads::unique_path;

/// Longest page title kept in a file name, in characters.
const MAX_NAME_CHARS: usize = 80;
const FALLBACK_NAME: &str = "pagina";
/// Names Windows refuses for a file whatever the extension.
const RESERVED: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8", "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// A safe `*.pdf` file name for a page title: no path or reserved characters, no reserved
/// device names, bounded length, `pagina.pdf` when nothing usable is left.
pub fn pdf_name(title: &str) -> String {
    let cleaned: String = title.chars().map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { ' ' } else { c }).collect();
    let words = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let bounded: String = words.chars().take(MAX_NAME_CHARS).collect();
    let stem = bounded.trim_matches(|c: char| c == '.' || c.is_whitespace());
    let stem = if stem.is_empty() || RESERVED.iter().any(|r| stem.eq_ignore_ascii_case(r)) { FALLBACK_NAME } else { stem };
    format!("{stem}.pdf")
}

/// Claims a free path for the PDF of `title` in `dir` by creating an empty file there, so
/// nothing can take the name between now and the save. `None` when the folder is not writable.
pub fn reserve_pdf(dir: &Path, title: &str) -> Option<PathBuf> {
    if dir.as_os_str().is_empty() || !dir.is_dir() {
        return None;
    }
    // `taken` creates the file when the name is free; creating it is what claims it.
    let path = unique_path(dir, &pdf_name(title), |candidate| OpenOptions::new().write(true).create_new(true).open(candidate).is_err());
    path.is_file().then_some(path)
}

/// Toast text for a saved PDF: the file name only, never the full path.
pub fn saved_message(path: &Path) -> String {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    format!("PDF salvo em Downloads: {name}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_become_safe_file_names() {
        assert_eq!(pdf_name("Rust: a linguagem / guia?"), "Rust a linguagem guia.pdf");
        assert_eq!(pdf_name("  ..evil..  "), "evil.pdf");
        assert_eq!(pdf_name("../../Windows/System32"), "Windows System32.pdf");
        assert_eq!(pdf_name("a\u{0}b\nc"), "a b c.pdf");
    }

    #[test]
    fn empty_or_reserved_titles_use_the_fallback() {
        for title in ["", "   ", "???", "con", "NUL", "...", "lpt1"] {
            assert_eq!(pdf_name(title), "pagina.pdf", "{title}");
        }
        assert_eq!(pdf_name("console"), "console.pdf");
    }

    #[test]
    fn long_titles_are_cut() {
        let name = pdf_name(&"x".repeat(500));
        assert_eq!(name.chars().count(), MAX_NAME_CHARS + 4);
        assert!(name.ends_with(".pdf"));
    }

    #[test]
    fn reserving_never_reuses_a_name() {
        let dir = std::env::temp_dir().join(format!("godri-pdf-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let first = reserve_pdf(&dir, "Doc").unwrap();
        let second = reserve_pdf(&dir, "Doc").unwrap();
        assert_eq!(first.file_name().unwrap(), "Doc.pdf");
        assert_eq!(second.file_name().unwrap(), "Doc (1).pdf");
        std::fs::write(&first, b"keep").unwrap();
        let third = reserve_pdf(&dir, "Doc").unwrap();
        assert_eq!(std::fs::read(&first).unwrap(), b"keep");
        assert_eq!(third.file_name().unwrap(), "Doc (2).pdf");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_missing_folder_reserves_nothing() {
        assert_eq!(reserve_pdf(Path::new(""), "Doc"), None);
        assert_eq!(reserve_pdf(Path::new("C:/definitely/not/here"), "Doc"), None);
    }

    #[test]
    fn the_toast_names_only_the_file() {
        assert_eq!(saved_message(Path::new("C:/Users/x/Downloads/Doc.pdf")), "PDF salvo em Downloads: Doc.pdf");
    }
}
