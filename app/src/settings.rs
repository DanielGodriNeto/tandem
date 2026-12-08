//! The UI's settings object, stored verbatim; the core reads only the few
//! fields it needs, each with a default for missing or invalid values.

use serde_json::Value;

use crate::store;

const FILE: &str = "settings.json";
const SEARCH_ENGINES: &[&str] = &["duckduckgo", "google", "bing", "brave", "startpage"];
const DEFAULT_SEARCH: &str = "duckduckgo";
const DEFAULT_HIBERNATE_MINUTES: u64 = 15;

/// Which engine opens web pages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnginePolicy {
    Auto,
    Servo,
    Chromium,
}

#[derive(Clone, Debug)]
pub struct Settings(Value);

impl Default for Settings {
    fn default() -> Self {
        Self(Value::Object(serde_json::Map::new()))
    }
}

impl Settings {
    /// Accepts only a JSON object; anything else yields `None`.
    pub fn from_value(value: Value) -> Option<Self> {
        value.is_object().then_some(Self(value))
    }

    pub fn value(&self) -> &Value {
        &self.0
    }

    /// One of the known engine names; `duckduckgo` otherwise.
    pub fn search_engine(&self) -> &str {
        let name = self.0.get("searchEngine").and_then(Value::as_str).unwrap_or(DEFAULT_SEARCH);
        SEARCH_ENGINES.iter().find(|e| **e == name).copied().unwrap_or(DEFAULT_SEARCH)
    }

    pub fn engine_policy(&self) -> EnginePolicy {
        match self.0.get("enginePolicy").and_then(Value::as_str) {
            Some("servo") => EnginePolicy::Servo,
            Some("chromium") => EnginePolicy::Chromium,
            _ => EnginePolicy::Auto,
        }
    }

    /// Idle minutes before a tab is unloaded; 0 means never.
    pub fn hibernate_minutes(&self) -> u64 {
        let Some(value) = self.0.get("hibernateMinutes") else { return DEFAULT_HIBERNATE_MINUTES };
        value
            .as_u64()
            .or_else(|| value.as_f64().filter(|f| *f >= 0.0).map(|f| f as u64))
            .unwrap_or(DEFAULT_HIBERNATE_MINUTES)
    }

    pub fn auto_group(&self) -> bool {
        self.0.get("autoGroup").and_then(Value::as_bool).unwrap_or(true)
    }

    pub fn restore_session(&self) -> bool {
        self.0.get("restoreSession").and_then(Value::as_bool).unwrap_or(true)
    }
}

pub fn load() -> Settings {
    store::load::<Value>(FILE).and_then(Settings::from_value).unwrap_or_default()
}

pub fn save(settings: &Settings) {
    store::save(FILE, settings.value());
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn settings(v: Value) -> Settings {
        Settings::from_value(v).unwrap()
    }

    #[test]
    fn defaults_when_empty() {
        let s = Settings::default();
        assert_eq!(s.search_engine(), "duckduckgo");
        assert_eq!(s.engine_policy(), EnginePolicy::Auto);
        assert_eq!(s.hibernate_minutes(), 15);
        assert!(s.restore_session());
    }

    #[test]
    fn reads_valid_values() {
        let s = settings(json!({
            "searchEngine": "brave", "enginePolicy": "chromium",
            "hibernateMinutes": 0, "restoreSession": false
        }));
        assert_eq!(s.search_engine(), "brave");
        assert_eq!(s.engine_policy(), EnginePolicy::Chromium);
        assert_eq!(s.hibernate_minutes(), 0);
        assert!(!s.restore_session());
        assert_eq!(settings(json!({"enginePolicy": "servo"})).engine_policy(), EnginePolicy::Servo);
    }

    #[test]
    fn invalid_values_fall_back_to_defaults() {
        let s = settings(json!({
            "searchEngine": "evil", "enginePolicy": 3,
            "hibernateMinutes": "x", "restoreSession": "yes"
        }));
        assert_eq!(s.search_engine(), "duckduckgo");
        assert_eq!(s.engine_policy(), EnginePolicy::Auto);
        assert_eq!(s.hibernate_minutes(), 15);
        assert!(s.restore_session());
        assert_eq!(settings(json!({"hibernateMinutes": -5})).hibernate_minutes(), 15);
    }

    #[test]
    fn only_objects_are_accepted_and_kept_whole() {
        assert!(Settings::from_value(json!([1])).is_none());
        let s = settings(json!({"theme": "dark", "startPage": {"city": "x"}}));
        assert_eq!(s.value()["startPage"]["city"], "x");
    }
}
