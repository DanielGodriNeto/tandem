//! The link under the mouse, as the status bar shows it. The text comes from the page's
//! engine, so it is cleaned before it reaches the UI.

/// Longest text kept; a link can be a whole data URL.
const MAX_CHARS: usize = 2048;

/// The text without control or direction-override characters, cut to `MAX_CHARS`;
/// `None` when nothing is left.
pub fn clean(text: &str) -> Option<String> {
    let kept: String = text.chars().filter(|c| !c.is_control() && !is_bidi_mark(*c)).take(MAX_CHARS).collect();
    let kept = kept.trim();
    (!kept.is_empty()).then(|| kept.to_string())
}

fn is_bidi_mark(c: char) -> bool {
    matches!(c, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_passes_through_trimmed() {
        assert_eq!(clean("  https://a.example/x?y=1 ").as_deref(), Some("https://a.example/x?y=1"));
    }

    #[test]
    fn empty_and_blank_text_is_no_link() {
        assert_eq!(clean(""), None);
        assert_eq!(clean(" \t\n"), None);
        assert_eq!(clean("\u{0}\u{202e}"), None);
    }

    #[test]
    fn control_and_direction_characters_are_removed() {
        assert_eq!(clean("https://a.example/\u{202e}fdp.exe\n").as_deref(), Some("https://a.example/fdp.exe"));
    }

    #[test]
    fn long_text_is_cut() {
        assert_eq!(clean(&"a".repeat(5000)).map(|t| t.len()), Some(MAX_CHARS));
    }
}
