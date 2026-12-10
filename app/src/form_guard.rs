//! Tells the core when a Chromium page holds text the user typed and has not sent, so
//! hibernation leaves that tab loaded. A script injected into every normal tab posts
//! `fd:<nonce>:<1|0>` when the state changes; the nonce is the one the gesture script uses.

const MESSAGE_PREFIX: &str = "fd";

/// Reads a page message `fd:<nonce>:<1|0>`; `None` unless the nonce matches and the flag is 0 or 1.
pub fn from_message(nonce: &str, body: &str) -> Option<bool> {
    let mut parts = body.splitn(3, ':');
    let (prefix, given, flag) = (parts.next()?, parts.next()?, parts.next()?);
    if prefix != MESSAGE_PREFIX || given != nonce {
        return None;
    }
    match flag {
        "1" => Some(true),
        "0" => Some(false),
        _ => None,
    }
}

/// The script to inject into every document of a normal tab. Text areas, editable elements and
/// text fields the user changed count (search boxes do not); a `submit` or leaving the page
/// clears the state. Events the page made up (`isTrusted`) are ignored.
pub fn script(nonce: &str) -> String {
    r#"(function(){
if(window.top!==window||!window.ipc)return;
var S="__NONCE__",post=window.ipc.postMessage.bind(window.ipc),touched=new WeakSet(),last=false;
var SKIP={search:1,hidden:1,checkbox:1,radio:1,button:1,submit:1,reset:1,file:1,image:1,range:1,color:1};
function counts(el){
if(!touched.has(el))return false;
var n=(el.getAttribute("name")||"").toLowerCase(),r=el.getAttribute("role");
if(r==="searchbox"||r==="combobox"||n==="q"||n==="query"||n==="search")return false;
if(el.isContentEditable)return(el.textContent||"").trim().length>0;
if(el.tagName==="TEXTAREA")return el.value.trim().length>0;
if(el.tagName==="INPUT"&&!SKIP[(el.type||"text").toLowerCase()])return el.value.length>0;
return false;}
function scan(){
var any=false,all=document.querySelectorAll("textarea,input,[contenteditable]");
for(var i=0;i<all.length&&!any;i++)any=counts(all[i]);
if(any!==last){last=any;post("fd:"+S+":"+(any?"1":"0"));}}
document.addEventListener("input",function(e){if(!e.isTrusted)return;touched.add(e.target);scan();},true);
document.addEventListener("submit",function(e){if(!e.isTrusted)return;touched=new WeakSet();scan();},true);
window.addEventListener("pagehide",function(){touched=new WeakSet();scan();});
})();"#
        .replace("__NONCE__", nonce)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_needs_the_nonce_and_a_flag() {
        assert_eq!(from_message("abc", "fd:abc:1"), Some(true));
        assert_eq!(from_message("abc", "fd:abc:0"), Some(false));
        assert_eq!(from_message("abc", "fd:xyz:1"), None);
        assert_eq!(from_message("abc", "tg:abc:1"), None);
        assert_eq!(from_message("abc", "fd:abc:2"), None);
        assert_eq!(from_message("abc", "fd:abc:"), None);
        assert_eq!(from_message("abc", "fd:abc"), None);
        assert_eq!(from_message("abc", "fd:abc:11"), None);
    }

    #[test]
    fn the_script_carries_the_nonce_and_checks_trust() {
        let s = script("n0nce");
        assert!(s.contains("\"n0nce\""));
        assert!(!s.contains("__NONCE__"));
        assert_eq!(s.matches("isTrusted").count(), 2);
        assert!(s.contains("fd:"));
    }

    #[test]
    fn the_script_keeps_its_own_reference_to_the_channel() {
        let s = script("n");
        assert!(s.contains("post=window.ipc.postMessage.bind(window.ipc)"));
        assert_eq!(s.matches("window.ipc.postMessage").count(), 1);
    }

    #[test]
    fn the_script_ignores_search_boxes_and_clears_on_submit() {
        let s = script("n");
        assert!(s.contains("search:1"));
        assert!(s.contains("\"submit\""));
        assert!(s.contains("pagehide"));
    }
}
