//! Ad and tracker blocker: decides whether a page request is dropped. Pure
//! decision logic; the engines ask it and the filter lists feed it
//! (`filter_lists.rs`). The rules come from Brave's `adblock` crate (MPL-2.0).

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};
use std::time::Duration;

use winit::event_loop::EventLoopProxy;

use adblock::lists::{FilterSet, ParseOptions, RuleTypes};
use adblock::request::Request;
use adblock::Engine;

use crate::list_rules::{for_ublock, without_scriptlets};
use crate::UserEvent;

/// What the user chose in Settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Off,
    /// Tracking and analytics hosts only.
    Trackers,
    /// Trackers and advertising.
    Ads,
}

impl Mode {
    /// `off`, `trackers` or `ads`; anything else is off.
    pub fn parse(text: &str) -> Self {
        match text {
            "trackers" => Self::Trackers,
            "ads" => Self::Ads,
            _ => Self::Off,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Trackers => "trackers",
            Self::Ads => "ads",
        }
    }
}

/// The kind of resource a request loads, in the words the rules use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Script,
    Style,
    Image,
    Media,
    Font,
    Xhr,
    Subdocument,
    Other,
}

impl Kind {
    fn rule_type(self) -> &'static str {
        match self {
            Self::Script => "script",
            Self::Style => "stylesheet",
            Self::Image => "image",
            Self::Media => "media",
            Self::Font => "font",
            Self::Xhr => "xmlhttprequest",
            Self::Subdocument => "sub_frame",
            Self::Other => "other",
        }
    }
}

/// What a request is for, as far as blocking cares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Load {
    /// A page: the main frame or an iframe (the engine may not say which).
    Document,
    Resource(Kind),
}

/// Filter list texts one engine is built from.
#[derive(Default)]
pub struct Lists {
    /// Advertising rules (EasyList); used in `Ads` mode only.
    pub ads: Option<String>,
    /// Tracking rules (EasyPrivacy).
    pub privacy: Option<String>,
    /// uBlock lists: the only ones whose scriptlet rules are used.
    pub ubo: Vec<String>,
    /// Own small list, used when a downloaded one is missing.
    pub fallback: String,
}

/// Compiles the rules the mode needs. Slow for full lists: call it off the UI thread.
/// `None` for `Off`.
pub fn build_engine(mode: Mode, lists: &Lists) -> Option<Engine> {
    let mut set = FilterSet::new(false);
    // Only the ads mode hides page elements; trackers mode stays network-only.
    let rule_types = if mode == Mode::Ads { RuleTypes::All } else { RuleTypes::NetworkOnly };
    let options = ParseOptions { rule_types, ..ParseOptions::default() };
    let mut add = |text: String| {
        set.add_filter_list(text, options.clone());
    };
    match mode {
        Mode::Off => return None,
        Mode::Trackers => add(lists.privacy.as_deref().unwrap_or(&lists.fallback).to_string()),
        Mode::Ads => {
            add(without_scriptlets(lists.ads.as_deref().unwrap_or(&lists.fallback)));
            if let Some(privacy) = lists.privacy.as_deref() {
                add(without_scriptlets(privacy));
            }
            lists.ubo.iter().for_each(|text| add(for_ublock(text)));
        }
    }
    let mut engine = Engine::new_with_filter_set(set);
    if mode == Mode::Ads {
        engine.use_resources(crate::scriptlets::resources());
    }
    Some(engine)
}

const CACHE_MAGIC: &[u8; 4] = b"TEC1";
const CACHE_HEADER: usize = 4 + 8 + 1;

fn mode_byte(mode: Mode) -> u8 {
    match mode {
        Mode::Off => 0,
        Mode::Trackers => 1,
        Mode::Ads => 2,
    }
}

/// Wraps compiled rules with a header naming the lists (`key`) and the mode they came from.
pub fn pack_cache(key: u64, mode: Mode, engine: &Engine) -> Vec<u8> {
    let payload = engine.serialize();
    let mut out = Vec::with_capacity(CACHE_HEADER + payload.len());
    out.extend_from_slice(CACHE_MAGIC);
    out.extend_from_slice(&key.to_le_bytes());
    out.push(mode_byte(mode));
    out.extend_from_slice(&payload);
    out
}

/// Rebuilds the rules from `pack_cache` bytes. `None` for a foreign, stale (other `key`
/// or mode), truncated or corrupt file: the caller then compiles from the lists.
pub fn unpack_cache(bytes: &[u8], key: u64, mode: Mode) -> Option<Engine> {
    let (head, payload) = bytes.split_at_checked(CACHE_HEADER)?;
    if &head[..4] != CACHE_MAGIC || head[4..12] != key.to_le_bytes() || head[12] != mode_byte(mode) || mode == Mode::Off {
        return None;
    }
    let mut engine = Engine::default();
    engine.deserialize(payload).ok()?;
    if mode == Mode::Ads {
        engine.use_resources(crate::scriptlets::resources());
    }
    Some(engine)
}

struct Inner {
    mode: Mode,
    /// Hosts where the blocker is off (the host and its subdomains).
    allow: HashSet<String>,
    /// Compiled rules and the mode they were built for.
    engine: Option<(Mode, Engine)>,
}

/// Shared decision point. Until rules for the current mode are loaded it blocks nothing.
pub struct Blocker {
    inner: RwLock<Inner>,
}

impl Default for Blocker {
    fn default() -> Self {
        Self { inner: RwLock::new(Inner { mode: Mode::Off, allow: HashSet::new(), engine: None }) }
    }
}

/// Lowercase host of an http or https URL.
pub fn host_of(url: &str) -> Option<String> {
    let parsed = url::Url::parse(url).ok()?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return None;
    }
    parsed.host_str().map(str::to_ascii_lowercase)
}

fn is_allowed(allow: &HashSet<String>, host: &str) -> bool {
    host.split('.').enumerate().any(|(i, _)| allow.contains(&host.split('.').skip(i).collect::<Vec<_>>().join(".")))
}

impl Blocker {
    pub fn mode(&self) -> Mode {
        self.inner.read().map_or(Mode::Off, |i| i.mode)
    }

    /// Applies the user's mode and exception hosts. Returns true when the
    /// compiled rules no longer match the mode (the caller must rebuild them).
    pub fn configure(&self, mode: Mode, allow: HashSet<String>) -> bool {
        let Ok(mut inner) = self.inner.write() else { return false };
        inner.mode = mode;
        inner.allow = allow;
        mode != Mode::Off && inner.engine.as_ref().map(|(built, _)| *built) != Some(mode)
    }

    /// Installs rules built for `mode`; ignored when the user changed the mode meanwhile.
    pub fn install(&self, mode: Mode, engine: Engine) {
        if let Ok(mut inner) = self.inner.write() {
            if inner.mode == mode {
                inner.engine = Some((mode, engine));
            }
        }
    }

    /// Whether the rules for the current mode are loaded.
    pub fn ready(&self) -> bool {
        self.inner.read().is_ok_and(|i| i.mode != Mode::Off && i.engine.as_ref().is_some_and(|(m, _)| *m == i.mode))
    }

    /// True when the request for `url`, made by the page at `page`, must be dropped.
    /// Never true for the page's own navigation: callers skip main-frame loads.
    pub fn blocks(&self, url: &str, page: &str, kind: Kind) -> bool {
        let Ok(inner) = self.inner.read() else { return false };
        let Some((built, engine)) = inner.engine.as_ref() else { return false };
        if inner.mode == Mode::Off || *built != inner.mode {
            return false;
        }
        if host_of(page).is_some_and(|host| is_allowed(&inner.allow, &host)) {
            return false;
        }
        let Ok(request) = Request::new(url, page, kind.rule_type(), "GET") else { return false };
        engine.check_network_request(&request).should_block()
    }
}

impl Blocker {
    /// Stylesheet text that hides ad elements on the page at `url`, or `None` when nothing
    /// applies: not the ads mode, rules not loaded, a site with an exception, or no rule matches.
    /// `found` is `None` for the rules of the site itself; with the classes and ids the page
    /// uses it returns the generic rules for those instead.
    pub fn cosmetic_css(&self, url: &str, found: Option<(&[String], &[String])>) -> Option<String> {
        let inner = self.inner.read().ok()?;
        let (built, engine) = inner.engine.as_ref()?;
        if inner.mode != Mode::Ads || *built != Mode::Ads {
            return None;
        }
        let host = host_of(url)?;
        if is_allowed(&inner.allow, &host) {
            return None;
        }
        let resources = engine.url_cosmetic_resources(url);
        let selectors: Vec<String> = match found {
            None => resources.hide_selectors.into_iter().collect(),
            Some((classes, ids)) => engine.hidden_class_id_selectors(classes, ids, &resources.exceptions),
        };
        let css = hiding_css(selectors);
        (!css.is_empty()).then_some(css)
    }
}

/// Longest scriptlet script one page gets; our own scriptlets are far smaller.
const MAX_SCRIPT_LEN: usize = 100_000;

impl Blocker {
    /// Script for the page at `url` made of the scriptlets its rules ask for (`site##+js(...)`),
    /// or `None` when nothing applies: not the ads mode, rules not loaded, a site with an
    /// exception, or no usable rule. The script runs in a function of its own, so its helper
    /// functions never become page globals, and only in the top frame; it must run before the
    /// page's own scripts.
    pub fn scriptlet_js(&self, url: &str) -> Option<String> {
        let inner = self.inner.read().ok()?;
        let (built, engine) = inner.engine.as_ref()?;
        if inner.mode != Mode::Ads || *built != Mode::Ads {
            return None;
        }
        let host = host_of(url)?;
        if is_allowed(&inner.allow, &host) {
            return None;
        }
        let body = engine.url_cosmetic_resources(url).injected_script;
        if body.trim().is_empty() || body.len() > MAX_SCRIPT_LEN {
            return None;
        }
        Some(format!("(function(){{
if(window!==window.top)return;
{body}
}})();"))
    }
}

/// Most selectors one stylesheet gets, and the longest selector accepted.
const MAX_SELECTORS: usize = 30_000;
const MAX_SELECTOR_LEN: usize = 500;

/// A selector from a list is data from the network: it must stay one plain selector. A block,
/// a second statement, markup or a CSS function that loads something would make it more.
fn is_plain_selector(selector: &str) -> bool {
    let lower = selector.to_ascii_lowercase();
    !selector.is_empty()
        && selector.len() <= MAX_SELECTOR_LEN
        && !selector.starts_with('@')
        && !selector.chars().any(|c| matches!(c, '{' | '}' | ';' | '<') || c.is_control())
        && !["url(", "image-set(", "src(", "expression(", "/*"].iter().any(|bad| lower.contains(bad))
}

/// One `display: none` rule per selector (one bad selector then cannot cancel the others),
/// sorted so the result does not depend on hash order. Unsafe selectors are left out.
pub fn hiding_css(selectors: impl IntoIterator<Item = String>) -> String {
    let mut plain: Vec<String> = selectors.into_iter().map(|s| s.trim().to_string()).filter(|s| is_plain_selector(s)).collect();
    plain.sort();
    plain.dedup();
    plain.truncate(MAX_SELECTORS);
    plain.iter().map(|s| format!("{s}{{display:none!important}}")).collect::<Vec<_>>().join("\n")
}

/// Fewest time between two UI updates caused by blocked requests.
const NOTIFY_GAP: Duration = Duration::from_millis(400);

/// Tells the UI that block counts changed, at most once per `NOTIFY_GAP`
/// however many requests are dropped (a page may drop hundreds).
#[derive(Clone)]
pub struct Notifier {
    waiting: Arc<AtomicBool>,
    proxy: EventLoopProxy<UserEvent>,
}

impl Notifier {
    pub fn new(proxy: EventLoopProxy<UserEvent>) -> Self {
        Self { waiting: Arc::new(AtomicBool::new(false)), proxy }
    }

    pub fn wake(&self) {
        if self.waiting.swap(true, Ordering::Relaxed) {
            return;
        }
        let (waiting, proxy) = (self.waiting.clone(), self.proxy.clone());
        std::thread::spawn(move || {
            std::thread::sleep(NOTIFY_GAP);
            waiting.store(false, Ordering::Relaxed);
            let _ = proxy.send_event(UserEvent::StateChanged);
        });
    }
}

/// Servo's name for what a request loads (its `Destination`, as text) in our terms.
/// A document that is not the main frame is an iframe; `None` covers fetch and XHR.
pub fn servo_kind(destination: &str) -> Kind {
    match destination {
        "Script" | "Worker" | "SharedWorker" | "ServiceWorker" | "AudioWorklet" | "PaintWorklet" => Kind::Script,
        "Style" | "Xslt" => Kind::Style,
        "Image" => Kind::Image,
        "Audio" | "Video" | "Track" => Kind::Media,
        "Font" => Kind::Font,
        "Document" | "Frame" | "IFrame" | "Embed" | "Object" => Kind::Subdocument,
        "None" | "Json" | "Text" => Kind::Xhr,
        _ => Kind::Other,
    }
}

/// True when two addresses name the same document: parsed, so letter case of the host, a
/// missing trailing slash on a bare host and default ports do not matter, and the fragment is
/// ignored (it is never sent in a request). Unparsable addresses compare as plain text.
fn same_document(a: &str, b: &str) -> bool {
    match (url::Url::parse(a), url::Url::parse(b)) {
        (Ok(mut x), Ok(mut y)) => {
            x.set_fragment(None);
            y.set_fragment(None);
            x == y
        }
        _ => a == b,
    }
}

/// Blocking state of one page view: which navigation is the page's own
/// (never blocked) and how many requests were dropped since it began.
#[derive(Default)]
pub struct PageGuard {
    pending: RefCell<Option<String>>,
    blocked: Cell<u32>,
}

impl PageGuard {
    /// The view starts a main-frame navigation to `uri`.
    pub fn navigating(&self, uri: &str) {
        *self.pending.borrow_mut() = Some(uri.to_string());
    }

    /// Requests dropped since the page began loading.
    pub fn blocked(&self) -> u32 {
        self.blocked.get()
    }

    /// Decides one request made by the page at `page`; true means drop it and count it.
    /// The page's own document starts a new count and is never dropped. Any other
    /// document request is an iframe.
    pub fn should_drop(&self, blocker: &Blocker, uri: &str, page: Option<&str>, load: Load) -> bool {
        if blocker.mode() == Mode::Off {
            return false;
        }
        let kind = match load {
            Load::Resource(kind) => kind,
            Load::Document => {
                let own = self.pending.borrow().as_deref().is_some_and(|pending| same_document(pending, uri));
                if own {
                    self.pending.borrow_mut().take();
                    self.blocked.set(0);
                    return false;
                }
                Kind::Subdocument
            }
        };
        let Some(page) = page else { return false };
        let drop = blocker.blocks(uri, page, kind);
        if drop {
            self.blocked.set(self.blocked.get().saturating_add(1));
        }
        drop
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ADS: &str = "||ads.example.com^\n||cdn.example.net/banner.js\n";
    const PRIVACY: &str = "||track.example.org^$third-party\n";

    fn lists() -> Lists {
        Lists { ads: Some(ADS.into()), privacy: Some(PRIVACY.into()), fallback: "||fallback.example^\n".into(), ..Lists::default() }
    }

    fn blocker(mode: Mode, allow: &[&str]) -> Blocker {
        let b = Blocker::default();
        b.configure(mode, allow.iter().map(|h| (*h).to_string()).collect());
        b.install(mode, build_engine(mode, &lists()).unwrap());
        b
    }

    fn cosmetic_blocker(mode: Mode, allow: &[&str]) -> Blocker {
        let b = Blocker::default();
        b.configure(mode, allow.iter().map(|h| (*h).to_string()).collect());
        let text = "##.banner-ad\n##div[data-ad=\"1\"]\nnews.example##.promo\nnews.example#@#.banner-ad\n||ads.example.com^\n";
        let lists = Lists { ads: Some(text.into()), privacy: None, fallback: String::new(), ..Lists::default() };
        b.install(mode, build_engine(mode, &lists).unwrap());
        b
    }

    #[test]
    fn cached_rules_block_like_the_compiled_ones() {
        let engine = build_engine(Mode::Ads, &lists()).unwrap();
        let bytes = pack_cache(7, Mode::Ads, &engine);
        let b = Blocker::default();
        b.configure(Mode::Ads, HashSet::new());
        b.install(Mode::Ads, unpack_cache(&bytes, 7, Mode::Ads).unwrap());
        assert!(b.blocks("https://ads.example.com/x.js", "https://news.example/", Kind::Script));
        assert!(!b.blocks("https://good.example/x.js", "https://news.example/", Kind::Script));
    }

    #[test]
    fn a_cache_for_other_lists_or_mode_is_refused() {
        let bytes = pack_cache(7, Mode::Ads, &build_engine(Mode::Ads, &lists()).unwrap());
        assert!(unpack_cache(&bytes, 8, Mode::Ads).is_none(), "lists changed");
        assert!(unpack_cache(&bytes, 7, Mode::Trackers).is_none(), "mode changed");
        assert!(unpack_cache(&bytes, 7, Mode::Off).is_none());
    }

    #[test]
    fn empty_truncated_and_corrupt_caches_are_refused() {
        let bytes = pack_cache(7, Mode::Ads, &build_engine(Mode::Ads, &lists()).unwrap());
        assert!(unpack_cache(&[], 7, Mode::Ads).is_none());
        assert!(unpack_cache(&bytes[..5], 7, Mode::Ads).is_none());
        assert!(unpack_cache(&bytes[..bytes.len() / 2], 7, Mode::Ads).is_none());
        let mut flipped = bytes.clone();
        let mid = flipped.len() / 2;
        flipped[mid] ^= 0xFF;
        assert!(unpack_cache(&flipped, 7, Mode::Ads).is_none());
        assert!(unpack_cache(b"garbage garbage garbage", 7, Mode::Ads).is_none());
    }

    fn names(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn site_rules_hide_elements_only_in_the_ads_mode() {
        let b = cosmetic_blocker(Mode::Ads, &[]);
        let css = b.cosmetic_css("https://news.example/story", None).unwrap();
        assert!(css.contains(".promo{display:none!important}"), "{css}");
        assert!(css.contains("div[data-ad=\"1\"]{display:none!important}"), "{css}");
        assert!(cosmetic_blocker(Mode::Trackers, &[]).cosmetic_css("https://news.example/", None).is_none());
        assert!(Blocker::default().cosmetic_css("https://news.example/", None).is_none());
    }

    #[test]
    fn generic_rules_follow_the_classes_and_ids_of_the_page() {
        let b = cosmetic_blocker(Mode::Ads, &[]);
        let css = b.cosmetic_css("https://other.example/", Some((&names(&["banner-ad", "content"]), &names(&[])))).unwrap();
        assert!(css.contains(".banner-ad{display:none!important}") && !css.contains(".content"), "{css}");
        assert!(b.cosmetic_css("https://other.example/", Some((&names(&["content"]), &names(&[])))).is_none());
    }

    #[test]
    fn a_site_exception_rule_and_the_user_exception_both_turn_hiding_off() {
        let b = cosmetic_blocker(Mode::Ads, &["other.example"]);
        assert!(b.cosmetic_css("https://other.example/", Some((&names(&["banner-ad"]), &names(&[])))).is_none());
        assert!(b.cosmetic_css("https://www.other.example/", None).is_none());
        let css = cosmetic_blocker(Mode::Ads, &[]).cosmetic_css("https://news.example/", Some((&names(&["banner-ad"]), &names(&[]))));
        assert!(css.is_none(), "news.example has #@#.banner-ad");
    }

    fn scriptlet_blocker(mode: Mode, allow: &[&str]) -> Blocker {
        let b = Blocker::default();
        b.configure(mode, allow.iter().map(|h| (*h).to_string()).collect());
        let text = "news.example##+js(set-constant, adsEnabled, false)
news.example##+js(aopr, tracker.start)
news.example##+js(no-such-scriptlet, x)
other.example##+js(remove-attr, onclick, a.ad)
||ads.example.com^
";
        let lists = Lists { ubo: vec![text.into()], ..Lists::default() };
        if let Some(engine) = build_engine(mode, &lists) {
            b.install(mode, engine);
        }
        b
    }

    #[test]
    fn a_scriptlet_rule_becomes_a_call_of_our_own_function() {
        let script = scriptlet_blocker(Mode::Ads, &[]).scriptlet_js("https://news.example/story").unwrap();
        assert!(script.starts_with("(function(){") && script.ends_with("})();"));
        assert!(script.contains("if(window!==window.top)return;"), "top frame only");
        assert!(script.contains("function godriTrap(") && script.contains("function godriSetConstant("));
        assert!(script.contains(r#"godriSetConstant("adsEnabled", "false")"#), "{script}");
        assert!(script.contains(r#"godriAbortOnRead("tracker.start")"#), "{script}");
        assert!(!script.contains("no-such-scriptlet") && !script.contains("godriRemoveAttr"));
    }

    #[test]
    fn scriptlets_count_only_from_the_ublock_lists() {
        let rule = "news.example##+js(set-constant, adsEnabled, false)
||ads.example.com^
";
        let build = |lists: Lists| {
            let b = Blocker::default();
            b.configure(Mode::Ads, HashSet::new());
            b.install(Mode::Ads, build_engine(Mode::Ads, &lists).unwrap());
            b
        };
        let from_easylist = build(Lists { ads: Some(rule.into()), privacy: Some(rule.into()), ..Lists::default() });
        assert_eq!(from_easylist.scriptlet_js("https://news.example/"), None);
        assert!(from_easylist.blocks("https://ads.example.com/a.js", "https://news.example/", Kind::Script));
        let from_ublock = build(Lists { ubo: vec![rule.into()], ..Lists::default() });
        assert!(from_ublock.scriptlet_js("https://news.example/").is_some());
    }

    #[test]
    fn the_common_ublock_scriptlets_are_known_by_name_and_alias() {
        let b = Blocker::default();
        b.configure(Mode::Ads, HashSet::new());
        let text = "a.example##+js(acs, document.write, /ads/)
b.example##+js(abort-current-script, Math.random)
c.example##+js(nowoif)
d.example##+js(aeld, click, /pop/)
e.example##+js(addEventListener-defuser, load)
";
        b.install(Mode::Ads, build_engine(Mode::Ads, &Lists { ubo: vec![text.into()], ..Lists::default() }).unwrap());
        let call = |host: &str, needle: &str| b.scriptlet_js(&format!("https://{host}/")).unwrap_or_default().contains(needle);
        assert!(call("a.example", "godriAbortCurrentScript(\"document.write\", \"/ads/\")"));
        assert!(call("b.example", "godriAbortCurrentScript(\"Math.random\")"));
        assert!(call("c.example", "godriNoWindowOpen()"));
        assert!(call("d.example", "godriDefuseListener(\"click\", \"/pop/\")"));
        assert!(call("e.example", "godriDefuseListener(\"load\")"));
        assert!(call("a.example", "function godriMatcher(") && call("a.example", "function godriTrap("));
    }

    #[test]
    fn redirect_rules_of_the_ublock_lists_do_not_block() {
        let b = Blocker::default();
        b.configure(Mode::Ads, HashSet::new());
        let text = "||stub.example^$script,redirect=noopjs
||plain.example^
";
        b.install(Mode::Ads, build_engine(Mode::Ads, &Lists { ubo: vec![text.into()], ..Lists::default() }).unwrap());
        assert!(!b.blocks("https://stub.example/a.js", "https://news.example/", Kind::Script));
        assert!(b.blocks("https://plain.example/a.js", "https://news.example/", Kind::Script));
    }

    #[test]
    fn the_scriptlets_of_another_site_are_not_sent() {
        let script = scriptlet_blocker(Mode::Ads, &[]).scriptlet_js("https://other.example/").unwrap();
        assert!(script.contains("godriRemoveAttr(") && script.contains("godriWatch"));
        assert!(!script.contains("godriSetConstant("));
        assert_eq!(scriptlet_blocker(Mode::Ads, &[]).scriptlet_js("https://plain.example/"), None);
    }

    #[test]
    fn scriptlets_run_only_in_the_ads_mode_and_not_on_exception_sites() {
        assert_eq!(scriptlet_blocker(Mode::Trackers, &[]).scriptlet_js("https://news.example/"), None);
        assert_eq!(scriptlet_blocker(Mode::Off, &[]).scriptlet_js("https://news.example/"), None);
        assert_eq!(scriptlet_blocker(Mode::Ads, &["news.example"]).scriptlet_js("https://www.news.example/"), None);
        assert_eq!(Blocker::default().scriptlet_js("https://news.example/"), None);
    }

    #[test]
    fn only_web_pages_get_scriptlets() {
        let b = scriptlet_blocker(Mode::Ads, &[]);
        assert_eq!(b.scriptlet_js("tandem://start"), None);
        assert_eq!(b.scriptlet_js("not a url"), None);
    }

    #[test]
    fn an_argument_cannot_break_out_of_its_string() {
        let b = Blocker::default();
        b.configure(Mode::Ads, HashSet::new());
        let text = "news.example##+js(set-constant, a, x\\\"); alert(1); (\\\")\n";
        b.install(Mode::Ads, build_engine(Mode::Ads, &Lists { ubo: vec![text.into()], ..Lists::default() }).unwrap());
        let script = b.scriptlet_js("https://news.example/").unwrap_or_default();
        let call = script.lines().find(|l| l.starts_with("godriSetConstant(")).unwrap_or_default();
        assert!(!call.is_empty(), "no call in {script}");
        let inner = call.strip_prefix("godriSetConstant(\"a\", \"").and_then(|c| c.strip_suffix("\")")).unwrap_or("<no call>");
        let bare_quote = inner.char_indices().any(|(i, c)| c == '"' && !inner[..i].ends_with(char::from(92)));
        assert!(!bare_quote, "{script}");
    }

    #[test]
    fn only_web_pages_get_cosmetic_rules() {
        let b = cosmetic_blocker(Mode::Ads, &[]);
        assert!(b.cosmetic_css("file:///C:/x.html", None).is_none());
        assert!(b.cosmetic_css("about:blank", None).is_none());
    }

    #[test]
    fn hiding_css_keeps_plain_selectors_only() {
        let css = hiding_css(names(&[".ad", ".ad", "a[href^=\"https://x.example\"]", ".x{color:red}", ".a;b", "<b>", "@import 'x'", ".u{}", "div[style*=\"url(http://e)\"]", "", ".y /* */", "ul > li.ad"]));
        assert_eq!(css, ".ad{display:none!important}\na[href^=\"https://x.example\"]{display:none!important}\nul > li.ad{display:none!important}");
        let many = (0..MAX_SELECTORS + 10).map(|i| format!(".c{i}"));
        assert_eq!(hiding_css(many).lines().count(), MAX_SELECTORS);
        assert!(hiding_css(names(&[&"a".repeat(MAX_SELECTOR_LEN + 1)])).is_empty());
    }

    #[test]
    fn modes_parse_and_fall_back_to_off() {
        assert_eq!(Mode::parse("ads"), Mode::Ads);
        assert_eq!(Mode::parse("trackers"), Mode::Trackers);
        assert_eq!(Mode::parse("x"), Mode::Off);
        assert_eq!(Mode::parse(Mode::Ads.name()), Mode::Ads);
    }

    #[test]
    fn trackers_mode_ignores_ad_rules() {
        let b = blocker(Mode::Trackers, &[]);
        assert!(b.blocks("https://track.example.org/p.gif", "https://site.com/", Kind::Image));
        assert!(!b.blocks("https://ads.example.com/a.js", "https://site.com/", Kind::Script));
    }

    #[test]
    fn ads_mode_blocks_both_lists() {
        let b = blocker(Mode::Ads, &[]);
        assert!(b.blocks("https://ads.example.com/a.js", "https://site.com/", Kind::Script));
        assert!(b.blocks("https://track.example.org/p.gif", "https://site.com/", Kind::Image));
        assert!(!b.blocks("https://site.com/app.js", "https://site.com/", Kind::Script));
    }

    #[test]
    fn third_party_rule_spares_the_same_site() {
        let b = blocker(Mode::Trackers, &[]);
        assert!(!b.blocks("https://track.example.org/p.gif", "https://track.example.org/", Kind::Image));
    }

    #[test]
    fn exception_covers_the_host_and_its_subdomains() {
        let b = blocker(Mode::Ads, &["site.com"]);
        assert!(!b.blocks("https://ads.example.com/a.js", "https://site.com/", Kind::Script));
        assert!(!b.blocks("https://ads.example.com/a.js", "https://www.site.com/x", Kind::Script));
        assert!(b.blocks("https://ads.example.com/a.js", "https://notsite.com/", Kind::Script));
    }

    #[test]
    fn nothing_is_blocked_while_off_or_not_loaded() {
        let b = Blocker::default();
        assert!(!b.blocks("https://ads.example.com/a.js", "https://site.com/", Kind::Script));
        assert!(b.configure(Mode::Ads, HashSet::new()), "rules must be built for a new mode");
        assert!(!b.ready());
        assert!(!b.blocks("https://ads.example.com/a.js", "https://site.com/", Kind::Script));
        assert!(build_engine(Mode::Off, &lists()).is_none());
    }

    #[test]
    fn rules_built_for_another_mode_are_not_used() {
        let b = blocker(Mode::Ads, &[]);
        assert!(!b.configure(Mode::Ads, HashSet::new()));
        assert!(b.configure(Mode::Trackers, HashSet::new()), "mode change needs a rebuild");
        assert!(!b.blocks("https://ads.example.com/a.js", "https://site.com/", Kind::Script));
    }

    #[test]
    fn a_stale_build_is_not_installed() {
        let b = Blocker::default();
        b.configure(Mode::Trackers, HashSet::new());
        b.install(Mode::Ads, build_engine(Mode::Ads, &lists()).unwrap());
        assert!(!b.ready());
    }

    #[test]
    fn missing_downloads_fall_back_to_the_bundled_list() {
        let none = Lists { fallback: "||fallback.example^\n".into(), ..Lists::default() };
        let b = Blocker::default();
        b.configure(Mode::Ads, HashSet::new());
        b.install(Mode::Ads, build_engine(Mode::Ads, &none).unwrap());
        assert!(b.blocks("https://fallback.example/x.js", "https://site.com/", Kind::Script));
    }

    #[test]
    fn non_web_pages_and_bad_urls_are_not_blocked() {
        let b = blocker(Mode::Ads, &[]);
        assert!(!b.blocks("not a url", "https://site.com/", Kind::Other));
        assert_eq!(host_of("ftp://a.com/"), None);
        assert_eq!(host_of("https://A.Com/x").as_deref(), Some("a.com"));
    }

    #[test]
    fn servo_destinations_map_to_kinds() {
        assert_eq!(servo_kind("Script"), Kind::Script);
        assert_eq!(servo_kind("IFrame"), Kind::Subdocument);
        assert_eq!(servo_kind("None"), Kind::Xhr);
        assert_eq!(servo_kind("Report"), Kind::Other);
    }

    fn ads_blocker() -> Blocker {
        blocker(Mode::Ads, &[])
    }

    #[test]
    fn the_pages_own_document_is_never_dropped_and_resets_the_count() {
        let (b, guard) = (ads_blocker(), PageGuard::default());
        let page = Some("https://site.com/");
        assert!(guard.should_drop(&b, "https://ads.example.com/a.js", page, Load::Resource(Kind::Script)));
        assert_eq!(guard.blocked(), 1);
        guard.navigating("https://ads.example.com/landing");
        assert!(!guard.should_drop(&b, "https://ads.example.com/landing", page, Load::Document));
        assert_eq!(guard.blocked(), 0);
    }

    #[test]
    fn the_own_document_matches_even_when_the_two_addresses_are_spelled_differently() {
        for (navigation, request) in [
            ("https://Site.com", "https://site.com/"),
            ("https://site.com/page#top", "https://site.com/page"),
            ("https://site.com:443/a", "https://site.com/a"),
            ("https://site.com/a?q=1#x", "https://site.com/a?q=1"),
        ] {
            let (b, guard) = (ads_blocker(), PageGuard::default());
            guard.navigating(navigation);
            assert!(!guard.should_drop(&b, request, Some("https://old.example/"), Load::Document), "{navigation} vs {request}");
        }
    }

    #[test]
    fn a_different_document_does_not_use_up_the_pending_navigation() {
        let (b, guard) = (ads_blocker(), PageGuard::default());
        guard.navigating("https://site.com/");
        assert!(guard.should_drop(&b, "https://ads.example.com/frame.html", Some("https://old.example/"), Load::Document));
        assert!(!guard.should_drop(&b, "https://site.com/", Some("https://old.example/"), Load::Document));
    }

    #[test]
    fn same_document_tells_pages_apart() {
        assert!(!same_document("https://site.com/a", "https://site.com/b"));
        assert!(!same_document("https://site.com/?a=1", "https://site.com/?a=2"));
        assert!(!same_document("http://site.com/", "https://site.com/"));
        assert!(same_document("not a url", "not a url"));
        assert!(!same_document("not a url", "other"));
    }

    #[test]
    fn other_documents_are_checked_as_iframes() {
        let (b, guard) = (ads_blocker(), PageGuard::default());
        guard.navigating("https://site.com/");
        assert!(!guard.should_drop(&b, "https://site.com/", Some("https://site.com/"), Load::Document));
        assert!(guard.should_drop(&b, "https://ads.example.com/frame.html", Some("https://site.com/"), Load::Document));
        assert_eq!(guard.blocked(), 1);
    }

    #[test]
    fn nothing_is_dropped_or_counted_when_off_or_without_a_page() {
        let guard = PageGuard::default();
        assert!(!guard.should_drop(&Blocker::default(), "https://ads.example.com/a.js", Some("https://site.com/"), Load::Resource(Kind::Script)));
        assert!(!guard.should_drop(&ads_blocker(), "https://ads.example.com/a.js", None, Load::Resource(Kind::Script)));
        assert_eq!(guard.blocked(), 0);
    }
}
