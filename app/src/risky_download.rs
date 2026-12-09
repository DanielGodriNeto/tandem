//! Files that can run code when opened: Godri asks before saving one.

use crate::agent::{log, winsec};

/// Extensions Windows runs or installs on open (lowercase, no dot).
const RUNNABLE: &[&str] = &[
    "exe", "msi", "msp", "msix", "msixbundle", "appx", "appxbundle", "bat", "cmd", "com", "scr", "pif", "ps1", "psm1", "ps1xml", "vbs", "vbe",
    "js", "jse", "wsf", "wsh", "hta", "cpl", "lnk", "reg", "jar", "dll", "inf", "scf", "url", "gadget", "application", "msc",
    // Disk images (mounted without the web mark), macro documents, scripts and other openers.
    "chm", "appinstaller", "xll", "iso", "img", "vhd", "vhdx", "docm", "dotm", "xlsm", "xlam", "pptm", "ppam", "sldm", "settingcontent-ms",
    "library-ms", "theme", "themepack", "sct", "ws", "wsc", "mht", "mhtml", "py", "pyw", "ps2", "msh", "diagcab", "jnlp", "xbap",
];

/// True when the last extension of `name` is one that runs code. Windows ignores trailing
/// dots and spaces, so `setup.exe.` and `setup.exe ` count too; the last extension decides,
/// so `report.pdf.exe` is runnable and `setup.exe.txt` is not. Anything from the first `:` on is
/// dropped, so alternate data stream names such as `a.exe::$DATA` are judged by the file name.
pub fn is_runnable(name: &str) -> bool {
    // NTFS stream syntax (`a.exe::$DATA`, `a.exe:stream`) names the same file as `a.exe`.
    let name = name.split(':').next().unwrap_or_default();
    let trimmed = name.trim_end_matches(|c: char| c == '.' || c.is_whitespace());
    let Some((_, ext)) = trimmed.rsplit_once('.') else { return false };
    let ext = ext.trim().to_ascii_lowercase();
    RUNNABLE.contains(&ext.as_str())
}

/// Direction overrides can make `fdp.exe` read as `exe.pdf`; they never reach the dialog.
fn is_bidi_mark(c: char) -> bool {
    matches!(c, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// A file name as a dialog may show it: no control or direction characters, at most 120.
pub fn display_name(name: &str) -> String {
    name.chars().filter(|c| !c.is_control() && !is_bidi_mark(*c)).take(120).collect()
}

/// The question text: the file name (cleaned, cut) and the site it comes from.
pub fn question(url: &str, name: &str) -> String {
    let name = display_name(name);
    format!("\"{name}\" de {} pode executar código no seu computador.\n\nBaixar mesmo assim?", log::host_of(url))
}

/// Asks the user (default No). True when the download may go on.
pub fn confirm(url: &str, name: &str) -> bool {
    winsec::confirm("Godri: baixar arquivo executável", &question(url, name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runnable_extensions_are_found_in_any_case_with_tricks() {
        for name in ["setup.exe", "A.EXE", "x.Msi", "run.bat", "a.cmd", "s.ps1", "x.scr", "v.vbs", "j.js", "l.lnk", "setup.exe.", "setup.exe  ", "report.pdf.exe", ".exe", "a.b.c.hta"] {
            assert!(is_runnable(name), "{name}");
        }
    }

    #[test]
    fn disk_images_macro_documents_and_other_openers_are_runnable() {
        for name in [
            "a.chm", "a.appinstaller", "a.xll", "a.iso", "a.img", "a.vhd", "a.vhdx", "a.docm", "a.xlsm", "a.pptm", "a.settingcontent-ms", "a.library-ms",
            "a.theme", "a.themepack", "a.sct", "a.ws", "a.mht", "a.py", "a.pyw", "a.ps2", "a.msh", "a.diagcab", "a.jnlp", "a.xbap", "a.dotm", "a.xlam", "a.ppam",
            "a.sldm", "a.wsc", "a.mhtml",
        ] {
            assert!(is_runnable(name), "{name}");
        }
    }

    #[test]
    fn alternate_data_stream_names_are_judged_by_the_file_name() {
        for name in ["a.exe::$DATA", "a.exe:Zone.Identifier", "a.EXE::$data", "x.ps1:evil", "a.exe.::$DATA", "a.exe :s"] {
            assert!(is_runnable(name), "{name}");
        }
        for name in ["a.txt::$DATA", "a.txt:x.exe", "notes:", ":x.exe", "a:b.exe"] {
            assert!(!is_runnable(name), "{name}");
        }
    }

    #[test]
    fn documents_and_lookalikes_are_not_runnable() {
        for name in ["photo.png", "setup.exe.txt", "exe", "notes", "archive.zip", "a.json", "x.jsx", "", "...", "readme.", "c.exec"] {
            assert!(!is_runnable(name), "{name}");
        }
    }

    #[test]
    fn the_question_names_the_file_and_the_site_and_drops_control_characters() {
        let text = question("https://dl.example.com/path/x", "bad\u{202e}\nname.exe");
        assert!(text.contains("dl.example.com"));
        assert!(text.contains("name.exe"));
        assert!(!text.contains("bad\nname") && !text.contains('\u{202e}'));
        assert!(question("https://a.b/", &"x".repeat(500)).len() < 300);
    }
}
