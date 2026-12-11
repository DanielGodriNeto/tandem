//! Small pure helpers about tabs: internal pages and group colors.

const INTERNAL_PREFIX: &str = "godri://";
/// The scheme of the product's previous name. Old saved sessions, settings and typed addresses
/// may still carry it: it counts as internal (never loaded into an engine) and is rewritten
/// to `godri://` where a URL enters the app.
const LEGACY_INTERNAL_PREFIX: &str = "tandem://";
const GROUP_COLORS: &[&str] =
    &["#4fa3a5", "#e8743b", "#7b6fd6", "#c0556f", "#6aa84f", "#d6a73b", "#4a86c8", "#9a6b4f"];

/// Internal pages (`godri://start`, `godri://settings`) have no engine. The legacy
/// `tandem://` alias is internal too, so it can never reach a network engine.
pub fn is_internal(url: &str) -> bool {
    url.starts_with(INTERNAL_PREFIX) || url.starts_with(LEGACY_INTERNAL_PREFIX)
}

/// `tandem://x` becomes `godri://x`; every other URL is returned as it is.
pub fn canonical_internal(url: &str) -> std::borrow::Cow<'_, str> {
    match url.strip_prefix(LEGACY_INTERNAL_PREFIX) {
        Some(rest) => std::borrow::Cow::Owned(format!("{INTERNAL_PREFIX}{rest}")),
        None => std::borrow::Cow::Borrowed(url),
    }
}

/// Tab title shown for a URL before the page reports its own.
pub fn initial_title(url: &str) -> String {
    match url {
        "godri://start" => "Nova aba".into(),
        "godri://settings" => "Configurações".into(),
        other => other.into(),
    }
}

/// Stable color for a group name.
pub fn group_color(name: &str) -> &'static str {
    let sum = name.bytes().fold(0usize, |acc, b| acc.wrapping_mul(31).wrapping_add(b as usize));
    GROUP_COLORS[sum % GROUP_COLORS.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_internal_urls() {
        assert!(is_internal("godri://start"));
        assert!(is_internal("godri://settings"));
        assert!(!is_internal("https://godri.example/"));
        assert!(!is_internal("https://tandem.example/tandem://x"));
    }

    #[test]
    fn the_legacy_scheme_is_internal_and_rewritten() {
        assert!(is_internal("tandem://start"));
        assert_eq!(canonical_internal("tandem://settings"), "godri://settings");
        assert_eq!(canonical_internal("godri://start"), "godri://start");
        assert_eq!(canonical_internal("https://a.com/?u=tandem://x"), "https://a.com/?u=tandem://x");
    }

    #[test]
    fn titles_for_internal_pages() {
        assert_eq!(initial_title("godri://start"), "Nova aba");
        assert_eq!(initial_title("https://a.com/"), "https://a.com/");
    }

    #[test]
    fn group_colors_are_stable_and_from_the_palette() {
        assert_eq!(group_color("Trabalho"), group_color("Trabalho"));
        assert!(GROUP_COLORS.contains(&group_color("Estudo")));
        assert!(GROUP_COLORS.contains(&group_color("")));
    }
}
