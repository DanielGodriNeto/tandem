//! Small pure helpers about tabs: internal pages and group colors.

const INTERNAL_PREFIX: &str = "tandem://";
const GROUP_COLORS: &[&str] =
    &["#4fa3a5", "#e8743b", "#7b6fd6", "#c0556f", "#6aa84f", "#d6a73b", "#4a86c8", "#9a6b4f"];

/// Internal pages (`tandem://start`, `tandem://settings`) have no engine.
pub fn is_internal(url: &str) -> bool {
    url.starts_with(INTERNAL_PREFIX)
}

/// Tab title shown for a URL before the page reports its own.
pub fn initial_title(url: &str) -> String {
    match url {
        "tandem://start" => "Nova aba".into(),
        "tandem://settings" => "Configurações".into(),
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
        assert!(is_internal("tandem://start"));
        assert!(is_internal("tandem://settings"));
        assert!(!is_internal("https://tandem.example/"));
    }

    #[test]
    fn titles_for_internal_pages() {
        assert_eq!(initial_title("tandem://start"), "Nova aba");
        assert_eq!(initial_title("https://a.com/"), "https://a.com/");
    }

    #[test]
    fn group_colors_are_stable_and_from_the_palette() {
        assert_eq!(group_color("Trabalho"), group_color("Trabalho"));
        assert!(GROUP_COLORS.contains(&group_color("Estudo")));
        assert!(GROUP_COLORS.contains(&group_color("")));
    }
}
