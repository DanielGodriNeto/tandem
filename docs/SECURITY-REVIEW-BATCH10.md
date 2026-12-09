# Security review, batch 10 (read-only review, no tests run)

Result: no confirmed medium or higher finding. Items below are low or unverified.

## 1. Scriptlets from uBlock lists - OK
- The adblock 0.13.6 crate renders only registered resources. Each Godri scriptlet is a function-style resource; arguments go through `stringify_arg::<true>` (escapes `"`, `\`, control chars) in resource_storage.rs. Quote escape is not possible. Unknown names produce nothing (app/src/scriptlets.rs:200-218, blocker.rs:446-470 tests).
- EasyList/EasyPrivacy lose every `##+js(` and `#@#+js(` line (list_rules.rs:6-36, blocker.rs:112-116). Only ublock-filters and quick-fixes (HTTPS-only curl, filter_lists.rs:38-39,77) keep them.
- Only http/https hosts get a script (blocker.rs:242, host_of), so tandem:// and internal pages get none. The UI view (main.rs:190) never calls on_page_script. Chromium: only ViewRole::Tab (chromium_engine.rs:90). Script is top-frame only (blocker.rs:251).
- Property chains are regex-limited and `__proto__/prototype/constructor` are refused (scriptlets.rs:14-16). Needles are length-capped (300).

## Low
- L1 scriptlets.rs:125: `new RegExp(m[1])` is built from a list rule and tested against script text and URLs. A hostile or compromised list could add a catastrophic-backtracking pattern and freeze the page. Fix: refuse patterns containing nested quantifiers, or use plain text only.
- L2 risky_download.rs:5-8: the list lacks chm, appinstaller, xll, iso, img, vhd, vhdx, docm, xlsm, pptm, settingcontent-ms, library-ms, theme, themepack, sct, ws, mht, py, pyw, ps2, msh, diagcab, jnlp, xbap. Fix: add them.
- L3 risky_download.rs:14: a name such as `a.exe::$DATA` yields ext `exe::$data` and is not flagged. Chromium normally replaces `:`; fix is cheap: cut the name at the first `:` before checking.
- L4 Double extensions, trailing dots and spaces, case, `.lnk .url .hta .cpl .msix .appx .jar .reg` are covered (risky_download.rs:5-20, tests 41-52). The check uses the WebView2-suggested file name, so Content-Disposition names are covered. Agent tabs ask on every download (chromium_engine.rs:45).

## 3. hoverUrl - OK
hover.rs:5-12 strips control and bidi characters and caps text at 2048 chars. It flows only to state.rs hover_url and then to the status bar as a text node (dom.js append uses createTextNode; title attribute only). No consumer opens it (grep: tabs.rs:1009 only).

## 4. Servo find - OK
find.rs:32-72 uses splitText, createElement('mark') and appendChild. There is no innerHTML. undo() uses createTextNode(m.textContent). The query goes through serde_json quoting. The answer is re-parsed by parse_result (find.rs:75+).

## Not verified / risks
- UNVERIFIED (about 50% sure): Servo ignores ViewRole (factory.rs:41-42), and run_scriptlets (servo_engine.rs:93-97) runs for every Servo view. ensure_engine (tabs.rs:335-341) uses pick_engine without the agent check that navigate has (tabs.rs:676). If an agent tab can start or be restored on Servo, it would get scriptlets and cosmetic CSS. Check tabs/agent.rs:87 and the restore path; fix is to force Chromium for agent tabs in ensure_engine.
- Not checked: ScriptSlot race in webview2_ext.rs:431-452, MessageBox reentrancy and dialog flooding in confirm(), Servo downloads.
- Tests were not run (turn limit).

## Correções (batch 11)
- L1: corrigido. `godriSafePattern` recusa padrões com mais de 200 caracteres, referência de volta e grupo com quantificador repetido; o texto testado tem no máximo 20000 caracteres. Teste num Chrome headless com `/(a+)+$/`.
- L2: corrigido. A lista de extensões perigosas ganhou imagens de disco, documentos com macro, scripts e outros (chm, appinstaller, iso, img, vhd, vhdx, docm, xlsm, pptm, py, jnlp e mais).
- L3: corrigido. O nome é cortado no primeiro `:` antes da checagem, então `a.exe::$DATA` conta como `a.exe`.
