# Security review (read-only, by reading; nothing executed)

Date: 2026-12-07. Scope: app/src protocol, IPC, persistence, downloads, cookie transfer.
Result: no High or Critical issues. Two Medium/Low-Medium items, rest are hardening notes.

## Verified OK
- protocol.rs:34-42 `lookup` matches only against the embedded UI_FILES table; no filesystem access. `..`, `.`, empty segments and `\` rejected. Percent-encoded `%2e%2e` is not decoded, so it just misses the table (test at :90). MIME by extension (:18); unknown = octet-stream. No XSS-relevant sniffing risk beyond missing `X-Content-Type-Options` (see H1).
- IPC reachability: only the UI webview sets `with_ipc_handler` (main.rs:128). Content tabs use `WebViewBuilder::new()` with no handler (chromium_engine.rs:69). Verified in wry-0.58.2 webview2/mod.rs:525 that the WebMessageReceived handler is attached only when a handler is set, so a page calling `window.ipc.postMessage` goes nowhere. Servo tabs have no path to the UI webview. The `tandem.localhost` resource filter (mod.rs:1067-1076) is added per webview, so content views do not resolve it.
- No origin check in the IPC handler (main.rs:128-130), but the UI webview never navigates away (no external links/iframes; grep of ui/js). All page-derived strings (title, url) are rendered with `createTextNode`/`textContent` (dom.js:5-9, mount). The only `innerHTML` is icons.js:61 with a constant path table. So there is no XSS route to IPC today.
- IPC command surface (commands.rs:14-46) is a closed serde enum; unknown/malformed ignored. No command takes a path or runs a program except `download_open`, which uses a stored path (never UI-supplied), rejects `"` and non-absolute (commands.rs:162) and calls explorer with raw_arg.
- store.rs:30-36 atomic write (temp + rename). session.rs, settings.rs, library.rs use it. Malformed files fall back to defaults (no panic). History capped at 5000 (library.rs:8).
- downloads.rs/chromium_engine.rs:36-42: name is `path.file_name()` (single component, so no traversal), joined to `%USERPROFILE%\Downloads`; `unique_path` never overwrites (and reserves names of in-flight downloads, :68).
- cookie_transfer.rs: foreign-domain cookies dropped (:37), exact-host Domain narrowed to host-only (:40), Path/Secure/HttpOnly/SameSite preserved. No logging anywhere (grep println/eprintln/dbg: none); cookies are not written to session/library files (session.rs, library.rs docs and structs hold none).

## Findings

### M1 (Low-Medium, data loss) Corrupt or truncated file is silently replaced; two stores are not atomic
- rules.rs:~60-70 (`save` uses `std::fs::write`) and grouping.rs:282-287 (same) are not atomic: a crash/power loss mid-write leaves a truncated file, which `from_json`/`load` swallow as empty and the next save overwrites. Learned engine rules and group model are lost.
- store.rs:15-18 + library.rs:199-204: any parse error returns `None` -> `Default`, and the first mutation (`library::save`) overwrites the file. One bad byte (or a future schema change) wipes all bookmarks/notes/reading list with no backup.
- Fix: route rules.rs and grouping.rs through `store::save`/`store::load`. In `store::load`, on parse failure rename the file to `<name>.corrupt` before returning None.

### M2 (Medium, privacy) Every visited host is sent to DuckDuckGo
- ui/js/favicon.js:21: `https://icons.duckduckgo.com/ip3/<host>.ico` is requested for each tab, history, bookmark and start-page entry, including hosts of private/intranet sites, with no setting to disable it. This leaks browsing history to a third party (plus the user IP) for a browser that markets privacy.
- Fix: default to the letter tile (`tile()` already exists) and make remote favicons an opt-in setting, or fetch favicons from the page itself (`/favicon.ico` through the engine). At minimum skip non-public hosts (localhost, IPs, single-label).

## Hardening (below medium, no exploit found)
- H1: no CSP on the UI protocol response (protocol.rs:53-57). If any future UI bug lets page text into the DOM, the IPC (open tabs, bookmarks, settings write) is fully exposed because the handler has no origin check. Add `Content-Security-Policy: default-src 'self'; img-src 'self' data: https://icons.duckduckgo.com; style-src 'self' 'unsafe-inline'; script-src 'self'` and `X-Content-Type-Options: nosniff`. Also in the ipc handler check `req.uri()` starts with `http://tandem.localhost/`.
- H2: downloads are accepted silently and unconditionally (chromium_engine.rs:41 returns true), including executables, no prompt. Same as drive-by saves in older browsers; file lands in Downloads. Consider a prompt or blocking `.exe/.msi/.bat/.ps1/.lnk` without a click. Name sanitization relies on WebView2's suggested name (reserved names/trailing dots not re-checked, downloads.rs:31).
- H3: unbounded growth: bookmarks, notes, reading list, `settings` (arbitrary JSON blob, commands.rs:150-154), engine-rules hosts and session tabs have no caps or size limit. Only the UI can feed them, so this is self-inflicted unless H1 is exploited. Cap `SettingsSet` at ~64 KB and notes at a sane length.
- H4: `to_url` (router.rs ~74) accepts `file:` and `data:` typed in the address bar and Chromium loads them with local file access; by design, user-typed only. Session restore (session.json) re-opens whatever URL is stored, so a local attacker who can write %APPDATA%\Tandem can plant `file:` tabs; low value (needs local write already).
- H5: `downloads::unique_path` uses exists() then WebView2 writes: small TOCTOU, not exploitable without local write to Downloads.

## Not verified
- Behavior of WebView2 (sanitization of download names, Mark-of-the-Web on files saved to a handler-chosen path) and Servo cookie-store semantics (host-only vs Domain reporting) were not run. Servo/wry source beyond wry's webview2 mod.rs not read. No build, tests, or app run (as instructed).
