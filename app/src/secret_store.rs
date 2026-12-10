//! API keys live only in the Windows Credential Manager (the I/O edge for secrets).
//! A key is never written to `settings.json`, logs, traces or IPC: the UI gets `hint()` only.

use std::collections::HashMap;
use std::sync::Mutex;

use windows::core::{HSTRING, PWSTR};
use windows::Win32::Security::Credentials::{
    CredDeleteW, CredFree, CredReadW, CredWriteW, CREDENTIALW, CRED_FLAGS, CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC,
};

/// Credential Manager's own limit for a blob.
const MAX_SECRET_BYTES: usize = 2560;
const TARGET_PREFIX: &str = "Tandem/ai/";

/// A secret that cannot be printed by accident: `Debug` hides it and it has no `Serialize`.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    /// `None` when empty, over the Credential Manager limit, or not printable ASCII (a key with
    /// a line break would let it forge HTTP headers).
    pub fn new(text: &str) -> Option<Self> {
        let text = text.trim();
        let printable = text.chars().all(|c| c.is_ascii_graphic());
        (!text.is_empty() && text.len() <= MAX_SECRET_BYTES && printable).then(|| Self(text.to_string()))
    }

    /// The raw text. Call it only where the key goes out in an `Authorization` header.
    pub fn expose(&self) -> &str {
        &self.0
    }

    /// What the UI may show: `••••1234` (last four characters), or `••••` for short keys.
    pub fn hint(&self) -> String {
        let chars: Vec<char> = self.0.chars().collect();
        if chars.len() < 12 {
            return "••••".into();
        }
        format!("••••{}", chars[chars.len() - 4..].iter().collect::<String>())
    }
}

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Secret(<hidden>)")
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct SecretError;

/// Where keys are kept, by account name (one per provider).
pub trait SecretStore {
    fn get(&self, account: &str) -> Option<Secret>;
    fn set(&self, account: &str, secret: &Secret) -> Result<(), SecretError>;
    fn delete(&self, account: &str) -> bool;
}

/// The Windows Credential Manager, per user, local machine only.
pub struct CredentialManager;

fn target(account: &str) -> HSTRING {
    HSTRING::from(format!("{TARGET_PREFIX}{account}"))
}

impl SecretStore for CredentialManager {
    fn get(&self, account: &str) -> Option<Secret> {
        let name = target(account);
        let mut found: *mut CREDENTIALW = std::ptr::null_mut();
        // SAFETY: `name` outlives the call; on success `found` points to a block we free below.
        unsafe { CredReadW(&name, CRED_TYPE_GENERIC, None, &mut found) }.ok()?;
        // SAFETY: CredReadW succeeded, so `found` is valid and its blob has `CredentialBlobSize` bytes.
        let text = unsafe {
            let cred = &*found;
            let empty = cred.CredentialBlob.is_null() || cred.CredentialBlobSize == 0;
            let text = if empty {
                None
            } else {
                String::from_utf8(std::slice::from_raw_parts(cred.CredentialBlob, cred.CredentialBlobSize as usize).to_vec()).ok()
            };
            CredFree(found.cast());
            text
        };
        Secret::new(&text?)
    }

    fn set(&self, account: &str, secret: &Secret) -> Result<(), SecretError> {
        let mut name = target(account).to_string().encode_utf16().chain([0]).collect::<Vec<u16>>();
        let mut blob = secret.expose().as_bytes().to_vec();
        let cred = CREDENTIALW {
            Flags: CRED_FLAGS(0),
            Type: CRED_TYPE_GENERIC,
            TargetName: PWSTR(name.as_mut_ptr()),
            CredentialBlobSize: blob.len() as u32,
            CredentialBlob: blob.as_mut_ptr(),
            Persist: CRED_PERSIST_LOCAL_MACHINE,
            ..Default::default()
        };
        // SAFETY: `cred` points at `name` and `blob`, both alive for the call; the API copies them.
        let written = unsafe { CredWriteW(&cred, 0) };
        blob.fill(0);
        written.map_err(|_| SecretError)
    }

    fn delete(&self, account: &str) -> bool {
        // SAFETY: plain call with an owned string.
        unsafe { CredDeleteW(&target(account), CRED_TYPE_GENERIC, None) }.is_ok()
    }
}

/// An in-memory store for tests of the code above it.
#[derive(Default)]
pub struct MemoryStore(Mutex<HashMap<String, Secret>>);

impl SecretStore for MemoryStore {
    fn get(&self, account: &str) -> Option<Secret> {
        self.0.lock().ok()?.get(account).cloned()
    }

    fn set(&self, account: &str, secret: &Secret) -> Result<(), SecretError> {
        self.0.lock().map_err(|_| SecretError)?.insert(account.into(), secret.clone());
        Ok(())
    }

    fn delete(&self, account: &str) -> bool {
        self.0.lock().map(|mut m| m.remove(account).is_some()).unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_never_shows_the_key() {
        let secret = Secret::new("sk-live-abcdef123456").unwrap();
        assert!(!format!("{secret:?}").contains("abcdef"));
        assert!(!format!("{:?}", Some(&secret)).contains("abcdef"));
    }

    #[test]
    fn hint_shows_only_the_last_four_of_a_long_key() {
        assert_eq!(Secret::new("sk-live-abcdef123456").unwrap().hint(), "••••3456");
        assert_eq!(Secret::new("short").unwrap().hint(), "••••");
    }

    #[test]
    fn empty_and_oversized_keys_are_refused() {
        assert!(Secret::new("   ").is_none());
        assert!(Secret::new(&"a".repeat(MAX_SECRET_BYTES + 1)).is_none());
        assert!(Secret::new("sk-abc\r\nX-Evil: 1").is_none());
        assert!(Secret::new("sk with space").is_none());
    }

    #[test]
    fn memory_store_round_trips() {
        let store = MemoryStore::default();
        let secret = Secret::new("sk-live-abcdef123456").unwrap();
        store.set("openai", &secret).unwrap();
        assert_eq!(store.get("openai"), Some(secret));
        assert!(store.delete("openai"));
        assert!(store.get("openai").is_none());
    }

    #[test]
    fn credential_manager_round_trips_and_cleans_up() {
        let (store, account) = (CredentialManager, "unit-test-only");
        let secret = Secret::new("test-key-not-real-0042").unwrap();
        store.set(account, &secret).unwrap();
        assert_eq!(store.get(account), Some(secret));
        assert!(store.delete(account));
        assert!(store.get(account).is_none());
    }
}
