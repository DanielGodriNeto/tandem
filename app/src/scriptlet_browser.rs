//! Runs scriptlets in a real (headless) Chrome page, since they are JavaScript. A test skips
//! itself, with a note, when Chrome is not installed (set `CHROME` to point at another one).

use crate::blocker::{build_engine, Blocker, Lists, Mode};
use std::os::windows::process::CommandExt;
use std::process::Command;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const DEFAULT_CHROME: &str = "C:/Program Files/Google/Chrome/Application/chrome.exe";

fn chrome() -> Option<String> {
    let path = std::env::var("CHROME").unwrap_or_else(|_| DEFAULT_CHROME.to_string());
    std::path::Path::new(&path).exists().then_some(path)
}

/// Loads a page whose first script is the scriptlet script of `rules` for `url`, followed by
/// `body` (markup and scripts), and returns the DOM Chrome dumps after the page settled. Pages
/// report by writing into the DOM. `None` when Chrome is missing.
pub fn run_page(name: &str, rules: &str, url: &str, body: &str) -> Option<String> {
    let chrome = chrome().or_else(|| {
        eprintln!("skipped: Chrome not found");
        None
    })?;
    let blocker = Blocker::default();
    blocker.configure(Mode::Ads, Default::default());
    let lists = Lists { ubo: vec![rules.to_string()], ..Lists::default() };
    blocker.install(Mode::Ads, build_engine(Mode::Ads, &lists)?);
    let script = blocker.scriptlet_js(url).unwrap_or_default();

    let dir = std::env::temp_dir().join(format!("godri-scriptlet-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).ok()?;
    let page = dir.join("page.html");
    std::fs::write(&page, format!("<!DOCTYPE html><html><head><meta charset=\"utf-8\"><script>{script}</script></head><body>{body}</body></html>")).ok()?;
    let output = Command::new(chrome)
        .arg("--headless=new")
        .arg("--disable-gpu")
        .arg("--no-first-run")
        .arg("--no-default-browser-check")
        .arg(format!("--user-data-dir={}", dir.join("profile").display()))
        .arg("--virtual-time-budget=4000")
        .arg("--dump-dom")
        .arg(format!("file:///{}", page.display().to_string().replace('\\', "/")))
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    let _ = std::fs::remove_dir_all(&dir);
    Some(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The text of `<pre id="out">` in a dumped page.
pub fn result(dom: &str) -> String {
    let start = dom.find("<pre id=\"out\">").map_or(0, |i| i + "<pre id=\"out\">".len());
    let rest = &dom[start..];
    rest[..rest.find("</pre>").unwrap_or(rest.len())].to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = r#"<pre id="out"></pre><script>document.getElementById('out').textContent = 'adsEnabled=' + window.adsEnabled;</script>"#;

    #[test]
    fn set_constant_runs_in_chrome_before_the_page_scripts() {
        let rules = "news.example##+js(set-constant, adsEnabled, false)\n";
        let Some(dom) = run_page("set", rules, "https://news.example/", PAGE) else { return };
        assert_eq!(result(&dom), "adsEnabled=false");
    }

    #[test]
    fn a_page_of_another_site_is_left_alone() {
        let rules = "news.example##+js(set-constant, adsEnabled, false)\n";
        let Some(dom) = run_page("other", rules, "https://other.example/", PAGE) else { return };
        assert_eq!(result(&dom), "adsEnabled=undefined");
    }
}
