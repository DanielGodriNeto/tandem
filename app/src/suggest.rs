//! Search suggestions from the user's search engine. Opt-in: what the user types is sent to
//! the engine only when `searchSuggest` is on. This file builds the request and reads the
//! answer; `winhttp` does the network call.

use std::sync::atomic::AtomicU64;

use serde_json::Value;
use url::form_urlencoded;

const MAX_SUGGESTIONS: usize = 6;
const MAX_TEXT: usize = 100;
const MAX_PHRASE: usize = 200;

/// The newest request number; an older request that has not started yet is dropped.
pub static LATEST: AtomicU64 = AtomicU64::new(0);

/// Where to ask: an HTTPS host and the path with the query.
#[derive(Debug, PartialEq)]
pub struct Request {
    pub host: &'static str,
    pub path: String,
}

/// May this text leave the machine? No empty text, no long text, and nothing that looks like
/// an address with a user name or password (`https://user:pass@host`, `user:pass@host`).
pub fn may_send(text: &str) -> bool {
    let text = text.trim();
    if text.is_empty() || text.chars().count() > MAX_TEXT || text.contains(char::is_control) {
        return false;
    }
    let first_word = text.split_whitespace().next().unwrap_or("");
    let after_scheme = first_word.split_once("://").map_or(first_word, |(_, rest)| rest);
    let authority = after_scheme.split(['/', '?', '#']).next().unwrap_or("");
    !authority.contains('@')
}

pub fn request(engine: &str, text: &str) -> Option<Request> {
    let q: String = form_urlencoded::byte_serialize(text.trim().as_bytes()).collect();
    let (host, path) = match engine {
        "duckduckgo" => ("duckduckgo.com", format!("/ac/?type=list&q={q}")),
        "google" => ("suggestqueries.google.com", format!("/complete/search?client=firefox&q={q}")),
        "bing" => ("api.bing.com", format!("/osjson.aspx?query={q}")),
        "brave" => ("search.brave.com", format!("/api/suggest?q={q}")),
        _ => return None,
    };
    Some(Request { host, path })
}

/// The phrases of an answer: DuckDuckGo sends `[{"phrase":..}]`, the others `["text",[..]]`.
pub fn parse(body: &str) -> Vec<String> {
    let Ok(value) = serde_json::from_str::<Value>(body) else { return Vec::new() };
    let Some(array) = value.as_array() else { return Vec::new() };
    let phrases: Vec<&str> = match array.as_slice() {
        [Value::String(_), Value::Array(list), ..] => list.iter().filter_map(Value::as_str).collect(),
        list => list.iter().filter_map(|v| v.get("phrase")?.as_str()).collect(),
    };
    let mut out: Vec<String> = Vec::new();
    for phrase in phrases.into_iter().map(str::trim) {
        let fits = !phrase.is_empty() && phrase.chars().count() <= MAX_PHRASE && !phrase.contains(char::is_control);
        if fits && !out.iter().any(|p| p == phrase) {
            out.push(phrase.to_string());
        }
    }
    out.truncate(MAX_SUGGESTIONS);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credentials_and_odd_text_stay_home() {
        for text in ["https://bob:hunter2@example.com/x", "bob:hunter2@example.com", "ftp://u@h", "", "   ", "a\u{7}b"] {
            assert!(!may_send(text), "{text:?}");
        }
        assert!(!may_send(&"x".repeat(101)));
    }

    #[test]
    fn plain_searches_and_addresses_go() {
        for text in ["rust book", "https://example.com/a?b=c@d", "mail me@x.com", "yo"] {
            assert!(may_send(text), "{text:?}");
        }
    }

    #[test]
    fn each_engine_has_its_https_endpoint_and_encodes_the_text() {
        let r = request("google", " c++ & rust ").unwrap();
        assert_eq!((r.host, r.path.as_str()), ("suggestqueries.google.com", "/complete/search?client=firefox&q=c%2B%2B+%26+rust"));
        assert_eq!(request("duckduckgo", "a").unwrap().host, "duckduckgo.com");
        assert_eq!(request("bing", "a").unwrap().path, "/osjson.aspx?query=a");
        assert_eq!(request("brave", "a").unwrap().host, "search.brave.com");
        assert_eq!(request("startpage", "a"), None);
        assert_eq!(request("evil", "a"), None);
    }

    #[test]
    fn reads_both_answer_shapes() {
        assert_eq!(parse(r#"["ru",["rust","ruby","rust"],[],{}]"#), ["rust", "ruby"]);
        assert_eq!(parse(r#"[{"phrase":"rust"},{"phrase":" rails "},{"x":1}]"#), ["rust", "rails"]);
    }

    #[test]
    fn bad_answers_give_nothing() {
        for body in ["", "<html>", "{}", "[]", r#"["a",5]"#, r#"[1,2]"#, r#"["a",["\u0007"]]"#] {
            assert!(parse(body).is_empty(), "{body:?}");
        }
    }

    #[test]
    fn answers_are_capped() {
        let list: Vec<String> = (0..20).map(|i| format!("\"s{i}\"")).collect();
        assert_eq!(parse(&format!("[\"s\",[{}]]", list.join(","))).len(), MAX_SUGGESTIONS);
        let long = format!("[\"s\",[\"{}\"]]", "x".repeat(201));
        assert!(parse(&long).is_empty());
    }
}
