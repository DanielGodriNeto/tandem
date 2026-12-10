//! Engine choices learned per site: from automatic fallbacks and manual swaps.

use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::engine::EngineKind;

#[derive(Default)]
pub struct Rules {
    hosts: BTreeMap<String, EngineKind>,
}

pub fn host_of(url: &str) -> Option<String> {
    let parsed = url::Url::parse(url).ok()?;
    let host = parsed.host_str()?;
    Some(host.trim_start_matches("www.").to_ascii_lowercase())
}

impl Rules {
    pub fn get(&self, url: &str) -> Option<EngineKind> {
        self.hosts.get(&host_of(url)?).copied()
    }

    /// Records the choice; true when it changed something.
    pub fn remember(&mut self, url: &str, kind: EngineKind) -> bool {
        let Some(host) = host_of(url) else { return false };
        self.hosts.insert(host, kind) != Some(kind)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(&self.hosts).unwrap_or_else(|_| "{}".into())
    }

    pub fn from_json(text: &str) -> Self {
        let hosts = serde_json::from_str(text).unwrap_or_default();
        Self { hosts }
    }
}

// ---- persistence (I/O edge) ----

pub(crate) const FILE: &str = "engine-rules.json";

fn rules_path() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA")?;
    Some(PathBuf::from(base).join("Tandem").join(FILE))
}

pub fn load() -> Rules {
    rules_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|t| Rules::from_json(&t))
        .unwrap_or_default()
}

pub fn save(rules: &Rules) {
    let Some(path) = rules_path() else { return };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = crate::store::write_atomic(&path, rules.to_json().as_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_www_and_case() {
        assert_eq!(host_of("https://WWW.Example.com/a").as_deref(), Some("example.com"));
        assert_eq!(host_of("not a url"), None);
    }

    #[test]
    fn remembers_and_reports_changes() {
        let mut r = Rules::default();
        assert!(r.remember("https://a.com/x", EngineKind::Chromium));
        assert!(!r.remember("https://www.a.com/y", EngineKind::Chromium));
        assert_eq!(r.get("https://a.com/z"), Some(EngineKind::Chromium));
        assert!(r.remember("https://a.com/", EngineKind::Servo));
    }

    #[test]
    fn round_trips_json_and_survives_garbage() {
        let mut r = Rules::default();
        r.remember("https://a.com/", EngineKind::Servo);
        assert_eq!(Rules::from_json(&r.to_json()).get("https://a.com/"), Some(EngineKind::Servo));
        assert_eq!(Rules::from_json("garbage").get("https://a.com/"), None);
    }
}
