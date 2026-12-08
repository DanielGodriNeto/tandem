//! Picks an engine for a URL and turns address-bar text into a URL.

use crate::engine::EngineKind;
use crate::rules::Rules;
use crate::settings::EnginePolicy;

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

/// Chooses the engine for `url` under the user's policy.
/// Auto: learned rules, then the built-in list, else Servo.
/// Servo: always Servo, except sites known to be broken there (the built-in
/// list and sites learned as needing Chromium). Chromium: always Chromium.
pub fn pick_engine(url: &str, rules: &Rules, policy: EnginePolicy) -> EngineKind {
    match policy {
        EnginePolicy::Chromium => EngineKind::Chromium,
        EnginePolicy::Auto => rules.get(url).unwrap_or_else(|| default_engine(url)),
        EnginePolicy::Servo => {
            let broken = rules.get(url) == Some(EngineKind::Chromium)
                || default_engine(url) == EngineKind::Chromium;
            if broken {
                EngineKind::Chromium
            } else {
                EngineKind::Servo
            }
        }
    }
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

/// Search page and query parameter for a settings engine name.
fn search_page(engine: &str) -> (&'static str, &'static str) {
    match engine {
        "google" => ("https://www.google.com/search", "q"),
        "bing" => ("https://www.bing.com/search", "q"),
        "brave" => ("https://search.brave.com/search", "q"),
        "startpage" => ("https://www.startpage.com/sp/search", "query"),
        _ => ("https://duckduckgo.com/", "q"),
    }
}

/// Turns address-bar text into a URL; plain text becomes a search on `search_engine`.
pub fn to_url(text: &str, search_engine: &str) -> String {
    let text = text.trim();
    const SCHEMES: &[&str] = &["http://", "https://", "about:", "data:", "file:", "tandem://"];
    if SCHEMES.iter().any(|s| text.starts_with(s)) {
        return text.to_string();
    }
    let looks_like_host = !text.contains(' ') && text.contains('.');
    if looks_like_host {
        return format!("https://{text}");
    }
    search_url(text, search_engine)
}

/// A search on `search_engine` for `text`, whatever the text looks like (never an address).
pub fn search_url(text: &str, search_engine: &str) -> String {
    let (page, param) = search_page(search_engine);
    let mut search = url::Url::parse(page).expect("static url");
    search.query_pairs_mut().append_pair(param, text);
    search.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pick(url: &str) -> EngineKind {
        pick_engine(url, &Rules::default(), EnginePolicy::Auto)
    }

    #[test]
    fn search_url_never_treats_text_as_an_address() {
        for text in ["javascript:alert(1)", "file:///C:/x", "example.com", "https://a.com"] {
            let url = search_url(text, "duckduckgo");
            assert!(url.starts_with("https://duckduckgo.com/?q="), "{url}");
            assert!(!url.contains("javascript:alert"), "{url}");
        }
        assert!(search_url("a b", "google").starts_with("https://www.google.com/search?q=a+b"));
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
        assert_eq!(pick_engine("https://youtube.com/watch", &rules, EnginePolicy::Auto), EngineKind::Servo);
        assert_eq!(pick_engine("https://servo.org/x", &rules, EnginePolicy::Auto), EngineKind::Chromium);
    }

    #[test]
    fn servo_policy_sticks_to_servo_except_known_broken_sites() {
        let rules = Rules::default();
        let servo = |u| pick_engine(u, &rules, EnginePolicy::Servo);
        assert_eq!(servo("https://servo.org/"), EngineKind::Servo);
        assert_eq!(servo("https://www.youtube.com/"), EngineKind::Chromium);
        let mut learned = Rules::default();
        learned.remember("https://a.com/", EngineKind::Chromium);
        assert_eq!(pick_engine("https://a.com/", &learned, EnginePolicy::Servo), EngineKind::Chromium);
    }

    #[test]
    fn chromium_policy_always_chromium() {
        let mut rules = Rules::default();
        rules.remember("https://servo.org/", EngineKind::Servo);
        assert_eq!(pick_engine("https://servo.org/", &rules, EnginePolicy::Chromium), EngineKind::Chromium);
    }

    #[test]
    fn turns_text_into_urls() {
        assert_eq!(to_url("servo.org", "duckduckgo"), "https://servo.org");
        assert_eq!(to_url("https://a.b/c", "duckduckgo"), "https://a.b/c");
        assert_eq!(to_url("tandem://settings", "google"), "tandem://settings");
        assert!(to_url("rust ownership", "duckduckgo").starts_with("https://duckduckgo.com/?q=rust+ownership"));
    }

    #[test]
    fn search_uses_the_chosen_engine() {
        assert!(to_url("a b", "google").starts_with("https://www.google.com/search?q=a+b"));
        assert!(to_url("a b", "bing").starts_with("https://www.bing.com/search?q=a+b"));
        assert!(to_url("a b", "brave").starts_with("https://search.brave.com/search?q=a+b"));
        assert!(to_url("a b", "startpage").contains("startpage.com/sp/search?query=a+b"));
        assert!(to_url("a b", "unknown").starts_with("https://duckduckgo.com/"));
    }
}
