# Vivaldi vs Godri: feel measurements

Numbers measured over CDP on a separate Vivaldi instance (fresh profile, default dark theme) and on app/ui served headless at 1400x880 with the mock core. Nothing from Vivaldi was copied. Raw data: `metrics.json`. Frames are kept outside the repo (over 15 MB).

Caveats:
- Vivaldi's UI reports `prefers-reduced-motion: true` in this setup. Motion was measured with `no-preference` emulated.
- Godri latency is optimistic: headless Chrome, DSF 1, instant mock core. Vivaldi pays browser-process IPC.
- Not measured: light theme (either UI), native menu, native title tooltips, start-page speed dial DOM, tooltip delay in Godri (native).

## Diff table (ordered by impact on feel)

| # | Element | Property | Vivaldi | Godri | Change to make |
|---|---|---|---|---|---|
| 1 | Address bar | focus on click | Focuses; field 30px high, radius 8 | Click does not focus: `.omni input{display:none}` but `addressbar.js` calls `focus()` on it (toolbar.css 15-17) | Bug. Make the input visible/focusable on click. Highest impact. |
| 2 | New tab | enter animation | Tab width grows 0 to 180px over about 200ms (ease-out shape: 33 to 180, 50% at ~85ms, 95% at ~145ms); DOM added about 60ms after input | Appears instantly at final width 120px (8 to 15ms) | Animate new tab `width`/`flex-basis` 0 to full, 200ms, ease-out. |
| 3 | Hover transitions | duration | Tab hover bg 0.4 to 0.7 alpha applied within one frame (no transition) | Every hover/active: 140ms `cubic-bezier(.2,.7,.2,1)` on bg and color (tabs, ibtn, rail-btn, omni) | Set `--dur` hover to 0ms for tabs, toolbar buttons and rail buttons (keep 140ms only for focus rings). Feels snappier. |
| 4 | Tab switch | active change | Instant colour swap (frame at 12ms); input to first changed frame 22-33ms, median 27ms | 140ms colour fade on bg/color/close-button opacity; median first frame 13ms (headless) | Drop the 140ms fade on `.tab`, `.tab .x`. Active tab swap must be one frame. |
| 5 | Side panel | open/close | `width` transition: open 128ms, close 64ms, ease-out | Opens instantly (no panel animation, only rail-btn colour 140ms) | Animate panel width 128ms open / 64ms close, `ease-out`. |
| 6 | Tab strip height | chrome heights | tabbar 42, tab 30 (y 6), address bar 40, status bar 34.7 | tabbar 38, tab 32, toolbar 44, status 26 | Tabbar 42, tab 30 with 6px top offset, toolbar 40, status 34 (or 28 buttons + 3px pad). |
| 7 | Tab type | size | 12px, weight 400, "Segoe UI" | 13px, "Segoe UI Variable Text" | Tab title 12px. UI text elsewhere 13px matches. Footer/status 11.5px matches in both. |
| 8 | Tab shape | width/radius | Width 177-180px (grows to 180 max), radius 8px on all top and bottom-left, active has `0 1px 2px rgba(0,0,0,.2)`; pinned 30x30 | Width 120px, radius 8, no shadow | Tab base width 180 (min about 33), add the 1px 2px shadow on active. Pinned 30x30. |
| 9 | Popups/menus | open | Popup transform 300ms + opacity 150ms | `pop` keyframe 140ms linear, `.menu` radius 8, shadow `0 12px 32px /.5` | Use 150ms opacity + short transform, ease-out; reduce shadow blur. Low priority. |
| 10 | Address dropdown | structure | OmniDropdown, 30px rows, flat | `.sugg` rows 32px, radius 5, 10.5px uppercase group headers, mono URLs 11.5px | Rows 30px, URLs in the UI font not mono. |
| 11 | Tab hover card | preview | Custom card appears about 204ms after hover | Native `title` tooltip | Add custom hover card with about 200ms delay. |
| 12 | Toolbar buttons | hit size | 34x34, radius 8, gap 0, icon 28 box | 28x28, radius 5 | 34x34 with radius 8 (matches tab radius). |
| 13 | Rail | width | 40px, buttons 34x34 | 44px, buttons 34x34 | Rail 40px. |
| 14 | Url field | colours | Inset darker than bar: `#232223` on `#444348` | `#120f0c` on `#1a1612` | Keep Godri palette, but keep the same contrast direction (field darker than bar). Already done. |
| 15 | Palette | dark | Bg `#363536`, bgIntense `#232223`, border `#232223`, fg `#d3d9e3`, accent `#cfcfcf`, highlight `#7aa0ff`; theme vars `radius 8, radiusHalf 4, radiusRounded 2, pageMargin 6, densityGap 3` | Warm brown bg0 `#120f0c` to bg4 `#362e24`, accent `#e8743b`, text `#ece4d8` | Colour is identity, not feel. Keep. Only adopt `pageMargin 6px` rhythm. |

## Raw motion summary (CSS transitions found)

Vivaldi: panel `width` 128ms open, 64ms close, ease-out, delay 0. New-tab width curve 33 to 180px, finishes about 190ms after DOM add. Other interactions produced no CSS transition events (instant or JS-driven).

Godri: all hover/focus/active transitions are 140ms `cubic-bezier(0.2, 0.7, 0.2, 1)`, delay 0: background-color, color, opacity (close button), border colours (omni focus). `pop` 140ms linear on `.menu`.

## Latency (input to first changed frame, ms, median)

| Interaction | Vivaldi | Godri (optimistic) |
|---|---|---|
| Tab switch, DOM class change | 17 | 8 |
| Tab switch, first painted frame | 27 | 13 |
| New tab, DOM added | 52 | 8 |
| New tab, first visible width | about 73 | 8 to 15 (instant, full width) |
| New tab, full width | about 270 | 8 to 15 |

Read: Godri is already faster than Vivaldi on latency. The feel gap is the 140ms fades (too slow on state swaps), the missing grow animations, and the chrome sizes.

## Aplicado

Applied to `app/ui` in three commits (address bar fix, sizes/type, motion). Measured headless at 1400x880 against the mock core. The `review-animations` skill could not be loaded (it is user-invoked only), so the motion rules above were applied by hand.

| # | Item | Before | After |
|---|---|---|---|
| 1 | Click on address bar | no focus (`display:none` input) | input focused, typing and Enter navigate (`example.org` opened in the mock) |
| 2 | Tab bar / tab height | 38 / 32 | 42 / 30 (`--tabbar-h`, `--tab-h`) |
| 2 | Tab width | 120 base | 180 max, shrinks when crowded (min 56) |
| 2 | Pinned tab | about 36x32 | 30x30 |
| 2 | Toolbar / address field | 44 / 32 | 40 / 30 |
| 2 | Status bar | 26 | 34 |
| 2 | Toolbar and rail buttons | 28 and 34, radius 5 | 34x34, radius 8 |
| 2 | Rail width | 44 | 40 |
| 2 | Tab text | 13px Segoe UI Variable | 12px Segoe UI |
| 2 | Active tab shadow | none | `0 1px 2px rgba(0,0,0,.2)` (`--tab-shadow`) |
| 3 | Hover/active transitions | 140ms on bg, color, opacity | 0s (tabs, close button, ibtn, rail, omni, ws button, btn, gchip) |
| 3 | New tab | instant | width 0 to full, 200ms ease-out (35 to 107px in this crowded strip; 180 when uncrowded) |
| 3 | Close tab | instant | shrinks 200ms ease-out, then the close is sent |
| 3 | Side panel | instant | width 128ms open, 64ms close, ease-out |
| 3 | Menus, dialogs, palette | `pop` 140 to 200ms | transform 300ms + opacity 150ms, ease-out |
| 3 | Tab tooltip | native `title` | custom hover card, shown 223ms after hover (200ms delay); switching between tabs is immediate |
| 3 | Reduced motion | global CSS rule | same rule, plus the JS animations (tab, panel) are skipped; verified no animations run |

Console: no errors, only a 404 for a missing static resource served by `http.server`.

Status (2026-12-09): tab grow and close timing now read `--dur-slow` and `--ease-out` from tokens.css (commit 11c5c00, `app/ui/tests/motion.html`). Not started: panel open/close/resize timing (`panels.js`), menu open (`menus.js`), hover card pop (`hovercard.js`). Still measured with the CSS `pop` token, not the Web Animations API.

Remaining gaps: tab strip with groups still shrinks tabs below 180 at 1400px in the mock. Done since: popup shadow blur lowered (`--shadow-pop` 16px), `.sugg` rows were already 30px with UI-font URLs, the side tab bar rows grow and shrink in height over 200ms; hover card not verified inside the real webview host (`holdWhile` hides the web view if the card overlaps it).
