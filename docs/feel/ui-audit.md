# UI robustness and accessibility audit

Scope: `app/ui/` (simulated mode, `js/mock.js`), served on port 8776.
Method: headless Chrome (Playwright) on the mock at 900x600, plus static reading of the CSS and JS. Contrast ratios computed from `css/tokens.css` (WCAG 2.x). Nothing was edited in code.

## Executed checks

| Scenario | Result |
|---|---|
| Default, 900x600, 11 tabs | Fits. Tab strip scrolls (scroll width 703 > 635). New-tab and all-tabs buttons end at x=896. No console errors except one 404 on load (not identified; likely favicon). |
| Title and URL of 300 chars | **Breaks.** `#tabbar`, `#toolbar` and `#statusbar` grow to 2710 px in a 900 px window. `body` has `overflow:hidden`, so the right side of the whole UI is cut off. |
| 200 tabs (`T.mock.flood(200)`) | Works without errors but gives 211 Tab stops in the tab strip (one per tab). Tab strip scroll width 11747 px. |
| 200% UI zoom (`--ui-zoom: 2`), 900x600 | **Breaks.** "Nova aba" ends at x=1141 and "Todas as abas" at x=1221, outside the 900 px window. |
| 0 tabs | Not verified. The close test left 6 pinned or animating tabs. Static reading only (see below). |
| RTL and emoji titles | Not verified in the browser. The mock derives tab titles from the host, so the title could not be injected. Static findings below. |
| Keyboard focus | Focus ring present (`base.css:10`, solid 2 px). Tab order checked. See finding 2. |
| Icon-only buttons without a name | None found in the default state (`button` with no text, `aria-label` or `title`). |
| Contrast | Computed, see finding 4. |

## Findings

Severity: **High** = breaks a view or blocks a keyboard user. **Medium** = wrong or hard to read, workaround exists. **Low** = convention or polish.

### 1. High: tab strip and window overflow (300-char title, 200% zoom)
- `app/ui/js/tabs.js:316-325` (`renderTop`): the strip sits in `.tabs-wrap` and `.tabs-scroll`, but the tab bar itself has no width limit. With a long title the `tabs-wrap` reached 2147 px and the bar 2710 px. The cause was not isolated. The 300-char title is clipped correctly (`tabs.css:21`, tab width 174 px). The growing element was the strip, with a group-suggestion stack (`tabs.css:66`, `tabs.css:98`) inside it.
- At 200% zoom, the fixed rem widths (`tabs.css:1`, `tabs.css:7-8`, `tabs.css:10`, `tabs.js:262` `.ws-btn` max 11rem) add up to more than 900 CSS px. The two end buttons go off-screen.
- Fix: `.tabs-wrap{min-width:0;overflow:hidden}`; give `#tabbar` `min-width:0`; move "Nova aba" and "Todas as abas" to a fixed slot that is never pushed out (or into the overflow menu when the width is under ~1000 px at the current zoom). Use `html{overflow:hidden}` only as a last resort. Re-test both cases.

### 2. High: keyboard navigation in the tab strip
- `app/ui/js/tabs.js:39`: each tab is `role="tab" tabindex="0"`, so every tab is a Tab stop (211 stops for 211 tabs). There is no roving `tabindex` and no arrow-key movement. Also no `role="tablist"` parent.
- `app/ui/js/tabs.js:46`: the close button is `tabindex="-1"`, so a keyboard user cannot reach it. Closing a non-active tab by keyboard is not possible. Ctrl+W closes only the active tab (`app/ui/js/actions.js:159`).
- `app/ui/js/tabs.js:39-46`: `role="tab"` contains `<button>` children (sound, suggestion, close). That is nested interactive content, which ARIA does not allow.
- Fix: one tab stop for the strip, arrow keys (Left/Right, Home/End) move focus, Delete closes the focused tab, and the close and sound buttons are reachable through a menu or a separate control outside the tab element. Keep `aria-label` for the tab name only.

### 3. Medium: contrast failures (computed, WCAG 4.5:1 for text, 3:1 for non-text)
| Where | Pair | Dark | Light |
|---|---|---|---|
| `tabs.css:26` `.tab.hib` (opacity .55) | text-2 on bg0 | 3.37 FAIL | 2.44 FAIL |
| `toolbar.css:49` `.shield.off` (opacity .7) | text-3 on bg1 | 3.43 FAIL | 2.91 FAIL |
| `tabs.css:102` `.ai-badge` (9 px text) | #fff on `--agent` #d9669e | 3.31 FAIL | 3.31 FAIL |
| `tabs.css:20` `.tab.active::before` (non-text, 2 px) | accent on bg0 | 6.36 ok | 2.27 FAIL |
| `tabs.css:41-42` `.tab .snd.off` (muted) on its hover background bg4 | text-3 on bg4 | 4.20 FAIL | 4.16 FAIL |

- Fix: `.tab.hib{opacity:.55}` changes the text colour, not the whole tab. Use `color: var(--text-3)` on the text and keep the dot's opacity. Use a darker `--agent` tone or a dark label on it, and 10 px minimum. For the light accent line, use `--accent-fg` (6.06) in light mode. For `.shield.off`, use `--text-2`, not opacity.
- Passing pairs (for reference): text, text-2 and text-3 on the main surfaces in both themes; accent-ink on accent; group chip text on all seven group colours (5.55 to 8.32); letter tile text on all seven tile colours (9.1 to 11.7).

### 4. Medium: emoji and RTL titles
- `app/ui/js/util.js:72` `letter()`: takes `[0]`, the first UTF-16 code unit. For a title starting with an emoji (e.g. "😀 notícia") this is a lone surrogate and renders as a broken glyph. Fix: take the first code point (`Array.from(text)[0]`).
- `app/ui/css/tabs.css:21` `.tab .tt`, `app/ui/js/tabs.js:41`, `app/ui/css/toolbar.css:30` `.sg .sg-t`: no `dir="auto"` or `unicode-bidi: plaintext`. An Arabic or Hebrew title in an LTR UI puts the ellipsis on the wrong side and can reorder punctuation. Fix: add `dir="auto"` to these spans.

### 5. Medium: long suggestion rows
- `app/ui/css/toolbar.css:28` `.sg` has a fixed height (1.875rem). `toolbar.css:30` `.sg .sg-t` has no `overflow:hidden`, `text-overflow:ellipsis` or `white-space:nowrap`. A 300-char title therefore wraps and overlaps the next row. Not run in the browser; read from the CSS. Fix: add the `.ellipsis` rule (`base.css:89`) to `.sg-t`.

### 6. Low: focus styling
- `app/ui/css/base.css:9` removes all outlines (`:focus{outline:none}`). Focus is restored only by `:focus-visible` (`base.css:10`), which works on tabs and buttons (checked). Fields use only a border colour change (`base.css:48`, `accent-line` at 55% alpha), which is weak. Fix: give `.field:focus-visible` the same 2 px outline as `base.css:10`.
- `app/ui/css/tabs.css:31-32`: the close button shows on `:focus-within`. This is fine, but it is invisible to a keyboard user who has not focused the tab first. Resolved by finding 2.

### 7. Low: labels and conventions
- `app/ui/js/tabs.js:370` uses a search icon with the label "Todas as abas" (all tabs). Tabs.js:323 uses a chevron for the same label. Keep one icon and one label.
- `app/ui/css/tabs.css:16`: `font-family:"Segoe UI"` is hard-coded, not `var(--font-ui)`.
- `app/ui/js/util.js:70`: tile colours are hard-coded hex, not tokens (the mock says "never hard-code colours").
- `app/ui/js/tabs.js:262` `.ws-btn` has `title` but no `aria-label` (the visible name covers it; acceptable).

### 8. Not verified: empty states
- 0 tabs: the strip shows only the buttons. Not confirmed in the browser (the close test left 6 tabs). Static: no empty message in the tab strip; the vertical tab list has none either (`tabs.js:366-373`). Suggest a short "Nenhuma aba" text in the strip and in `#vtabs`.
- 0 bookmarks: present (`app/ui/js/panels.js:72` "Sem favoritos" with a hint). Palette: present (`palette.js:44`).

## Passed
- 900x600 at 100%: the bar, toolbar and status bar fit with 11 tabs.
- Icon-only buttons in the default state all have an `aria-label` (`tabs.js:308`, `:318`, `:320`, `:323`; `addressbar.js:20-21`).
- No `innerHTML` with untrusted data in the UI (only `icons.js:67`, which uses a fixed SVG path).
- Focus ring is visible in both themes (`base.css:10`).

## Not covered
- Screen reader output (NVDA, Narrator) was not run.
- Light theme in the browser was not screenshot-checked; ratios are computed.
- `mockup.html` (the design file at the repo root) was not compared with the UI. The "mock" in this audit is the simulated mode in `app/ui/js/mock.js`.
- Real Servo or Chromium content views are out of scope (the mock has no engine).
