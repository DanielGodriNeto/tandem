//! Web panels: sites the user pinned to the side panel (chat, translator,
//! calendar). This module keeps the list; `tabs.rs` runs the one open view.

use serde::{Deserialize, Serialize};

const FILE: &str = "webpanels.json";
pub const MAX_PANELS: usize = 12;
const MAX_URL: usize = 2048;
const MAX_TITLE: usize = 60;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WebPanel {
    pub id: u32,
    pub title: String,
    pub url: String,
    /// Page zoom, 1.0 = 100%.
    #[serde(default = "default_zoom")]
    pub zoom: f64,
    /// Asks the site for its phone layout.
    #[serde(default)]
    pub mobile: bool,
}

pub const MIN_ZOOM: f64 = 0.25;
pub const MAX_ZOOM: f64 = 3.0;

fn default_zoom() -> f64 {
    1.0
}

/// A zoom level kept inside the limits; `None` for NaN or infinity.
fn clamp_zoom(level: f64) -> Option<f64> {
    level.is_finite().then(|| (level.clamp(MIN_ZOOM, MAX_ZOOM) * 100.0).round() / 100.0)
}

/// The unread count a page puts at the start of its title, like "(3) Chat" or
/// "[12] Inbox"; 0 when there is none.
pub fn unread_count(title: &str) -> u32 {
    let title = title.trim_start();
    let (open, close) = match title.chars().next() {
        Some('(') => ('(', ')'),
        Some('[') => ('[', ']'),
        _ => return 0,
    };
    let Some(inner) = title.strip_prefix(open).and_then(|rest| rest.split(close).next()) else { return 0 };
    let digits: String = inner.chars().filter(|c| *c != '.' && *c != ',').collect();
    if digits.is_empty() || digits.len() > 6 || !digits.chars().all(|c| c.is_ascii_digit()) {
        return 0;
    }
    digits.parse().unwrap_or(0)
}

#[derive(Default)]
pub struct WebPanels {
    items: Vec<WebPanel>,
    next_id: u32,
}

/// The host of an http(s) URL, or `None` when it is anything else.
fn web_host(url: &str) -> Option<&str> {
    let rest = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://"))?;
    let host = rest.split(['/', '?', '#']).next()?.rsplit('@').next()?;
    let host = host.split(':').next()?;
    (!host.is_empty()).then_some(host)
}

impl WebPanels {
    pub fn from_items(items: Vec<WebPanel>) -> Self {
        let clean: Vec<WebPanel> = items.into_iter().filter(|p| valid_url(&p.url)).take(MAX_PANELS).collect();
        let next_id = clean.iter().map(|p| p.id).max().unwrap_or(0) + 1;
        Self { items: clean, next_id }
    }

    pub fn items(&self) -> &[WebPanel] {
        &self.items
    }

    pub fn get(&self, id: u32) -> Option<&WebPanel> {
        self.items.iter().find(|p| p.id == id)
    }

    /// Adds a panel and returns its id; an address already in the list returns that panel's id.
    pub fn add(&mut self, url: &str, title: &str) -> Result<u32, &'static str> {
        let url = url.trim();
        if !valid_url(url) {
            return Err("Painel web: use um endereço http:// ou https://.");
        }
        if let Some(have) = self.items.iter().find(|p| p.url == url) {
            return Ok(have.id);
        }
        if self.items.len() >= MAX_PANELS {
            return Err("Painel web: limite de 12 painéis. Remova um antes.");
        }
        let title = title.trim();
        let title: String = if title.is_empty() { web_host(url).unwrap_or(url).to_string() } else { title.chars().take(MAX_TITLE).collect() };
        let id = self.next_id;
        self.next_id += 1;
        self.items.push(WebPanel { id, title, url: url.to_string(), zoom: 1.0, mobile: false });
        Ok(id)
    }

    /// Sets a panel's zoom; returns the level kept, or `None` for an unknown panel or a bad level.
    pub fn set_zoom(&mut self, id: u32, level: f64) -> Option<f64> {
        let level = clamp_zoom(level)?;
        self.items.iter_mut().find(|p| p.id == id)?.zoom = level;
        Some(level)
    }

    /// Turns a panel's phone layout on or off; false for an unknown panel.
    pub fn set_mobile(&mut self, id: u32, mobile: bool) -> bool {
        self.items.iter_mut().find(|p| p.id == id).map(|p| p.mobile = mobile).is_some()
    }

    pub fn remove(&mut self, id: u32) -> bool {
        let before = self.items.len();
        self.items.retain(|p| p.id != id);
        self.items.len() != before
    }
}

fn valid_url(url: &str) -> bool {
    url.len() <= MAX_URL && !url.chars().any(|c| c.is_control() || c.is_whitespace()) && web_host(url).is_some()
}

pub fn load() -> WebPanels {
    WebPanels::from_items(crate::store::load::<Vec<WebPanel>>(FILE).unwrap_or_default())
}

pub fn save(panels: &WebPanels) {
    crate::store::save(FILE, &panels.items);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_http_and_https_addresses_are_accepted() {
        let mut p = WebPanels::default();
        for bad in ["", "example.com", "ftp://x.com", "file:///c:/a", "javascript:alert(1)", "https://", "https:///x", "https://a b.com", "tandem://start"] {
            assert!(p.add(bad, "").is_err(), "{bad}");
        }
        assert!(p.add("https://chat.example.com/app?x=1", "").is_ok());
        assert!(p.add("http://localhost:3000", "").is_ok());
    }

    #[test]
    fn the_title_falls_back_to_the_host_and_is_cut() {
        let mut p = WebPanels::default();
        let a = p.add("https://user@chat.example.com:8080/x", "").unwrap();
        assert_eq!(p.get(a).unwrap().title, "chat.example.com");
        let b = p.add("https://b.example.com", &"t".repeat(200)).unwrap();
        assert_eq!(p.get(b).unwrap().title.chars().count(), MAX_TITLE);
    }

    #[test]
    fn the_same_address_is_added_once_and_ids_do_not_repeat() {
        let mut p = WebPanels::default();
        let a = p.add("https://a.com", "A").unwrap();
        assert_eq!(p.add("https://a.com", "Other").unwrap(), a);
        let b = p.add("https://b.com", "B").unwrap();
        assert!(p.remove(a));
        assert!(!p.remove(a));
        let c = p.add("https://c.com", "C").unwrap();
        assert!(c > b);
        assert_eq!(p.items().len(), 2);
    }

    #[test]
    fn the_list_has_a_cap() {
        let mut p = WebPanels::default();
        for i in 0..MAX_PANELS {
            p.add(&format!("https://s{i}.com"), "").unwrap();
        }
        assert!(p.add("https://one-more.com", "").is_err());
    }

    #[test]
    fn a_loaded_list_drops_bad_entries_and_continues_the_ids() {
        let items = vec![
            WebPanel { id: 4, title: "ok".into(), url: "https://ok.com".into(), zoom: 1.0, mobile: false },
            WebPanel { id: 9, title: "bad".into(), url: "file:///c:/data".into(), zoom: 1.0, mobile: false },
        ];
        let mut p = WebPanels::from_items(items);
        assert_eq!(p.items().len(), 1);
        assert_eq!(p.add("https://new.com", "").unwrap(), 5);
    }

    #[test]
    fn zoom_is_kept_inside_the_limits() {
        let mut p = WebPanels::default();
        let a = p.add("https://a.com", "").unwrap();
        assert_eq!(p.set_zoom(a, 1.5), Some(1.5));
        assert_eq!(p.set_zoom(a, 99.0), Some(MAX_ZOOM));
        assert_eq!(p.set_zoom(a, 0.0), Some(MIN_ZOOM));
        assert_eq!(p.set_zoom(a, f64::NAN), None);
        assert_eq!(p.set_zoom(77, 1.0), None);
        assert_eq!(p.get(a).unwrap().zoom, MIN_ZOOM);
    }

    #[test]
    fn mobile_layout_is_per_panel() {
        let mut p = WebPanels::default();
        let (a, b) = (p.add("https://a.com", "").unwrap(), p.add("https://b.com", "").unwrap());
        assert!(p.set_mobile(a, true));
        assert!(!p.set_mobile(55, true));
        assert!(p.get(a).unwrap().mobile);
        assert!(!p.get(b).unwrap().mobile);
    }

    #[test]
    fn old_files_without_zoom_still_load() {
        let items: Vec<WebPanel> = serde_json::from_str(r#"[{"id":1,"title":"A","url":"https://a.com"}]"#).unwrap();
        assert_eq!(items[0].zoom, 1.0);
        assert!(!items[0].mobile);
    }

    #[test]
    fn the_unread_count_comes_from_the_title_prefix() {
        assert_eq!(unread_count("(3) Chat"), 3);
        assert_eq!(unread_count("  [12] Inbox"), 12);
        assert_eq!(unread_count("(1,204) Mail"), 1204);
        assert_eq!(unread_count("Chat (3)"), 0);
        assert_eq!(unread_count("(draft) notes"), 0);
        assert_eq!(unread_count("()"), 0);
        assert_eq!(unread_count("(99999999) x"), 0);
        assert_eq!(unread_count(""), 0);
    }
}
