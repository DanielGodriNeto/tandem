//! Find in page. Only Chromium can run scripts in a page, so the search is a
//! small script built here and run through `Engine::eval`; its answer comes
//! back as a count for the UI.

use serde::{Deserialize, Serialize};

/// Longest search text sent to a page.
const MAX_CHARS: usize = 256;

/// What the UI learns about a search.
#[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct FindResult {
    /// How many times the text occurs in the page text.
    pub n: u32,
    /// True when a match was selected and scrolled into view.
    pub ok: bool,
}

/// Script for one search step. `clear` drops the selection instead of searching.
pub fn script(text: &str, backwards: bool, clear: bool) -> String {
    let text: String = text.chars().take(MAX_CHARS).collect();
    let quoted = serde_json::to_string(&text).unwrap_or_else(|_| "\"\"".into());
    format!(
        "(function(q,back,clear){{try{{var s=window.getSelection();\
         if(clear||!q){{s.removeAllRanges();return {{n:0,ok:false}};}}\
         var body=((document.body&&document.body.innerText)||'').toLowerCase(),lq=q.toLowerCase(),n=0,i=0;\
         while((i=body.indexOf(lq,i))>=0){{n++;i+=lq.length;}}\
         return {{n:n,ok:window.find(q,false,back,true,false,false,false)}};}}catch(e){{return {{n:0,ok:false}};}}}})({quoted},{backwards},{clear})"
    )
}

/// Reads the page's answer. Page scripts can lie, so only the two known
/// fields survive, and the UI gets a freshly serialised copy.
pub fn parse_result(json: &str) -> Option<String> {
    let result: FindResult = serde_json::from_str(json).ok()?;
    serde_json::to_string(&result).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_the_search_text_as_a_js_string() {
        let s = script("a\"b\\c\n", false, false);
        assert!(s.contains(r#"("a\"b\\c\n",false,false)"#), "{s}");
    }

    #[test]
    fn passes_direction_and_clear() {
        assert!(script("x", true, false).ends_with("(\"x\",true,false)"));
        assert!(script("x", false, true).ends_with("(\"x\",false,true)"));
    }

    #[test]
    fn long_text_is_cut() {
        let s = script(&"a".repeat(1000), false, false);
        assert_eq!(s.matches('a').count() - script("", false, false).matches('a').count(), MAX_CHARS);
    }

    #[test]
    fn keeps_only_known_fields_of_the_answer() {
        assert_eq!(parse_result(r#"{"n":3,"ok":true,"x":"<script>"}"#).as_deref(), Some(r#"{"n":3,"ok":true}"#));
        assert_eq!(parse_result("null"), None);
        assert_eq!(parse_result(r#"{"n":-1,"ok":true}"#), None);
        assert_eq!(parse_result(r#"{"n":"9","ok":true}"#), None);
    }
}
