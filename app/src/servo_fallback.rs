//! When a page loaded in Servo shows signs that it will not work there, the tab moves to
//! Chromium. The page is probed once after it loads; this module holds the probe script and
//! the pure decision, so both are tested without an engine.

use serde::Deserialize;

/// Returns the JSON of a `Probe` for the loaded page. `visible` counts what a person could see
/// (text, images, canvas, video, frames, svg, inputs). `mse_videos` counts video elements with
/// no source, which a page fills through Media Source Extensions.
pub const PROBE_SCRIPT: &str = "(function(){var t=document.body?document.body.innerText:'';\
var v=document.querySelectorAll('video'),m=0;\
for(var i=0;i<v.length;i++){if(!v[i].getAttribute('src')&&!v[i].querySelector('source'))m++;}\
return JSON.stringify({visible:t.trim().length+document.images.length\
+document.querySelectorAll('canvas,video,iframe,svg,input').length,\
mse_videos:m,has_mse:typeof MediaSource!=='undefined',text:t.slice(0,2000)});})()";

/// What the probe saw on the page.
#[derive(Debug, Deserialize, PartialEq, Eq)]
pub struct Probe {
    pub visible: u32,
    pub mse_videos: u32,
    pub has_mse: bool,
    pub text: String,
}

/// Sentences a site shows when it turns a browser away, lower case.
const REFUSALS: &[&str] = &[
    "your browser can't play this video",
    "your browser isn't supported",
    "your browser is not supported",
    "unsupported browser",
    "works with mozilla firefox",
    "works with google chrome",
    "navegador não suportado",
    "navegador não é suportado",
    "seu navegador não é compatível",
];

/// Reads the probe's JSON; `None` for anything that is not one.
pub fn parse(json: &str) -> Option<Probe> {
    serde_json::from_str(json).ok()
}

/// Why this page cannot stay in Servo, as the end of "O Servo ... em <site>"; `None` when it
/// looks fine. Blank comes first, then a site that refuses the browser, then video the page
/// can only play through an API Servo lacks.
pub fn verdict(probe: &Probe) -> Option<&'static str> {
    if probe.visible == 0 {
        return Some("abriu em branco");
    }
    let text = probe.text.to_lowercase();
    if REFUSALS.iter().any(|phrase| text.contains(phrase)) {
        return Some("não foi aceito");
    }
    if probe.mse_videos > 0 && !probe.has_mse {
        return Some("não toca vídeo");
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn probe(visible: u32, mse_videos: u32, has_mse: bool, text: &str) -> Probe {
        Probe { visible, mse_videos, has_mse, text: text.into() }
    }

    #[test]
    fn a_normal_page_stays() {
        assert_eq!(verdict(&probe(120, 0, false, "Example Domain")), None);
        assert_eq!(verdict(&probe(120, 0, true, "Example Domain")), None);
    }

    #[test]
    fn a_blank_page_falls() {
        assert_eq!(verdict(&probe(0, 0, true, "")), Some("abriu em branco"));
    }

    #[test]
    fn a_site_that_turns_the_browser_away_falls() {
        let whatsapp = "WhatsApp works with Mozilla Firefox 115+. Update your browser";
        assert_eq!(verdict(&probe(30, 0, true, whatsapp)), Some("não foi aceito"));
        let youtube = "Your browser can't play this video. Learn more";
        assert_eq!(verdict(&probe(30, 1, true, youtube)), Some("não foi aceito"));
        assert_eq!(verdict(&probe(30, 0, true, "NAVEGADOR NÃO SUPORTADO")), Some("não foi aceito"));
    }

    #[test]
    fn a_player_with_no_media_source_falls_but_plain_video_stays() {
        assert_eq!(verdict(&probe(50, 1, false, "Watch")), Some("não toca vídeo"));
        assert_eq!(verdict(&probe(50, 1, true, "Watch")), None);
        assert_eq!(verdict(&probe(50, 0, false, "Watch")), None);
    }

    #[test]
    fn an_ordinary_mention_of_browsers_stays() {
        assert_eq!(verdict(&probe(50, 0, true, "Chrome and Firefox are browsers")), None);
    }

    #[test]
    fn parses_the_probe_json_and_rejects_garbage() {
        let json = r#"{"visible":3,"mse_videos":1,"has_mse":false,"text":"hi"}"#;
        assert_eq!(parse(json), Some(probe(3, 1, false, "hi")));
        assert_eq!(parse("not json"), None);
        assert_eq!(parse(r#"{"visible":-1}"#), None);
    }

    #[test]
    fn the_script_reports_every_field_the_probe_reads() {
        for key in ["visible", "mse_videos", "has_mse", "text"] {
            assert!(PROBE_SCRIPT.contains(key), "{key}");
        }
        assert!(PROBE_SCRIPT.contains("typeof MediaSource"));
    }
}
