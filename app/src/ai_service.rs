//! What the UI may see and change about the AI model choice (bring your own model). The
//! provider (kind, address, model) is plain settings. The API key goes in through
//! `save_key` once and is never returned: the UI reads `keyHints` ("••••1234") only.

use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::Value;

use crate::ai_provider::{self, ConfigError, Kind};
use crate::secret_store::{Secret, SecretStore};
use crate::settings::Settings;

const KINDS: [Kind; 4] = [Kind::Ollama, Kind::LmStudio, Kind::OpenAi, Kind::Anthropic];

#[derive(Debug, PartialEq, Eq)]
pub enum KeyError {
    BadKind,
    /// Empty, too long, or not printable ASCII.
    BadKey,
    Store,
}

/// The AI choice as the UI shows it (`state.ai`).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AiView {
    /// A valid provider is chosen (false is the default: AI off).
    pub configured: bool,
    /// A provider is chosen and, if it needs a key, one is saved.
    pub ready: bool,
    pub kind: Option<&'static str>,
    pub base_url: Option<String>,
    pub model: Option<String>,
    pub needs_key: bool,
    /// Masked key per provider kind that has one saved.
    pub key_hints: BTreeMap<&'static str, String>,
}

/// The masked keys of every provider that has one.
pub fn key_hints(store: &dyn SecretStore) -> BTreeMap<&'static str, String> {
    KINDS.iter().filter_map(|k| store.get(k.id()).map(|s| (k.id(), s.hint()))).collect()
}

pub fn view(settings: &Settings, hints: &BTreeMap<&'static str, String>) -> AiView {
    let config = settings.ai_provider();
    let text = |name: &str| settings.value().get("aiProvider").and_then(|b| b.get(name)).and_then(Value::as_str).map(str::to_string);
    let kind = config.as_ref().map(|c| c.kind);
    let needs_key = kind.is_some_and(Kind::needs_key);
    AiView {
        configured: config.is_some(),
        ready: kind.is_some_and(|k| !k.needs_key() || hints.contains_key(k.id())),
        kind: kind.map(Kind::id),
        base_url: config.as_ref().and(text("baseUrl")),
        model: config.map(|c| c.model),
        needs_key,
        key_hints: hints.clone(),
    }
}

/// `settings` with the provider replaced by the validated choice; nothing changes on error.
pub fn with_provider(settings: &Settings, kind: &str, base_url: &str, model: &str) -> Result<Settings, ConfigError> {
    let config = ai_provider::validate(kind, base_url, model)?;
    let mut value = settings.value().clone();
    value["aiProvider"] = ai_provider::to_settings_block(&config, base_url);
    Settings::from_value(value).ok_or(ConfigError::BadKind)
}

/// `settings` without a provider (back to the default: AI off).
pub fn without_provider(settings: &Settings) -> Settings {
    let mut value = settings.value().clone();
    if let Some(map) = value.as_object_mut() {
        map.remove("aiProvider");
    }
    Settings::from_value(value).unwrap_or_default()
}

/// Saves the key for provider `kind`; returns its mask.
pub fn save_key(store: &dyn SecretStore, kind: &str, key: &str) -> Result<String, KeyError> {
    let kind = Kind::parse(kind).ok_or(KeyError::BadKind)?;
    let secret = Secret::new(key).ok_or(KeyError::BadKey)?;
    store.set(kind.id(), &secret).map_err(|_| KeyError::Store)?;
    Ok(secret.hint())
}

pub fn forget_key(store: &dyn SecretStore, kind: &str) -> Result<(), KeyError> {
    let kind = Kind::parse(kind).ok_or(KeyError::BadKind)?;
    store.delete(kind.id());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::secret_store::MemoryStore;
    use serde_json::json;

    const KEY: &str = "sk-test-0123456789abcdef";

    fn empty() -> Settings {
        Settings::from_value(json!({ "theme": "dark" })).unwrap()
    }

    #[test]
    fn default_view_is_off_and_ready_is_false() {
        let view = view(&empty(), &BTreeMap::new());
        assert_eq!((view.configured, view.ready, view.kind), (false, false, None));
    }

    #[test]
    fn a_saved_key_never_reaches_the_view_or_the_settings() {
        let store = MemoryStore::default();
        let hint = save_key(&store, "openai", KEY).unwrap();
        assert_eq!(hint, "••••cdef");
        let settings = with_provider(&empty(), "openai", "https://api.example.com", "gpt-x").unwrap();
        let shown = serde_json::to_string(&view(&settings, &key_hints(&store))).unwrap();
        assert!(shown.contains("••••cdef") && !shown.contains(KEY) && !shown.contains("0123456789"));
        assert!(!settings.value().to_string().contains("0123456789"));
        assert!(!format!("{:?}", store.get("openai")).contains("0123456789"));
    }

    #[test]
    fn ready_needs_a_key_only_for_remote_providers() {
        let store = MemoryStore::default();
        let remote = with_provider(&empty(), "openai", "https://api.example.com", "m").unwrap();
        assert!(!view(&remote, &key_hints(&store)).ready);
        save_key(&store, "openai", KEY).unwrap();
        assert!(view(&remote, &key_hints(&store)).ready);
        let local = with_provider(&empty(), "ollama", "", "llama3").unwrap();
        assert!(view(&local, &BTreeMap::new()).ready);
    }

    #[test]
    fn bad_providers_change_nothing() {
        assert!(with_provider(&empty(), "openai", "http://api.example.com", "m").is_err());
        assert!(with_provider(&empty(), "openai", "https://api.example.com", "bad model").is_err());
        assert!(with_provider(&empty(), "nope", "", "m").is_err());
    }

    #[test]
    fn bad_keys_and_kinds_are_refused_and_the_store_stays_empty() {
        let store = MemoryStore::default();
        assert_eq!(save_key(&store, "nope", KEY), Err(KeyError::BadKind));
        assert_eq!(save_key(&store, "openai", "sk-abc\r\nX-Evil: 1"), Err(KeyError::BadKey));
        assert_eq!(save_key(&store, "openai", "  "), Err(KeyError::BadKey));
        assert!(key_hints(&store).is_empty());
    }

    #[test]
    fn forgetting_a_key_removes_it() {
        let store = MemoryStore::default();
        save_key(&store, "anthropic", KEY).unwrap();
        forget_key(&store, "anthropic").unwrap();
        assert!(key_hints(&store).is_empty());
        assert_eq!(forget_key(&store, "nope"), Err(KeyError::BadKind));
    }

    #[test]
    fn removing_the_provider_goes_back_to_off() {
        let on = with_provider(&empty(), "ollama", "", "llama3").unwrap();
        let off = without_provider(&on);
        assert!(off.ai_provider().is_none());
        assert_eq!(off.value()["theme"], "dark");
    }
}
