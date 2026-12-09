//! Line filters applied to downloaded lists before the engine reads them.
//! Scriptlet rules (`##+js(...)`) are accepted from the uBlock lists only, and those lists
//! lose the rules Godri cannot honour: a `redirect` option would block where uBlock serves a
//! harmless stand-in resource, which breaks pages.

fn has_scriptlet(line: &str) -> bool {
    line.contains("##+js(") || line.contains("#@#+js(")
}

/// The options part of a network rule, after the last `$` (empty for cosmetic rules).
fn options_of(line: &str) -> &str {
    if line.contains("##") || line.contains("#@#") || line.contains("#?#") || line.contains("#$#") {
        return "";
    }
    line.rsplit_once('$').map_or("", |(_, options)| options)
}

fn redirects(line: &str) -> bool {
    options_of(line).split(',').any(|o| {
        let name = o.split('=').next().unwrap_or("").trim_start_matches('~');
        name == "redirect" || name == "redirect-rule"
    })
}

fn keep_lines(text: &str, keep: impl Fn(&str) -> bool) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.lines().filter(|l| keep(l)) {
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// A list that may not carry scriptlets (EasyList, EasyPrivacy): every scriptlet rule goes.
pub fn without_scriptlets(text: &str) -> String {
    keep_lines(text, |line| !has_scriptlet(line))
}

/// A uBlock list as Godri uses it: scriptlets stay, redirect rules go.
pub fn for_ublock(text: &str) -> String {
    keep_lines(text, |line| !redirects(line))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scriptlet_rules_are_dropped_from_plain_lists() {
        let text = "||ads.example^\nsite.example##+js(set, a, b)\nsite.example#@#+js(set, a, b)\n##.banner\n! comment ##+js(x) note\n";
        assert_eq!(without_scriptlets(text), "||ads.example^\n##.banner\n");
    }

    #[test]
    fn redirect_rules_are_dropped_from_ublock_lists() {
        let text = "||a.example^$script,redirect=noopjs\n||b.example^$redirect-rule=noopjs,domain=x.com\n||c.example^$third-party\nsite.example##+js(set, a, b)\nsite.example##.x[title=\"$redirect=1\"]\n||d.example^$image,3p\n";
        assert_eq!(for_ublock(text), "||c.example^$third-party\nsite.example##+js(set, a, b)\nsite.example##.x[title=\"$redirect=1\"]\n||d.example^$image,3p\n");
    }

    #[test]
    fn a_redirect_look_alike_option_stays() {
        assert_eq!(for_ublock("||a.example^$redirect-ish\n"), "||a.example^$redirect-ish\n");
        assert_eq!(for_ublock("||a.example^$important,redirect=none\n"), "");
    }
}
