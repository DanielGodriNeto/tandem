//! What an extension's `manifest.json` says about itself, and the permission list shown to the
//! user before installing. Pure: the caller reads the files. Text from the manifest is untrusted,
//! so everything shown is cleaned and capped.

use serde_json::Value;

const MAX_TEXT: usize = 80;
const MAX_HOSTS_SHOWN: usize = 5;
const MAX_VERSION: usize = 32;

#[derive(Debug, PartialEq, Eq)]
pub struct Manifest {
    pub name: String,
    pub version: String,
    pub permissions: Vec<String>,
    pub hosts: Vec<String>,
}

/// Printable text only, at most `MAX_TEXT` characters: no control or direction characters.
fn clean(text: &str) -> String {
    let safe = |c: &char| !c.is_control() && !matches!(*c, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
    text.chars().filter(safe).take(MAX_TEXT).collect::<String>().trim().to_string()
}

/// Digits and single dots only ("1.2.3.4"): the version names a folder on disk.
fn valid_version(version: &str) -> bool {
    !version.is_empty() && version.len() <= MAX_VERSION && version.split('.').all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
}

/// `__MSG_key__` points into `_locales/<lang>/messages.json`; plain names pass through.
fn resolve_name(name: &str, messages: Option<&str>) -> String {
    let Some(key) = name.strip_prefix("__MSG_").and_then(|rest| rest.strip_suffix("__")) else { return clean(name) };
    let table: Option<Value> = messages.and_then(|text| serde_json::from_str(text).ok());
    let found = table.as_ref().and_then(Value::as_object).and_then(|map| map.iter().find(|(k, _)| k.eq_ignore_ascii_case(key)));
    let message = found.and_then(|(_, entry)| entry.get("message")).and_then(Value::as_str);
    message.map_or_else(|| clean(name), clean)
}

fn strings(value: Option<&Value>) -> Vec<String> {
    value.and_then(Value::as_array).map(|list| list.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default()
}

fn is_host_pattern(text: &str) -> bool {
    text == "<all_urls>" || text.contains("://")
}

fn content_script_hosts(manifest: &Value) -> Vec<String> {
    let scripts = manifest.get("content_scripts").and_then(Value::as_array);
    scripts.map(|list| list.iter().flat_map(|script| strings(script.get("matches"))).collect()).unwrap_or_default()
}

/// Reads a manifest. `messages` is the default locale's `messages.json`, when there is one.
/// `None` when the file is not a manifest with a name and a valid version.
pub fn parse(json: &str, messages: Option<&str>) -> Option<Manifest> {
    let manifest: Value = serde_json::from_str(json).ok()?;
    let version = manifest.get("version")?.as_str().filter(|v| valid_version(v))?.to_string();
    let name = resolve_name(manifest.get("name")?.as_str()?, messages);
    let (mut permissions, mut hosts) = (Vec::new(), strings(manifest.get("host_permissions")));
    for permission in strings(manifest.get("permissions")) {
        if is_host_pattern(&permission) { hosts.push(permission) } else { permissions.push(permission) }
    }
    hosts.extend(content_script_hosts(&manifest));
    hosts.sort();
    hosts.dedup();
    (!name.is_empty()).then_some(Manifest { name, version, permissions, hosts })
}

/// The default locale named by the manifest (`default_locale`), for finding `messages.json`.
pub fn default_locale(json: &str) -> Option<String> {
    let manifest: Value = serde_json::from_str(json).ok()?;
    let locale = manifest.get("default_locale")?.as_str()?;
    let plain = !locale.is_empty() && locale.len() <= 16 && locale.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    plain.then(|| locale.to_string())
}

fn describe(permission: &str) -> String {
    let known = match permission {
        "tabs" => "Ver o endereço e o título das suas abas",
        "history" => "Ler e apagar o seu histórico de navegação",
        "bookmarks" => "Ler e alterar os seus favoritos",
        "cookies" => "Ler e alterar cookies dos sites permitidos",
        "storage" | "unlimitedStorage" => "Guardar dados da extensão neste computador",
        "webRequest" | "webRequestBlocking" => "Observar e alterar o tráfego de rede do navegador",
        "declarativeNetRequest" | "declarativeNetRequestWithHostAccess" | "declarativeNetRequestFeedback" => "Bloquear ou alterar pedidos de rede",
        "scripting" | "userScripts" => "Rodar código nas páginas dos sites permitidos",
        "activeTab" => "Acessar a aba ativa quando você clica no ícone da extensão",
        "downloads" => "Baixar arquivos e ver os seus downloads",
        "clipboardRead" => "Ler o que você copiou",
        "clipboardWrite" => "Escrever na área de transferência",
        "notifications" => "Mostrar notificações",
        "nativeMessaging" => "Conversar com programas instalados no seu computador",
        "management" => "Ver e controlar as outras extensões",
        "proxy" => "Controlar como o navegador se conecta à internet",
        "privacy" => "Mudar configurações de privacidade do navegador",
        "debugger" => "Depurar e controlar as páginas abertas",
        "geolocation" => "Saber a sua localização",
        "identity" => "Ver o seu perfil de login",
        "webNavigation" => "Acompanhar as páginas que você abre",
        "contextMenus" => "Adicionar itens ao menu de clique direito",
        "alarms" | "offscreen" | "sidePanel" | "idle" | "power" | "favicon" => "Funções internas da extensão",
        _ => return format!("Permissão: {}", clean(permission)),
    };
    known.to_string()
}

fn is_every_site(host: &str) -> bool {
    matches!(host, "<all_urls>" | "*://*/*" | "http://*/*" | "https://*/*" | "*://*/" | "http://*/" | "https://*/")
}

fn host_line(hosts: &[String]) -> Option<String> {
    if hosts.is_empty() {
        return None;
    }
    if hosts.iter().any(|h| is_every_site(h)) {
        return Some("Ler e alterar os seus dados em todos os sites".to_string());
    }
    let shown: Vec<String> = hosts.iter().take(MAX_HOSTS_SHOWN).map(|h| clean(h)).collect();
    let more = hosts.len().saturating_sub(MAX_HOSTS_SHOWN);
    let tail = if more > 0 { format!(" e mais {more}") } else { String::new() };
    Some(format!("Ler e alterar os seus dados em: {}{tail}", shown.join(", ")))
}

/// The lines for the confirmation box: site access first, then each permission once.
pub fn summary(manifest: &Manifest) -> Vec<String> {
    let mut lines: Vec<String> = host_line(&manifest.hosts).into_iter().collect();
    for permission in &manifest.permissions {
        let line = describe(permission);
        if !lines.contains(&line) {
            lines.push(line);
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_manifest_is_read() {
        let m = parse(r#"{"name":"Dark Reader","version":"4.9.1","permissions":["storage","tabs"],"host_permissions":["<all_urls>"]}"#, None).expect("manifest");
        assert_eq!((m.name.as_str(), m.version.as_str()), ("Dark Reader", "4.9.1"));
        assert_eq!(m.permissions, ["storage", "tabs"]);
        assert_eq!(m.hosts, ["<all_urls>"]);
    }

    #[test]
    fn manifest_v2_host_permissions_and_content_scripts_count_as_site_access() {
        let m = parse(r#"{"name":"A","version":"1","permissions":["https://a.com/*","cookies"],"content_scripts":[{"matches":["https://b.com/*","https://a.com/*"]}]}"#, None).expect("manifest");
        assert_eq!(m.permissions, ["cookies"]);
        assert_eq!(m.hosts, ["https://a.com/*", "https://b.com/*"]);
    }

    #[test]
    fn a_localized_name_is_looked_up_and_falls_back_to_the_raw_text() {
        let messages = r#"{"extName":{"message":"uBlock Origin Lite"}}"#;
        let json = r#"{"name":"__MSG_extname__","version":"2024.1.2"}"#;
        assert_eq!(parse(json, Some(messages)).expect("manifest").name, "uBlock Origin Lite");
        assert_eq!(parse(json, None).expect("manifest").name, "__MSG_extname__");
        assert_eq!(parse(json, Some("not json")).expect("manifest").name, "__MSG_extname__");
    }

    #[test]
    fn versions_that_could_escape_a_folder_name_are_refused() {
        for bad in ["", "1..2", ".1", "1.", "../1", "1/2", "1.0-beta", "1.0\\x", &"1.".repeat(40)] {
            let json = serde_json::json!({"name": "A", "version": bad}).to_string();
            assert!(parse(&json, None).is_none(), "{bad}");
        }
        assert!(parse(r#"{"name":"A","version":"10.0.2.1"}"#, None).is_some());
    }

    #[test]
    fn broken_or_incomplete_manifests_are_refused() {
        for bad in ["", "[]", "{}", r#"{"name":"A"}"#, r#"{"version":"1"}"#, r#"{"name":"  ","version":"1"}"#, r#"{"name":5,"version":"1"}"#] {
            assert!(parse(bad, None).is_none(), "{bad}");
        }
    }

    #[test]
    fn names_lose_control_and_direction_characters_and_are_capped() {
        let json = serde_json::json!({"name": format!("Evil\u{202e}\nName{}", "x".repeat(200)), "version": "1"}).to_string();
        let name = parse(&json, None).expect("manifest").name;
        assert!(!name.contains('\u{202e}') && !name.contains('\n'));
        assert!(name.chars().count() <= MAX_TEXT);
    }

    #[test]
    fn the_locale_must_be_a_plain_code() {
        assert_eq!(default_locale(r#"{"default_locale":"pt_BR"}"#).as_deref(), Some("pt_BR"));
        assert_eq!(default_locale(r#"{"default_locale":"../x"}"#), None);
        assert_eq!(default_locale(r#"{}"#), None);
    }

    #[test]
    fn every_site_comes_first_and_known_permissions_are_explained() {
        let m = parse(r#"{"name":"A","version":"1","permissions":["tabs","nativeMessaging","tabs"],"host_permissions":["*://*/*"]}"#, None).expect("manifest");
        let lines = summary(&m);
        assert_eq!(lines[0], "Ler e alterar os seus dados em todos os sites");
        assert_eq!(lines.len(), 3);
        assert!(lines.iter().any(|l| l.contains("programas instalados")));
    }

    #[test]
    fn a_few_sites_are_listed_and_many_are_counted() {
        let hosts: Vec<String> = (0..8).map(|i| format!("https://s{i}.com/*")).collect();
        let m = Manifest { name: "A".into(), version: "1".into(), permissions: vec![], hosts };
        let lines = summary(&m);
        assert!(lines[0].contains("https://s0.com/*") && lines[0].ends_with("e mais 3"));
    }

    #[test]
    fn unknown_permissions_are_shown_by_name_and_no_access_means_no_lines() {
        let m = Manifest { name: "A".into(), version: "1".into(), permissions: vec!["futureThing".into()], hosts: vec![] };
        assert_eq!(summary(&m), ["Permissão: futureThing"]);
        assert!(summary(&Manifest { name: "A".into(), version: "1".into(), permissions: vec![], hosts: vec![] }).is_empty());
    }
}
