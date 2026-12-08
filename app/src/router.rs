//! Picks an engine for a URL and turns address-bar text into a URL.

use crate::engine::EngineKind;
use crate::rules::Rules;

/// Sites known to need Chromium (DRM, heavy web apps, WebRTC).
const CHROMIUM_HOSTS: &[&str] = &[
    "docs.google.com",
    "mail.google.com",
    "drive.google.com",
    "accounts.google.com",
    "web.whatsapp.com",
    "youtube.com",
    "netflix.com",
    "open.spotify.com",
    "discord.com",
    "meet.google.com",
    "figma.com",
];

/// Learned rules win; then the built-in list; Servo otherwise.
pub fn pick_engine(url: &str, rules: &Rules) -> EngineKind {
    rules.get(url).unwrap_or_else(|| default_engine(url))
}

fn default_engine(url: &str) -> EngineKind {
    let Ok(parsed) = url::Url::parse(url) else {
        return EngineKind::Servo;
    };
    let Some(host) = parsed.host_str() else {
        return EngineKind::Servo;
    };
    let needs_chromium = CHROMIUM_HOSTS
        .iter()
        .any(|h| host == *h || host.ends_with(&format!(".{h}")));
    if needs_chromium {
        EngineKind::Chromium
    } else {
        EngineKind::Servo
    }
}

pub fn to_url(text: &str) -> String {
    let text = text.trim();
    const SCHEMES: &[&str] = &["http://", "https://", "about:", "data:", "file:"];
    if SCHEMES.iter().any(|s| text.starts_with(s)) {
        return text.to_string();
    }
    let looks_like_host = !text.contains(' ') && text.contains('.');
    if looks_like_host {
        return format!("https://{text}");
    }
    let mut search = url::Url::parse("https://duckduckgo.com/").expect("static url");
    search.query_pairs_mut().append_pair("q", text);
    search.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pick(url: &str) -> EngineKind {
        pick_engine(url, &Rules::default())
    }

    #[test]
    fn routes_known_hosts_to_chromium() {
        assert_eq!(pick("https://www.youtube.com/watch"), EngineKind::Chromium);
        assert_eq!(pick("https://docs.google.com/x"), EngineKind::Chromium);
    }

    #[test]
    fn defaults_to_servo() {
        assert_eq!(pick("https://servo.org/"), EngineKind::Servo);
        assert_eq!(pick("not a url"), EngineKind::Servo);
    }

    #[test]
    fn does_not_match_lookalike_hosts() {
        assert_eq!(pick("https://notyoutube.com/"), EngineKind::Servo);
    }

    #[test]
    fn learned_rules_override_defaults() {
        let mut rules = Rules::default();
        rules.remember("https://www.youtube.com/", EngineKind::Servo);
        rules.remember("https://servo.org/", EngineKind::Chromium);
        assert_eq!(pick_engine("https://youtube.com/watch", &rules), EngineKind::Servo);
        assert_eq!(pick_engine("https://servo.org/x", &rules), EngineKind::Chromium);
    }

    #[test]
    fn turns_text_into_urls() {
        assert_eq!(to_url("servo.org"), "https://servo.org");
        assert_eq!(to_url("https://a.b/c"), "https://a.b/c");
        assert!(to_url("rust ownership").starts_with("https://duckduckgo.com/?q=rust+ownership"));
    }
}
