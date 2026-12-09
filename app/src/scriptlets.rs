//! Scriptlets: small page scripts that filter rules of the form `site##+js(name, args)` run
//! in a page (set a property to a fixed value, make a read or write of a property throw,
//! remove an attribute or a class, drop timers). The scripts below are Godri's own; names
//! follow the common filter-list names so ordinary rules find them. The `adblock` crate
//! turns a rule into a call and escapes its arguments as JSON strings; every argument
//! therefore arrives as a string, and each script checks its own input.

use adblock::resources::{MimeType, PermissionMask, Resource, ResourceType};

/// Shared by the property scriptlets: walks `chain` (`a.b.c`) down from `window`, waiting for
/// parts that do not exist yet, and defines the last property with what `descriptor` returns.
/// Only plain names pass, so a rule can never reach `__proto__` or `constructor` by dots.
const TRAP: &str = r#"function godriTrap(chain, descriptor) {
  if (typeof chain !== 'string' || !/^[A-Za-z_$][\w$]*(\.[A-Za-z_$][\w$]*)*$/.test(chain)) return;
  var names = chain.split('.');
  if (names.indexOf('__proto__') >= 0 || names.indexOf('prototype') >= 0 || names.indexOf('constructor') >= 0) return;
  var isObject = function (v) { return v !== null && (typeof v === 'object' || typeof v === 'function'); };
  var walk = function (owner, parts) {
    var prop = parts[0];
    if (parts.length === 1) {
      try { Object.defineProperty(owner, prop, descriptor(owner, prop)); } catch (e) {}
      return;
    }
    var rest = parts.slice(1), current;
    try { current = owner[prop]; } catch (e) { return; }
    if (isObject(current)) { walk(current, rest); return; }
    if (current !== undefined) return;
    var held;
    try {
      Object.defineProperty(owner, prop, {
        configurable: true,
        get: function () { return held; },
        set: function (v) { held = v; if (isObject(v)) walk(v, rest); }
      });
    } catch (e) {}
  };
  walk(window, names);
}"#;

const SET_CONSTANT: &str = r#"function godriSetConstant(chain, raw) {
  var fixed = { 'undefined': undefined, 'false': false, 'true': true, 'null': null, 'emptyString': '', 'emptyArray': [], 'emptyObj': {} };
  var value;
  if (Object.prototype.hasOwnProperty.call(fixed, raw)) value = fixed[raw];
  else if (raw === 'noopFunc') value = function () {};
  else if (raw === 'trueFunc') value = function () { return true; };
  else if (raw === 'falseFunc') value = function () { return false; };
  else if (typeof raw === 'string' && /^-?[0-9]{1,9}$/.test(raw)) value = parseInt(raw, 10);
  else return;
  godriTrap(chain, function () {
    return { configurable: true, get: function () { return value; }, set: function () {} };
  });
}"#;

const ABORT_READ: &str = r#"function godriAbortOnRead(chain) {
  godriTrap(chain, function () {
    return { configurable: true, get: function () { throw new ReferenceError('godri'); }, set: function () {} };
  });
}"#;

const ABORT_WRITE: &str = r#"function godriAbortOnWrite(chain) {
  godriTrap(chain, function (owner, prop) {
    var held = owner[prop];
    return { configurable: true, get: function () { return held; }, set: function () { throw new ReferenceError('godri'); } };
  });
}"#;

/// Runs `change(element, name)` for each name on each match, now and as the page grows (the
/// observer stops after 40 passes, so a page that never settles is left alone).
const WATCH: &str = r#"function godriWatch(names, selector, defaultSelector, change) {
  if (typeof names !== 'string' || names.length > 200 || !/^[A-Za-z_][\w:.-]*(\|[A-Za-z_][\w:.-]*)*$/.test(names)) return;
  var list = names.split('|');
  var query = typeof selector === 'string' && selector.length > 0 && selector.length < 500 ? selector : list.map(defaultSelector).join(',');
  var passes = 0, timer = 0;
  var run = function () {
    timer = 0;
    var found;
    try { found = document.querySelectorAll(query); } catch (e) { return; }
    for (var i = 0; i < found.length; i++) for (var j = 0; j < list.length; j++) change(found[i], list[j]);
  };
  var again = function () {
    if (timer || passes >= 40) return;
    passes++;
    timer = setTimeout(run, 200);
  };
  run();
  var start = function () { run(); new MutationObserver(again).observe(document.documentElement, { childList: true, subtree: true }); };
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', start); else start();
}"#;

const REMOVE_ATTR: &str = r#"function godriRemoveAttr(names, selector) {
  godriWatch(names, selector, function (n) { return '[' + n + ']'; }, function (e, n) { e.removeAttribute(n); });
}"#;

const REMOVE_CLASS: &str = r#"function godriRemoveClass(names, selector) {
  godriWatch(names, selector, function (n) { return '.' + n; }, function (e, n) { e.classList.remove(n); });
}"#;

/// Timers whose callback text contains `needle` (a plain piece of text, no pattern) and, when
/// `delay` is given, that wait exactly that many milliseconds, never run.
const NO_TIMEOUT: &str = r#"function godriNoTimeout(needle, delay) {
  var real = window.setTimeout;
  var wait = typeof delay === 'string' && /^[0-9]{1,9}$/.test(delay) ? parseInt(delay, 10) : -1;
  var text = typeof needle === 'string' ? needle : '';
  window.setTimeout = function (callback, ms) {
    var body = '';
    try { body = String(callback); } catch (e) {}
    if (body.indexOf(text) >= 0 && (wait < 0 || Number(ms) === wait)) return 0;
    return real.apply(this, arguments);
  };
}"#;

/// Standard base64, as `Resource` wants its content.
fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().enumerate().fold(0u32, |n, (i, b)| n | u32::from(*b) << (16 - 8 * i));
        let letters = chunk.len() + 1;
        for i in 0..4 {
            if i < letters {
                out.push(ALPHABET[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

fn resource(name: &str, aliases: &[&str], kind: MimeType, source: &str, dependencies: &[&str]) -> Resource {
    Resource {
        name: name.to_string(),
        aliases: aliases.iter().map(|a| (*a).to_string()).collect(),
        kind: ResourceType::Mime(kind),
        content: base64(source.as_bytes()),
        dependencies: dependencies.iter().map(|d| (*d).to_string()).collect(),
        permission: PermissionMask::default(),
    }
}

/// Every scriptlet Godri knows, for `Engine::use_resources`. A rule naming any other
/// scriptlet does nothing.
pub fn resources() -> Vec<Resource> {
    use MimeType::{ApplicationJavascript as Script, FnJavascript as Helper};
    vec![
        resource("godri-trap.fn", &[], Helper, TRAP, &[]),
        resource("godri-watch.fn", &[], Helper, WATCH, &[]),
        resource("set-constant.js", &["set.js"], Script, SET_CONSTANT, &["godri-trap.fn"]),
        resource("abort-on-property-read.js", &["aopr.js"], Script, ABORT_READ, &["godri-trap.fn"]),
        resource("abort-on-property-write.js", &["aopw.js"], Script, ABORT_WRITE, &["godri-trap.fn"]),
        resource("remove-attr.js", &["ra.js"], Script, REMOVE_ATTR, &["godri-watch.fn"]),
        resource("remove-class.js", &["rc.js"], Script, REMOVE_CLASS, &["godri-watch.fn"]),
        resource("no-setTimeout-if.js", &["nostif.js"], Script, NO_TIMEOUT, &[]),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_the_standard_examples() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn names_and_aliases_are_unique() {
        let mut seen = std::collections::HashSet::new();
        for r in resources() {
            assert!(seen.insert(r.name.clone()), "{}", r.name);
            for a in &r.aliases {
                assert!(seen.insert(a.clone()), "{a}");
            }
        }
    }
}
