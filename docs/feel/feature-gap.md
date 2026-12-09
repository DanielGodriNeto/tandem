# Vivaldi desktop vs Godri: feature gap

Own code only. Features are listed from public product behaviour, not from Vivaldi source or assets.
Status: done / partial / missing. Effort: S (under a day), M (1-3 days), L (a week or more). Core = needs Rust changes.

## Tabs

| Feature | Godri | Effort | Core | Notes |
|---|---|---|---|---|
| Tab strip, pinned tabs, drag reorder | done | | no | |
| Tab stacks (group of tabs) | done (basic) | | no | Groups act as stacks, collapse by chip. Dropping a tab on the middle of a loose tab creates a stack. |
| Accordion / two-level stack bar | done | | no | Setting `stackStyle`: flat, accordion (collapse by chip), two-level (second row with the active stack's tabs). |
| Tab tiling (several pages side by side) | done | | yes | 2 to 4 Chromium tabs (columns, or 2x2 for four). Ctrl+click tabs, then "Organizar lado a lado" in the tab menu or palette. Draggable dividers (double-click resets), frame on the focused tile, clicking inside a tile makes it the active tab (address bar follows), saved layouts per workspace (window panel and palette). Servo tabs cannot tile (one Servo window). |
| Hibernate tabs | done | | yes | Core `hibernate.rs`. |
| Tab cycler (Ctrl+Tab list with previews) | done | | yes | Recent-order list with page thumbnails (Chromium tabs; others show the favicon tile). |
| Tab hover preview | done | | yes | Title, URL and page thumbnail. Thumbnails come from WebView2 `CapturePreview`, are kept in memory only (40 at most) and never saved. |
| Duplicate tab, close tabs to the right, close duplicates | done | | no | Tab context menu and the quick-command list. |
| Mute tab / audio indicator | done | | yes | Speaker on the tab (click to mute) and a context-menu item. Chromium only (`ICoreWebView2_8`); Servo has no mute API. The mute lasts until the engine is replaced (swap or hibernate). |
| Tab bar position (top/bottom/left/right) | done | | no | Hover card follows the bar side. |
| Workspaces | done | | yes | |
| Sessions (named, save/open) | done | | yes | Window panel: save all tabs or one workspace, open next to the current tabs, delete. File `sessions.json`. |
| Tab trash / reopen closed | done | | yes | |

## Address bar

| Feature | Godri | Effort | Core | Notes |
|---|---|---|---|---|
| Dropdown: open tabs, bookmarks, history, search row | done | | no | |
| Dropdown on empty focus (recent pages) | done | | no | Typed-history ranking done (host counts in localStorage, "Mais usados" section). |
| Search engine suggestions (remote) | missing | M | no | Needs network from UI or core; privacy decision. |
| Search engine nicknames (`g foo`, `d foo`) | done | | no | Five built-in plus custom engines (name, nickname, URL with `%s`) editable in settings; a custom engine can be the default. |
| Quick commands (F2) | done | | no | Palette: tabs, actions, settings, bookmarks, history. |
| Open in new tab (Alt+Enter) | done | | no | |
| Security badge, zoom pill, engine badge | done | | no | |
| Page actions menu (per-site settings) | partial | | yes | Button in the address bar and palette entry: per-site zoom (remembered), images on or off (both engines), JavaScript on or off (Chromium only), reset. Missing: per-site permissions and cookies. |

## Panels

| Feature | Godri | Effort | Core | Notes |
|---|---|---|---|---|
| Bookmarks, history, downloads, notes, reading list, window | done | | partly | Folders in bookmarks panel done. |
| Web panels (site in the side panel) | done | | yes | Any http(s) site, 12 at most, in a Chromium view over the panel body. Rail button per panel, list in the "+" panel. Panels share the default WebView2 profile (logins are shared with tabs). Per-panel zoom (saved), phone layout toggle (Android Chrome user agent, reloads), unread badge on the rail from a "(N)" title prefix. Panel views stay alive after first open, so each costs memory until the app closes. |
| Panel resize | done | | no | |
| Calendar/mail/feeds panels | missing | L | yes | Out of scope for now. |

## Start page

| Feature | Godri | Effort | Core | Notes |
|---|---|---|---|---|
| Speed dial with folders (groups) | done | | no | Groups as tabs; drop a tile on another to make a folder, drop on a folder to add; open it to use or take tiles out. A folder cannot hold a folder. |
| Widgets: clock, weather, stats | done | | no | |
| Background choice | partial | S | no | Textures only, no image upload. |
| Bookmarks/history list on the start page | done | | no | Two list widgets (6 rows each), toggled in settings. |

## Customisation

| Feature | Godri | Effort | Core | Notes |
|---|---|---|---|---|
| Light/dark/system theme, accent colour, density, UI zoom | done | | no | |
| Theme scheduler (time-based) | done | | no | Light/dark at set times, or at sunrise and sunset of a city (Settings > Aparência > "Seguir o sol"; the city name goes once to the Open-Meteo geocoder, only name and position are kept; NOAA formula, within a few minutes, up to about ten at high latitudes in winter; polar day or night falls back to the fixed times). |
| Full theme editor / theme sharing | missing | M | no | |
| Keyboard shortcut editor | done | | no | Per-action rebind, conflict check, reset. Chords and mouse bindings missing. |
| Mouse gestures | partial | | yes | Right-drag in Chromium tabs: left back, right forward, up new tab, down then right close tab. On by default, toggle in Settings > Motores. A script injected in each page tracks the drag; the context menu is suppressed only after a recognized gesture. Servo tabs have no gestures (no script injection). Not in iframes. Custom gestures and rocker gestures missing. |
| Settings breadth | partial | M | partly | General, appearance, tabs, panels, start page, search, engines, privacy, shortcuts. Downloads folder is there. Missing: languages, proxy, passwords, sync. |

## Page features

| Feature | Godri | Effort | Core | Notes |
|---|---|---|---|---|
| Ad and tracker blocker | partial | | yes | Off / trackers only / trackers and ads in Settings > Privacidade, per-site exceptions, shield with the blocked count in the address bar. Network rules (EasyList, EasyPrivacy through the `adblock` crate, downloaded on first enable and weekly, small bundled fallback) plus cosmetic filtering in Chromium tabs in ads mode (injected CSS at DOMContentLoaded and load, then again, at most every 1.5 s and 40 times per page, when a page observer sees added nodes or class and id changes). Chromium (`WebResourceRequested`) and Servo (`load_web_resource`, subresources only). Servo tabs hide elements once the head is parsed and at the end of load (main document only, no observer). In ads mode it also downloads uBlock filters and Quick fixes (uBlock Origin, GPL-3, runtime download only, credited in Settings and the README). Only those two lists may inject scriptlets, run by Godri's own code: `set-constant`, `abort-on-property-read` and `-write`, `abort-current-script`, `remove-attr`, `remove-class`, `no-setTimeout-if`, `no-window-open-if`, `addEventListener-defuser`; the other uBlock scriptlets (about half of the rules: `rmnt`, `no-fetch-if`, `rpnt`, `no-xhr-if` and more) are ignored, and `redirect` rules are dropped; agent tabs and web panels are not filtered. |
| Reader view | done | | yes | F9 or the toolbar button. Own extraction script (not Readability), Godri typography, A-/A+ and serif/sans. Chromium only; text drawn with `textContent`, https images only. |
| Capture (page/area screenshot) | partial | | yes | Toolbar button, Ctrl+Shift+S (page) and Ctrl+Shift+A (area), both in the palette and rebindable. Saved as PNG in `Pictures\Godri`. Chromium and Servo tabs (Servo: visible part only, no full page). Full-page capture (DevTools protocol, capped at 8000 x 16000 CSS px and 32M pixels) and copy to clipboard (visible or full page) in the capture menu and palette. Annotation missing. |
| Translate page | missing | L | yes | Own model or API; privacy decision. |
| Notes on pages | partial | S | no | Notes panel done, no page-linked highlights. |
| Page context menu | partial | | yes | Chromium tabs: open link in new tab / background / stack, copy link, save image (native entry kept), search selection, inspect, plus the native editing, back/forward/reload and print entries. Native spell-check suggestions are kept (matched by name; not seen on a real misspelled word yet). Servo tabs get a smaller menu (back, forward, reload, link, image and search-selection entries, editing, select all) drawn by Godri; the selection is read with a script and is always searched, never opened as an address. servo 0.8 has no inspector. |
| Find in page (Ctrl+F) | partial | S | yes | Find bar with counts, Enter/Shift+Enter, Esc. Chromium uses `window.find`; Servo has no find API, so its tabs run a text walker that wraps matches in `<mark>` (current match in orange, scrolled into view; matches that cross element boundaries are missed). Checked in the running app. |
| Print / save as PDF | partial | | yes | Ctrl+P (print dialog), menu and palette entries, "Salvar como PDF" to Downloads without overwriting. Chromium tabs only. Orientation, margins, backgrounds, paper size (A4, Carta, Ofício) and header and footer are settings. |
| Status bar | done | | no | Zoom, memory, clock, and the link under the mouse (`hoverUrl`: WebView2 `StatusBarText`, Servo `notify_status_text_changed`). Checked in the running app for Chromium only. |
| Context menus (tabs, groups) | done | | no | |
| Downloads | done | | yes | Folder setting with a native picker; Chromium asks Sim/Não (default Não) before saving a file that can run code. |
| Sync | missing | L | yes | Out of scope. |
| Mail client, calendar, feed reader | missing | L | yes | Out of scope. |

## Status log

Batch 1 (UI only, verified headless against the mock at 1400x880, no console errors): address dropdown recent rows and 30px rows, search nicknames, stacks by drop, Ctrl+Tab cycler, shortcut editor, theme scheduler, tab menu extras. Popups use the shared 300ms transform / 150ms opacity ease-out from the feel metrics.

Batch 2 (verified headless against the mock at 1400x880, no console errors; `cargo test` 115 passed): two-level and accordion stacks, typed-history ranking, custom engines and nicknames, find in page (core `find.rs`, Chromium only), tab bar bottom/right, start-page bookmark and history widgets. Skipped: page thumbnails (no capture API in the engine layer) and reader view (needs a DOM extract plus an internal reader page; own batch).

Batch 3 (core features; verified headless against the mock at 1400x880, no console errors; `cargo test` 165 passed): page capture (thumbnails, `screenshot`), reader view, tab audio and mute, named sessions. Servo find skipped: no API in servo 0.8.

Batch 4 (core and UI; `cargo test` 192 passed; checked in the running app over CDP): page and area capture, tiling, web panels, mouse gestures. Also fixed in this batch: shortcuts were dead while a Chromium page had the keyboard; the core now forwards Godri-owned combinations to the UI (`shortcut_keys.rs`). Only that fixed list is forwarded, so a user rebinding outside it still needs the UI focused.

Batch 5 (core and UI; `cargo test` 221 passed; UI checked headless against the mock): tiling polish (dividers, focus follows click, saved layouts), full-page and clipboard capture, web panel zoom, phone layout and unread badge, speed dial folders. Visual parity pass: hover has no transition, new tab 200ms, panel 128/64ms, popups 300/150ms, all already matched the numbers in the vivaldi-vs-godri table; nothing changed.

Batch 6 (core and UI; `cargo test` 271 passed): ad and tracker blocker for Chromium and Servo tabs with shield and settings, Chromium page context menu, print and save as PDF. Two review fixes: selected text is always searched, never read as an address; the PDF name reservation stops on real file errors and rejects every reserved Windows device name.

Batch 8 (core and UI; `cargo test` 299 passed): throttled page observer for cosmetic filtering, Servo menu search and close notice, spell-check entries kept, PDF paper size and header and footer, side tab bar rows grow and shrink like the top bar, popup shadow blur lowered to the measured value, theme schedule by sunrise and sunset. The address dropdown rows (30px, UI font) were already done in batch 4.

Batch 7 (core and UI; `cargo test` 294 passed): five low review items closed (curl `-q` and fixed working directory, one refresh at a time, reserved device names in download names, public-suffix check for exception hosts, DevTools disabled again on the next navigation; the window itself cannot be closed through the API), cosmetic filtering in Chromium tabs, a Servo page menu, PDF print settings, and a test that the main-frame URI comparison in the blocker cannot block the page's own load.

Batch 9 (core and UI; `cargo test` 330 passed; checked in the running app over CDP and the UI headless against the mock): cosmetic filtering in Servo tabs, scriptlets with Godri's own scripts, per-site page actions (zoom, images, JavaScript) with a menu, and a downloads folder setting with a native folder picker. In the real app: JavaScript off and images off applied on the first load of a local page, reset brought both back, a download landed in the chosen folder, and a UNC or `..` path in the settings was dropped by the core. Not checked in the real app: Servo hiding, scriptlets, and the folder picker dialog itself (no way to click it hidden). Zoom is now per site, a behaviour change.

Batch 10 (core and UI; `cargo test` 341 passed; checked in the running app over CDP): confirmation before saving a runnable file, correct back and forward state for both engines (buttons grey out), find in page for Servo, uBlock lists with scriptlets and three more scriptlets. In the real app: the four lists downloaded and the engine was ready, Servo find counted the matches, and `canBack` and `canForward` followed back and forward in Servo and Chromium. Not checked in the real app: the executable dialog (it blocks on a native box, no hidden way to click it), scriptlet effects on real sites, and Chromium find (unchanged path). The link under the mouse is sent as `hoverUrl`. The feel items (item 4) were left to the other writer who was changing `app/ui` css and js at the same time.

Batch 11 (core only; `cargo test` 367 passed): risky download list extended and stream names (`a.exe::$DATA`) judged by the file name, runaway regexes from lists refused, scriptlets `rmnt`, `rpnt`, `no-fetch-if` and `no-xhr-if` with tests in a headless Chrome page, Servo page capture (PNG, visible part), and three agent hardening items (download dialog without direction characters, engine loads the URL the check parsed). The `image` crate was added to `app/Cargo.toml` with only the `png` feature; the lock gained one dependency line and no new package. Servo capture was checked in the running app (a temporary hook wrote a PNG of example.com from an off-screen Servo window, then it was removed); the capture command itself was not clicked through the UI. Still open from the agent review: pipe server identity check in the CLI, token file ACL re-check, and permissions already granted to WebView2 pages.

## Next batch

1. Servo gestures (needs script injection in Servo) and Servo full-page capture.
2. Capture annotation (draw, text, blur) (M).
3. Redirect stand-ins for uBlock lists, then the dropped `redirect` rules can return; custom user filters.
4. Servo scripts off per site once Servo can turn JavaScript off per view.
5. Per-site permissions and cookies in the page actions menu.
6. The remaining feel items from `metrics.json` and `vivaldi-vs-godri` (see the table).
