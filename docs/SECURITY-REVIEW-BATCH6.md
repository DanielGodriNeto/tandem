# Security review, batch 6 (blocker, filter lists, page menu, print, downloads)

Result: no medium or higher finding. `cargo test --release -p tandem` (run hidden): 273 passed, 0 failed.

## Checked and fine
- filter_lists.rs:70-95: fixed URL consts (no user input in argv, no injection); `--proto =https --proto-redir =https --max-redirs 3 --tlsv1.2 --max-filesize 12 MiB --max-time 60`; `--fail`. Output goes to a fixed `<name>.txt.part` in %APPDATA%\Tandem\filters (file names are consts, no traversal). Content must pass is_valid (UTF-8, header, >=200 rules, no <html) before store::write_atomic. Part file removed on every path.
- blocker.rs: fail-open when mode Off, engine missing or not built for the mode, URL parse error, page None, poisoned lock. Main-frame load exempt via PageGuard (own navigation) and Servo `is_for_main_frame`. Exceptions match the top page host (and subdomains) only.
- The Godri UI view (main.rs:176) never gets `with_blocking`; only ViewRole::Tab does (chromium_engine.rs:83). tandem.localhost cannot be blocked. Agent tabs and panels are unfiltered.
- No panic path found: RefCell borrows in chromium_engine.rs:90 / blocker.rs:240 are short and not re-entrant; RwLock errors handled.
- settings.rs:16-22,123-127: adblockAllow validated on read (ASCII DNS chars, <=253, cap 500). No new IPC command; settings go through the existing settings_set.
- page_menu.rs:66-71,107-112: link/open goals http(s) only, no whitespace/control chars, re-checked at tabs.rs:173; selected text only goes to the search engine.
- print.rs / downloads.rs: reserved names, create_new, Option return, attempt cap OK.

## Low / hardening (below the reporting bar)
1. filter_lists.rs:88: curl.exe reads `.curlrc` and may pick up a `curl-ca-bundle.crt` from the working directory. Only a local attacker can use this, and the list has no code impact. Fix: pass `-q` first and set `.current_dir(System32)`.
2. filter_lists.rs:86 / model.rs:110-123: concurrent refreshes share one `.part` and one `.tmp` file. Worst case is a failed update (is_valid guards content). Fix: serialize with a Mutex or add the pid and a counter to the name.
3. webview2_ext.rs:367-374: after the first "Inspecionar", DevTools stays enabled on that view (F12). User-initiated; acceptable.
4. downloads.rs:55 / chromium_engine.rs:41-46: the download name has no reserved-device-name check (print.rs has one). Chromium normally sanitizes it, so I did not verify an exploit. A claimed empty file remains if a download is cancelled. Fix: reuse print::is_reserved_name in start().
5. Settings UI: an exception such as "com" passes is_host_name and would exempt every .com site. Fix: require a dot or a public-suffix check in the UI.

## Not verified
- Whether WebView2 raises NavigationStarting before the main document's WebResourceRequested with a byte-identical URI (blocker.rs:265 compares strings). A mismatch would make the page's own load be filtered as a subdocument against the previous page. Needs a run with a real window, which I did not do.
- Whether `curl --max-filesize` aborts chunked bodies on the installed curl build (accept() reads the whole file into memory; the 60 s cap bounds it anyway).
- The adblock crate and Servo code were not audited.
