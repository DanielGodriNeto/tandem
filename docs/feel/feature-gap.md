# Vivaldi desktop vs Godri: feature gap

Own code only. Features are listed from public product behaviour, not from Vivaldi source or assets.
Status: done / partial / missing. Effort: S (under a day), M (1-3 days), L (a week or more). Core = needs Rust changes.

## Tabs

| Feature | Godri | Effort | Core | Notes |
|---|---|---|---|---|
| Tab strip, pinned tabs, drag reorder | done | | no | |
| Tab stacks (group of tabs) | partial | S | no | Groups act as stacks, collapse by chip. Drop-onto-tab to create a stack is missing (batch 1). |
| Accordion / two-level stack bar | missing | M | no | Needs a second row under the strip with the stack's tabs. |
| Tab tiling (several pages side by side) | missing | L | yes | Needs multiple engine views in one content rect. |
| Hibernate tabs | done | | yes | Core `hibernate.rs`. |
| Tab cycler (Ctrl+Tab list with previews) | partial | M | no | Cycles in strip order only; MRU list overlay in batch 1 (no page thumbnails: needs core capture). |
| Tab hover preview | partial | S | yes | Title and URL card done; page thumbnail needs core capture. |
| Duplicate tab, close tabs to the right, close duplicates | missing | S | no | Batch 1. |
| Mute tab / audio indicator | missing | M | yes | Needs engine audio state. |
| Tab bar position (top/left) | done | | no | Bottom/right missing (S). |
| Workspaces | done | | yes | |
| Sessions (named, save/open) | missing | M | yes | Only restore-last. |
| Tab trash / reopen closed | done | | yes | |

## Address bar

| Feature | Godri | Effort | Core | Notes |
|---|---|---|---|---|
| Dropdown: open tabs, bookmarks, history, search row | done | | no | |
| Dropdown on empty focus (recent/typed) | missing | S | no | Batch 1. |
| Search engine suggestions (remote) | missing | M | no | Needs network from UI or core; privacy decision. |
| Search engine nicknames (`g foo`, `d foo`) | missing | S | no | Batch 1. |
| Quick commands (F2) | done | | no | Palette: tabs, actions, settings, bookmarks, history. |
| Open in new tab (Alt+Enter) | done | | no | |
| Security badge, zoom pill, engine badge | done | | no | |
| Page actions menu (per-site settings) | missing | M | yes | |

## Panels

| Feature | Godri | Effort | Core | Notes |
|---|---|---|---|---|
| Bookmarks, history, downloads, notes, reading list, window | done | | partly | Folders in bookmarks panel done. |
| Web panels (site in the side panel) | missing | L | yes | Needs an engine view in the panel rect. |
| Panel resize | done | | no | |
| Calendar/mail/feeds panels | missing | L | yes | Out of scope for now. |

## Start page

| Feature | Godri | Effort | Core | Notes |
|---|---|---|---|---|
| Speed dial with folders (groups) | done | | no | |
| Widgets: clock, weather, stats | done | | no | |
| Background choice | partial | S | no | Textures only, no image upload. |
| Bookmarks/history list on the start page | missing | S | no | |

## Customisation

| Feature | Godri | Effort | Core | Notes |
|---|---|---|---|---|
| Light/dark/system theme, accent colour, density, UI zoom | done | | no | |
| Theme scheduler (time-based) | missing | S | no | Batch 1. |
| Full theme editor / theme sharing | missing | M | no | |
| Keyboard shortcut editor | missing | M | no | Read-only list today. Batch 1. |
| Mouse gestures | missing | L | yes | Needs gesture capture over the engine view. |
| Settings breadth | partial | M | partly | General, appearance, tabs, panels, start page, search, engines, privacy, shortcuts. Missing: downloads dir, languages, per-site, proxy, passwords, sync. |

## Page features

| Feature | Godri | Effort | Core | Notes |
|---|---|---|---|---|
| Ad and tracker blocker | missing | L | yes | Needs request interception in both engines. |
| Reader view | missing | L | yes | Needs DOM access. |
| Capture (page/area screenshot) | missing | M | yes | |
| Translate page | missing | L | yes | Own model or API; privacy decision. |
| Notes on pages | partial | S | no | Notes panel done, no page-linked highlights. |
| Page context menu | missing | M | yes | Native menu from the engine. |
| Find in page (Ctrl+F) | missing | M | yes | Engine find API. |
| Print / save as PDF | missing | M | yes | |
| Status bar | done | | no | Zoom, memory, clock. |
| Context menus (tabs, groups) | done | | no | |
| Downloads | done | | yes | |
| Sync | missing | L | yes | Out of scope. |
| Mail client, calendar, feed reader | missing | L | yes | Out of scope. |

## Plan

Batch 1 (UI only): address dropdown rows and focus-recent, search nicknames, tab stacks by drop, Ctrl+Tab cycler, shortcut editor, theme scheduler, tab menu extras.

## Status log

See the end of this file for what each batch changed.
