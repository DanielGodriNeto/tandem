# Tandem — UI ↔ core contract (v2)

The browser chrome is an HTML app (`app/ui/`) running in a WebView2 layer that
covers the whole window. Page content (Servo or Chromium views) is drawn ABOVE it,
inside the rectangle the UI reports with `layout`. Anything the UI draws inside
that rectangle is hidden while a web tab is active. Internal pages
(`tandem://start`, `tandem://settings`) have no engine: the core hides every
engine view and the UI draws the page in that rectangle.

UI files are served by the core from the custom protocol `tandem://ui/<path>`
(on Windows WebView2 exposes it as `http://tandem.localhost/<path>`; use only
relative paths inside the UI). `index.html` must also work opened directly from
disk with no `window.ipc`: then it runs on built-in mock state (for design QA).

## UI → core

`window.ipc.postMessage(JSON.stringify({cmd, ...}))`. Unknown commands are ignored.

| cmd | fields | effect |
|---|---|---|
| `ready` | | core replies with a full `onState` |
| `layout` | `x, y, width, height` (CSS px, relative to window) | content rect for engine views |
| `navigate` | `text` | URL or search text, active tab |
| `new_tab` | `url?` | default `tandem://start` |
| `select` | `id` | |
| `close` | `id` | |
| `reopen_closed` | | last closed tab |
| `move_tab` | `id, index` | reorder |
| `pin` | `id, pinned` | |
| `set_group` | `id, group` (string or null) | user feedback for the grouping model |
| `set_workspace` | `id, workspace` | |
| `swap` | | active tab to the other engine |
| `back` / `forward` / `reload` / `stop` | | active tab |
| `zoom` | `level` (0.25–5.0) | active tab |
| `find` | `text, backwards?, clear?` | find in page, active tab. Chromium only: other engines get a toast. `clear` drops the selection |
| `reader` | `on?` | reader view of the active tab; `on` omitted toggles. Chromium only with a page open: others get a toast. Asks the page for its article (validated in `reader.rs`), then pushes `onReader` |
| `mute` | `id, muted` | mute or unmute the sound of tab `id`. Chromium tabs with an engine only: others get a toast. The state is read back from the page, so the next snapshot shows `muted` |
| `session_save` | `name, workspace?` | saves the open tabs (or only those of `workspace`) as a named session in `sessions.json`. Same name (ignoring case) replaces. Only http, https and tandem URLs are kept; at most 300 tabs per session and 50 sessions. Agent tabs are never saved. Toast with the result |
| `session_open` | `id` | adds the saved tabs after the open ones (hibernated, the saved active tab is shown); recreates its workspaces. Nothing is closed |
| `session_delete` | `id` | removes a saved session; open tabs do not change |
| `hibernate` | `id` | unload engine now, keep tab |
| `agent_resume` | `id` | the human hands an agent tab back ("Devolver para a IA") |
| `agent_stop` | | "Parar IA": revoke the agent until restart, rotate the token |
| `settings_set` | `settings` (full object) | persisted to `%APPDATA%\Tandem\settings.json` |
| `bookmark_add` | `url, title, folder?` | |
| `bookmark_remove` | `id` | |
| `note_save` | `id?, text, url?` | |
| `note_remove` | `id` | |
| `reading_add` | `url, title` | |
| `reading_remove` | `id` | |
| `history_clear` | | |
| `history_remove` | `id` | |
| `download_open` | `id` | open the file's folder |
| `group_rename` | `from, to` | |

## core → UI

- `window.tandem.onState(state)` — full snapshot, sent after every change.
- `window.tandem.onToast(text)` — short user message.
- `window.tandem.onThumb(id, dataUrl)` — page picture (JPEG data URL, full size) of the active Chromium tab, sent about a second after a page finishes loading or a tab is shown (at most every 4 s per tab). The UI shrinks it, keeps at most 40 in memory and never saves them.
- `window.tandem.onFind({n, ok})` — answer to `find`: `n` matches in the page text, `ok` true when one was selected.
- `window.tandem.onReader(id, article)` — article for the reader view of tab `id`: `{title, byline, site, lang, minutes, blocks}`, blocks being `{t:"h2"|"h3"|"p"|"li"|"quote"|"pre", x}` or `{t:"img", src, alt}` (https only). Without an article the core sends a toast and no `onReader`. The UI draws it with `textContent` only.

```jsonc
{
  "tabs": [{
    "id": 1, "url": "https://…", "title": "…",
    "engine": "servo" | "chromium" | "internal",
    "active": true, "pinned": false, "hibernated": false, "loading": false,
    "group": "Trabalho" | null,          // null = ungrouped
    "groupSuggested": true,             // set by the model, not by the user
    "workspace": "Geral",
    "zoom": 1.0,
    "reader": false,                    // showing the article, see onReader
    "audible": false,                   // the page makes sound (true even when muted)
    "muted": false,
    "agent": false,                     // true for tabs in workspace "Agentes"
    "agentWaiting": null | "reason"     // set while the agent waits for the human
  }],
  "closedCount": 2,
  "workspaces": ["Geral", "Trabalho"],
  "groups": [{ "name": "Trabalho", "color": "#4fa3a5" }],
  "bookmarks": [{ "id": 1, "url": "", "title": "", "folder": "Favoritos" }],
  "history": [{ "id": 1, "url": "", "title": "", "time": 1765100000 }],   // newest first, max 300
  "notes": [{ "id": 1, "text": "", "url": null, "time": 0 }],
  "reading": [{ "id": 1, "url": "", "title": "", "time": 0 }],
  "sessions": [{ "id": 1, "name": "Pesquisa", "time": 1765100000, "tabs": 6, "workspaces": ["Geral"] }],   // named sessions, newest first
  "downloads": [{ "id": 1, "url": "", "file": "C:\\…\\x.zip", "state": "running" | "done" | "failed" }],
  "memory": { "appMB": 480, "liveTabs": 3, "hibernatedTabs": 2 },
  "agent": { "enabled": true, "active": true },   // enabled: pipe is up; active: not revoked
  "settings": { /* see below */ }
}
```

## Settings (UI owns defaults; core reads the fields it needs)

```jsonc
{
  "theme": "dark" | "light" | "system",
  "accent": "#e8743b",
  "density": "compact" | "comfortable",
  "tabPosition": "top" | "left",
  "panelSide": "left" | "right",
  "showStatusBar": true,
  "searchEngine": "duckduckgo" | "google" | "bing" | "brave" | "startpage",
  "enginePolicy": "auto" | "servo" | "chromium",
  "hibernateMinutes": 15,            // 0 = never
  "autoGroup": true,
  "restoreSession": true,
  "startPage": {
    "speedDial": [{ "title": "YouTube", "url": "https://youtube.com" }],
    "showClock": true, "showWeather": true, "showStats": true,
    "city": "", "background": "default"
  }
}
```
