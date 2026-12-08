//! Safety rules of agent mode, as pure functions: which tabs an agent may
//! touch, which fields it may not type into, when a human must take over.

use serde::Deserialize;

/// The only workspace an agent can address.
pub const WORKSPACE: &str = "Agentes";

/// A tab is addressable only when the browser created it for an agent and it
/// still sits in the agent workspace. The user's own tabs are invisible.
pub fn addressable(workspace: &str, created_for_agent: bool) -> bool {
    created_for_agent && workspace == WORKSPACE
}

/// What the page told us about the element `type` was aimed at.
#[derive(Deserialize, Default)]
#[serde(default)]
pub struct ElementFacts {
    pub found: bool,
    pub error: String,
    pub tag: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub autocomplete: String,
    pub name: String,
    pub id: String,
    pub editable: bool,
}

/// Pages where money changes hands: the human takes over before the agent clicks anything.
pub fn is_payment_page(url: &str) -> bool {
    const SEGMENTS: &[&str] = &["checkout", "payment", "payments", "pagamento", "pagar", "pay"];
    const HOSTS: &[&str] = &["pay", "checkout", "payments", "pagamento"];
    let Ok(parsed) = url::Url::parse(url) else { return false };
    let host_label = parsed.host_str().and_then(|h| h.split('.').next()).unwrap_or("").to_ascii_lowercase();
    let in_path = parsed
        .path_segments()
        .is_some_and(|mut s| s.any(|seg| SEGMENTS.contains(&seg.to_ascii_lowercase().as_str())));
    in_path || HOSTS.contains(&host_label.as_str())
}

/// UI text for what the page script found (`password`, `card`, `captcha`).
pub fn detection_reason(code: &str) -> Option<&'static str> {
    match code {
        "password" => Some("Campo de senha na página"),
        "card" => Some("Campo de cartão na página"),
        "captcha" => Some("Captcha na página"),
        _ => None,
    }
}

pub const PAYMENT_REASON: &str = "Página de pagamento";

const CARD_HINTS: &[&str] = &["cardnumber", "card-number", "card_number", "cvv", "cvc", "ccnum", "cc-num", "cc_num"];

/// Why `type` must refuse this element, if it must.
pub fn refuse_type(f: &ElementFacts) -> Option<&'static str> {
    if !f.found {
        return Some(if f.error.is_empty() { "not_found" } else { "bad_selector" });
    }
    if f.kind.trim().eq_ignore_ascii_case("password") {
        return Some("refused_password_field");
    }
    if is_card_field(f) {
        return Some("refused_card_field");
    }
    (!f.editable).then_some("not_editable")
}

fn is_card_field(f: &ElementFacts) -> bool {
    let autocomplete = f.autocomplete.to_ascii_lowercase();
    if autocomplete.split_whitespace().any(|token| token.starts_with("cc-")) {
        return true;
    }
    let name = f.name.to_ascii_lowercase();
    let id = f.id.to_ascii_lowercase();
    CARD_HINTS.iter().any(|hint| name.contains(hint) || id.contains(hint))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(kind: &str) -> ElementFacts {
        ElementFacts { found: true, tag: "input".into(), kind: kind.into(), editable: true, ..Default::default() }
    }

    #[test]
    fn only_tabs_made_for_agents_in_the_agent_workspace_are_addressable() {
        assert!(addressable("Agentes", true));
        assert!(!addressable("Geral", true));
        assert!(!addressable("Agentes", false), "a user tab moved into the workspace stays private");
        assert!(!addressable("agentes", true));
        assert!(!addressable("Geral", false));
    }

    #[test]
    fn payment_pages_are_recognized_by_path_or_host() {
        assert!(is_payment_page("https://shop.example.com/checkout/step-2"));
        assert!(is_payment_page("https://shop.example.com/Pagamento"));
        assert!(is_payment_page("https://pay.example.com/"));
        assert!(!is_payment_page("https://example.com/blog/how-to-pay-less"));
        assert!(!is_payment_page("https://example.com/products"));
        assert!(!is_payment_page("not a url"));
    }

    #[test]
    fn detection_codes_map_to_ui_text() {
        assert_eq!(detection_reason("captcha"), Some("Captcha na página"));
        assert_eq!(detection_reason(""), None);
        assert_eq!(detection_reason("<script>"), None);
    }

    #[test]
    fn plain_inputs_are_allowed() {
        assert_eq!(refuse_type(&input("text")), None);
        assert_eq!(refuse_type(&input("")), None);
        assert_eq!(refuse_type(&input("search")), None);
    }

    #[test]
    fn password_fields_are_refused_in_any_spelling() {
        for kind in ["password", "PASSWORD", " Password "] {
            assert_eq!(refuse_type(&input(kind)), Some("refused_password_field"), "{kind}");
        }
    }

    #[test]
    fn card_fields_are_refused_by_autocomplete_name_or_id() {
        let mut f = input("text");
        f.autocomplete = "cc-number".into();
        assert_eq!(refuse_type(&f), Some("refused_card_field"));
        f.autocomplete = "section-pay billing CC-EXP".into();
        assert_eq!(refuse_type(&f), Some("refused_card_field"));
        let mut f = input("text");
        f.name = "cardNumber".into();
        assert_eq!(refuse_type(&f), Some("refused_card_field"));
        let mut f = input("tel");
        f.id = "payment-cvv".into();
        assert_eq!(refuse_type(&f), Some("refused_card_field"));
    }

    #[test]
    fn unrelated_autocomplete_values_are_allowed() {
        let mut f = input("text");
        f.autocomplete = "email".into();
        f.name = "discard-note".into();
        assert_eq!(refuse_type(&f), None);
    }

    #[test]
    fn missing_or_unwritable_elements_are_refused() {
        assert_eq!(refuse_type(&ElementFacts::default()), Some("not_found"));
        let bad = ElementFacts { error: "bad_selector".into(), ..Default::default() };
        assert_eq!(refuse_type(&bad), Some("bad_selector"));
        let mut f = input("text");
        f.editable = false;
        assert_eq!(refuse_type(&f), Some("not_editable"));
    }

    #[test]
    fn facts_parse_from_the_page_json() {
        let f: ElementFacts =
            serde_json::from_str(r#"{"found":true,"tag":"input","type":"password","editable":true}"#).unwrap();
        assert_eq!(refuse_type(&f), Some("refused_password_field"));
    }
}
