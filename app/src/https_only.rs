//! "Only HTTPS": an `http://` page on the open web is opened as `https://` instead.
//! Local and private addresses, intranet names and addresses with an explicit port are left
//! alone (dev servers and routers have no certificate). Pure logic; the tab asks it on every
//! top-level navigation.

use std::net::{IpAddr, Ipv4Addr};

use url::{Host, Url};

/// Remembers the last upgrade of one tab so a site that sends the user back to `http://`
/// (or has no HTTPS at all) cannot trap it in a loop: the same address is upgraded once, and
/// asking for it again opens it as typed.
#[derive(Debug, Default)]
pub struct Upgrader {
    last: Option<String>,
}

impl Upgrader {
    /// The `https://` address to open instead of `next`, or `None` to let `next` through.
    pub fn upgrade(&mut self, next: &str) -> Option<String> {
        let target = https_for(next)?;
        if self.last.as_deref() == Some(next) {
            self.last = None;
            return None;
        }
        self.last = Some(next.to_string());
        Some(target)
    }
}

/// `next` with its scheme changed to `https`, when it is an `http://` address on the open web.
pub fn https_for(next: &str) -> Option<String> {
    let mut url = Url::parse(next).ok()?;
    if url.scheme() != "http" || url.port().is_some() || is_local(url.host()?) {
        return None;
    }
    url.set_scheme("https").ok()?;
    Some(url.into())
}

fn is_local(host: Host<&str>) -> bool {
    match host {
        Host::Ipv4(ip) => is_private_v4(ip),
        Host::Ipv6(ip) => ip.is_loopback() || ip.is_unique_local() || ip.is_unicast_link_local() || ip.to_ipv4_mapped().is_some_and(is_private_v4),
        Host::Domain(name) => {
            let name = name.trim_end_matches('.').to_ascii_lowercase();
            !name.contains('.') || name.ends_with(".localhost") || name.ends_with(".local") || name.ends_with(".lan") || name.ends_with(".internal") || name.ends_with(".home.arpa") || name.parse::<IpAddr>().is_ok()
        }
    }
}

fn is_private_v4(ip: Ipv4Addr) -> bool {
    ip.is_loopback() || ip.is_private() || ip.is_link_local() || ip.is_unspecified()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_http_on_the_open_web_is_upgraded() {
        assert_eq!(https_for("http://example.com/a?b=1#c").as_deref(), Some("https://example.com/a?b=1#c"));
        assert_eq!(https_for("http://www.Example.com").as_deref(), Some("https://www.example.com/"));
        assert_eq!(https_for("http://8.8.8.8/").as_deref(), Some("https://8.8.8.8/"));
    }

    #[test]
    fn other_schemes_are_left_alone() {
        for url in ["https://example.com/", "tandem://start", "file:///C:/x.html", "about:blank", "data:text/html,hi", "javascript:alert(1)", "ftp://example.com/", "not a url", ""] {
            assert_eq!(https_for(url), None, "{url}");
        }
    }

    #[test]
    fn local_and_private_addresses_are_left_alone() {
        for url in [
            "http://localhost/", "http://localhost:3000/", "http://app.localhost/", "http://127.0.0.1/", "http://127.1.2.3/", "http://[::1]/",
            "http://192.168.0.1/", "http://10.0.0.5/", "http://172.16.4.4/", "http://169.254.1.1/", "http://[fd00::1]/", "http://[fe80::1]/",
            "http://nas/", "http://printer.local/", "http://router.lan/", "http://0.0.0.0/",
        ] {
            assert_eq!(https_for(url), None, "{url}");
        }
        assert_eq!(https_for("http://172.32.0.1/").as_deref(), Some("https://172.32.0.1/"));
    }

    #[test]
    fn an_explicit_port_is_left_alone() {
        assert_eq!(https_for("http://example.com:8080/"), None);
        assert_eq!(https_for("http://example.com:80/").as_deref(), Some("https://example.com/"));
    }

    #[test]
    fn the_same_address_is_upgraded_only_once() {
        let mut up = Upgrader::default();
        assert_eq!(up.upgrade("http://example.com/").as_deref(), Some("https://example.com/"));
        assert_eq!(up.upgrade("http://example.com/"), None);
        assert_eq!(up.upgrade("http://example.com/").as_deref(), Some("https://example.com/"));
    }

    #[test]
    fn a_different_address_is_upgraded_again() {
        let mut up = Upgrader::default();
        assert!(up.upgrade("http://a.example/").is_some());
        assert!(up.upgrade("http://b.example/").is_some());
        assert_eq!(up.upgrade("https://b.example/"), None);
        assert!(up.upgrade("http://b.example/").is_none());
    }
}
