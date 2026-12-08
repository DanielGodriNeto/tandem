//! The JavaScript the core runs inside agent tabs, and how results are shaped.
//! Every value from the agent is embedded as a JSON string literal.

use serde_json::{json, Value};

use super::proto::{truncate_utf8, Response, WaitTarget, MAX_TEXT};

fn lit(text: &str) -> String {
    serde_json::to_string(text).unwrap_or_else(|_| "\"\"".into())
}

pub fn read() -> String {
    "(function(){var t=document.body?document.body.innerText:'';\
     return {title:document.title,url:location.href,text:t};})()"
        .to_string()
}

pub fn click(selector: &str) -> String {
    format!(
        "(function(s){{try{{var e=document.querySelector(s);if(!e)return {{ok:false,error:'not_found'}};\
         e.scrollIntoView({{block:'center'}});e.click();return {{ok:true}};}}\
         catch(x){{return {{ok:false,error:'bad_selector'}};}}}})({})",
        lit(selector)
    )
}

pub fn eval(js: &str) -> String {
    format!(
        "(function(){{try{{return {{ok:true,value:(0,eval)({})}};}}\
         catch(x){{return {{ok:false,error:String(x&&x.message||x)}};}}}})()",
        lit(js)
    )
}

/// Marks the element `type` will write to and reports what it is.
pub fn type_find(selector: &str, nonce: u64) -> String {
    format!(
        "(function(s,n){{try{{var e=document.querySelector(s);if(!e)return {{found:false}};\
         var tag=e.tagName.toLowerCase();\
         var ed=(tag==='input'||tag==='textarea')?!e.readOnly&&!e.disabled:!!e.isContentEditable;\
         e.setAttribute('data-godri-t',n);\
         return {{found:true,tag:tag,type:String(e.type||e.getAttribute('type')||''),\
         autocomplete:e.getAttribute('autocomplete')||'',name:e.getAttribute('name')||'',\
         id:e.id||'',editable:ed}};}}catch(x){{return {{found:false,error:'bad_selector'}};}}}})({},{})",
        lit(selector),
        lit(&nonce.to_string())
    )
}

/// Writes `text` into the marked element and removes the mark.
pub fn type_apply(nonce: u64, text: &str) -> String {
    format!(
        "(function(n,t){{try{{var e=document.querySelector('[data-godri-t=\"'+n+'\"]');\
         if(!e)return {{ok:false,error:'gone'}};e.removeAttribute('data-godri-t');\
         if(String(e.type).toLowerCase()==='password')return {{ok:false,error:'refused_password_field'}};\
         e.focus();\
         if(e.tagName==='INPUT'||e.tagName==='TEXTAREA'){{\
         var d=Object.getOwnPropertyDescriptor(Object.getPrototypeOf(e),'value');\
         if(d&&d.set)d.set.call(e,t);else e.value=t;}}else{{e.textContent=t;}}\
         e.dispatchEvent(new Event('input',{{bubbles:true}}));\
         e.dispatchEvent(new Event('change',{{bubbles:true}}));return {{ok:true}};}}\
         catch(x){{return {{ok:false,error:'type_failed'}};}}}})({},{})",
        lit(&nonce.to_string()),
        lit(text)
    )
}

pub fn type_abort(nonce: u64) -> String {
    format!(
        "(function(n){{var e=document.querySelector('[data-godri-t=\"'+n+'\"]');\
         if(e)e.removeAttribute('data-godri-t');return {{ok:true}};}})({})",
        lit(&nonce.to_string())
    )
}

/// Looks for what needs a human: a password field, a card field or a captcha.
/// Answers the code (`password`, `card`, `captcha`) or an empty string.
pub fn detect() -> String {
    "(function(){try{var q=function(s){return document.querySelector(s)};\
     if(q('input[type=password]'))return 'password';\
     if(q('input[autocomplete^=\"cc-\"],input[autocomplete*=\" cc-\"]'))return 'card';\
     if(q('iframe[src*=\"recaptcha\"],iframe[src*=\"hcaptcha\"],iframe[src*=\"challenges.cloudflare.com\"],\
.g-recaptcha,.h-captcha,.cf-turnstile'))return 'captcha';\
     return '';}catch(x){return '';}})()"
        .to_string()
}

/// Selector probe for `wait`; `load` is answered from the engine's own state first.
pub fn probe(target: &WaitTarget) -> String {
    match target {
        WaitTarget::Load => "document.readyState==='complete'".to_string(),
        WaitTarget::Selector(s) => format!(
            "(function(s){{try{{return !!document.querySelector(s);}}catch(x){{return null;}}}})({})",
            lit(s)
        ),
    }
}

fn parse(raw: &str) -> Option<Value> {
    serde_json::from_str(raw).ok()
}

/// `read` result: title, url and text cut to the size cap.
pub fn shape_read(raw: &str) -> Response {
    let Some(Value::Object(page)) = parse(raw) else { return Response::err("bad_result") };
    let text = page.get("text").and_then(Value::as_str).unwrap_or("");
    let (text, truncated) = truncate_utf8(text, MAX_TEXT);
    Response::ok(json!({
        "title": page.get("title").and_then(Value::as_str).unwrap_or(""),
        "url": page.get("url").and_then(Value::as_str).unwrap_or(""),
        "text": text,
        "truncated": truncated,
    }))
}

/// `{ok:true,...}` becomes data without the flag; `{ok:false,error}` becomes an error.
pub fn shape_action(raw: &str) -> Response {
    match parse(raw) {
        Some(Value::Object(mut obj)) => match obj.remove("ok") {
            Some(Value::Bool(true)) => Response::ok(Value::Object(obj)),
            _ => Response::err(obj.get("error").and_then(Value::as_str).unwrap_or("failed").to_string()),
        },
        _ => Response::err("bad_result"),
    }
}

/// `type` first step: the element facts as they came.
pub fn shape_facts(raw: &str) -> Response {
    match parse(raw) {
        Some(value @ Value::Object(_)) => Response::ok(value),
        _ => Response::err("bad_result"),
    }
}

/// `detect` result: the UI text of what was found, or `null`.
pub fn shape_detect(raw: &str) -> Response {
    match parse(raw) {
        Some(Value::String(code)) => Response::ok(json!({ "detected": super::rules::detection_reason(&code) })),
        _ => Response::err("bad_result"),
    }
}

pub fn shape_probe(raw: &str) -> Response {
    match parse(raw) {
        Some(Value::Bool(ready)) => Response::ok(json!({ "ready": ready })),
        Some(Value::Null) => Response::err("bad_selector"),
        _ => Response::err("bad_result"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agent_values_are_embedded_as_escaped_string_literals() {
        let script = click("a\"); alert(1); (\"");
        assert!(script.contains(r#"("a\"); alert(1); (\"")"#), "{script}");
        assert!(!script.contains("a\"); alert"));
    }

    #[test]
    fn typed_text_cannot_break_out_of_its_literal() {
        let script = type_apply(7, "x'+alert(1)+'\n</script>");
        assert!(script.contains(r#""x'+alert(1)+'\n</script>""#), "{script}");
    }

    #[test]
    fn read_is_cut_to_the_size_cap() {
        let big = "é".repeat(MAX_TEXT);
        let raw = json!({"title":"t","url":"u","text":big}).to_string();
        let resp = shape_read(&raw);
        let data = resp.data.unwrap();
        assert_eq!(data["truncated"], true);
        assert!(data["text"].as_str().unwrap().len() <= MAX_TEXT);
        assert_eq!(data["title"], "t");
    }

    #[test]
    fn small_pages_are_not_marked_truncated() {
        let resp = shape_read(r#"{"title":"t","url":"u","text":"hello"}"#);
        assert_eq!(resp.data.unwrap()["truncated"], false);
    }

    #[test]
    fn action_results_map_to_data_or_error() {
        let ok = shape_action(r#"{"ok":true,"value":3}"#);
        assert!(ok.ok);
        assert_eq!(ok.data.unwrap()["value"], 3);
        let bad = shape_action(r#"{"ok":false,"error":"not_found"}"#);
        assert_eq!(bad.error.as_deref(), Some("not_found"));
        assert_eq!(shape_action("garbage").error.as_deref(), Some("bad_result"));
    }

    #[test]
    fn detection_answers_with_ui_text_or_null() {
        assert_eq!(shape_detect(r#""password""#).data.unwrap()["detected"], "Campo de senha na página");
        assert!(shape_detect(r#""""#).data.unwrap()["detected"].is_null());
        assert!(shape_detect("5").error.is_some());
    }

    #[test]
    fn probes_report_ready_or_a_bad_selector() {
        assert_eq!(shape_probe("true").data.unwrap()["ready"], true);
        assert_eq!(shape_probe("false").data.unwrap()["ready"], false);
        assert_eq!(shape_probe("null").error.as_deref(), Some("bad_selector"));
    }
}
