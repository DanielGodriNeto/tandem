//! Mouse gestures in Chromium tabs: hold the right button, drag, release.
//! A script injected into every page reduces the drag to a string of
//! directions (`L`, `R`, `U`, `D`) and posts it with a per-view nonce; this
//! module builds the script and turns the message into an action. Servo views
//! cannot run injected scripts, so gestures work in Chromium tabs only.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};

/// What a finished drag asks the browser to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gesture {
    Back,
    Forward,
    NewTab,
    CloseTab,
}

const MAX_STROKES: usize = 4;
const MESSAGE_PREFIX: &str = "tg";

/// Left = back, right = forward, up = new tab, down then right = close tab.
pub fn from_strokes(strokes: &str) -> Option<Gesture> {
    match strokes {
        "L" => Some(Gesture::Back),
        "R" => Some(Gesture::Forward),
        "U" => Some(Gesture::NewTab),
        "DR" => Some(Gesture::CloseTab),
        _ => None,
    }
}

/// Reads a page message `tg:<nonce>:<strokes>`; `None` unless the nonce
/// matches and the strokes are a known gesture.
pub fn from_message(nonce: &str, body: &str) -> Option<Gesture> {
    let mut parts = body.splitn(3, ':');
    let (prefix, given, strokes) = (parts.next()?, parts.next()?, parts.next()?);
    let valid = prefix == MESSAGE_PREFIX
        && given == nonce
        && strokes.len() <= MAX_STROKES
        && strokes.chars().all(|c| "LRUD".contains(c));
    if valid {
        from_strokes(strokes)
    } else {
        None
    }
}

/// A new unguessable-enough value for one view; the page script holds it in a closure.
pub fn new_nonce() -> String {
    let mut hasher = RandomState::new().build_hasher();
    hasher.write_u32(std::process::id());
    format!("{:016x}", hasher.finish())
}

/// Switches the already-injected script on or off.
pub fn enabled_script(on: bool) -> String {
    format!("window.__tgOn={on}")
}

/// The script to inject into every document of a view.
pub fn script(nonce: &str, enabled: bool) -> String {
    format!(
        "{};\n{}",
        enabled_script(enabled),
        r#"(function(){
if(window.top!==window||!window.ipc)return;
var S="__NONCE__",MIN=30,pts=null,eat=false;
function strokes(p){var out="",ax=p[0][0],ay=p[0][1];
for(var i=1;i<p.length;i++){var dx=p[i][0]-ax,dy=p[i][1]-ay;
if(Math.max(Math.abs(dx),Math.abs(dy))<MIN)continue;
var d=Math.abs(dx)>Math.abs(dy)?(dx>0?"R":"L"):(dy>0?"D":"U");
if(out.charAt(out.length-1)!==d)out+=d;ax=p[i][0];ay=p[i][1];}
return out;}
window.addEventListener("mousedown",function(e){eat=false;pts=e.button===2&&window.__tgOn!==false?[[e.clientX,e.clientY]]:null;},true);
window.addEventListener("mousemove",function(e){if(!pts)return;if(!(e.buttons&2)){pts=null;return;}pts.push([e.clientX,e.clientY]);},true);
window.addEventListener("mouseup",function(e){if(e.button!==2||!pts)return;var s=strokes(pts);pts=null;
if(s&&s.length<=4){eat=true;window.ipc.postMessage("tg:"+S+":"+s);}},true);
window.addEventListener("contextmenu",function(e){if(eat){eat=false;e.preventDefault();e.stopPropagation();}},true);
})();"#
            .replace("__NONCE__", nonce)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_strokes_map_to_actions() {
        assert_eq!(from_strokes("L"), Some(Gesture::Back));
        assert_eq!(from_strokes("R"), Some(Gesture::Forward));
        assert_eq!(from_strokes("U"), Some(Gesture::NewTab));
        assert_eq!(from_strokes("DR"), Some(Gesture::CloseTab));
        for other in ["", "D", "RL", "DL", "UD", "DRD"] {
            assert_eq!(from_strokes(other), None, "{other}");
        }
    }

    #[test]
    fn a_message_needs_the_nonce() {
        assert_eq!(from_message("abc", "tg:abc:L"), Some(Gesture::Back));
        assert_eq!(from_message("abc", "tg:abc:DR"), Some(Gesture::CloseTab));
        assert_eq!(from_message("abc", "tg:xyz:L"), None);
        assert_eq!(from_message("abc", "tg::L"), None);
        assert_eq!(from_message("abc", "other:abc:L"), None);
        assert_eq!(from_message("abc", "tg:abc"), None);
        assert_eq!(from_message("abc", "tg:abc:LRUDL"), None);
        assert_eq!(from_message("abc", "tg:abc:l"), None);
    }

    #[test]
    fn nonces_differ_per_view() {
        let (a, b) = (new_nonce(), new_nonce());
        assert_eq!(a.len(), 16);
        assert_ne!(a, b);
    }

    #[test]
    fn the_script_carries_the_nonce_and_the_switch() {
        let s = script("deadbeef", false);
        assert!(s.starts_with("window.__tgOn=false;\n("));
        assert!(s.contains("\"deadbeef\""));
        assert!(!s.contains("__NONCE__"));
        assert_eq!(enabled_script(true), "window.__tgOn=true");
    }
}
