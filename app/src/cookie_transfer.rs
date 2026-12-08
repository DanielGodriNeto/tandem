//! Rules for carrying cookies from one engine to the other on a tab swap.
//! The transfer may only keep or narrow a cookie's scope, never widen it.

use cookie::Cookie;

/// Keeps cookies that belong to `url`'s host and makes host-only any cookie
/// whose Domain is exactly that host without a leading dot (stores report
/// host-only cookies that way; re-importing them with Domain would widen them
/// to every subdomain). Path, Secure, HttpOnly and SameSite are kept as-is.
pub fn scoped_for(url: &str, raw_cookies: &[String]) -> Vec<String> {
    let Some(host) = url::Url::parse(url).ok().and_then(|u| u.host_str().map(str::to_ascii_lowercase)) else {
        return Vec::new();
    };
    raw_cookies
        .iter()
        .filter_map(|raw| {
            let cookie = Cookie::parse(raw.clone()).ok()?;
            narrow(cookie, has_dotted_domain(raw), &host)
        })
        .map(|cookie| cookie.to_string())
        .collect()
}

/// `cookie` normalizes Domain and drops the leading dot, so read it from the text.
fn has_dotted_domain(raw: &str) -> bool {
    raw.split(';')
        .map(str::trim)
        .any(|attr| attr.to_ascii_lowercase().starts_with("domain=."))
}

fn narrow(mut cookie: Cookie<'static>, had_dot: bool, host: &str) -> Option<Cookie<'static>> {
    let Some(domain) = cookie.domain().map(str::to_ascii_lowercase) else {
        return Some(cookie); // already host-only
    };
    let bare = domain.trim_start_matches('.');
    let matches = host == bare || host.ends_with(&format!(".{bare}"));
    if !matches {
        return None; // not this site's cookie: never carry it
    }
    if host == bare && !had_dot {
        cookie.unset_domain();
    }
    Some(cookie)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(url: &str, raw: &str) -> Vec<String> {
        scoped_for(url, &[raw.to_string()])
    }

    #[test]
    fn exact_host_domain_becomes_host_only() {
        let out = one("https://app.example.com/", "sid=1; Domain=app.example.com; Path=/; Secure; HttpOnly");
        assert_eq!(out.len(), 1);
        assert!(!out[0].contains("Domain"));
        assert!(out[0].contains("Secure") && out[0].contains("HttpOnly") && out[0].contains("Path=/"));
    }

    #[test]
    fn real_parent_domain_cookie_is_kept() {
        let out = one("https://app.example.com/", "sid=1; Domain=.example.com");
        assert_eq!(out.len(), 1);
        assert!(out[0].contains("Domain=example.com"));
    }

    #[test]
    fn foreign_cookies_are_dropped() {
        assert!(one("https://app.example.com/", "sid=1; Domain=evil.com").is_empty());
        assert!(one("https://example.com/", "sid=1; Domain=sub.example.com").is_empty());
    }

    #[test]
    fn keeps_samesite_and_host_only() {
        let out = one("https://example.com/", "a=b; SameSite=Strict");
        assert_eq!(out.len(), 1);
        assert!(out[0].contains("SameSite=Strict") && !out[0].contains("Domain"));
    }

    #[test]
    fn bad_url_carries_nothing() {
        assert!(one("not a url", "a=b").is_empty());
    }
}
