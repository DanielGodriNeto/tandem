# Security review: batch 4 (content-view IPC)

Method: read-only code review. No exploit was run. Everything below is read from source.

## What a page can send

Every Chromium view (normal tab, agent tab, web panel) gets the handler from
`with_gestures` (app/src/chromium_engine.rs:54-66, called at :99). Servo views get nothing.
The handler accepts one thing: a string `tg:<nonce>:<strokes>` with strokes in
{L, R, U, DR} (app/src/gesture.rs:35-47). Anything else is dropped.
It produces `UserEvent::Gesture` -> `Browser::page_gesture` (app/src/main.rs:239-251):

- L / R: `UiCommand::Back` / `Forward` on the ACTIVE tab
- U: `UiCommand::NewTab { url: None }` (start page)
- DR: `UiCommand::Close { id: active }` (closes the ACTIVE tab)

A page cannot reach `UiCommand::parse` (that is only the UI webview handler, main.rs:161),
nor agent mode, capture, panels, sessions, settings, or file writes. Shortcut forwarding
(shortcut_keys.rs, webview2_ext.rs:98) is native: AcceleratorKeyPressed plus GetKeyState.
A page cannot forge it. Capture is only reachable from the UI webview; the save path is fixed
to `%USERPROFILE%\Pictures\Godri\Godri <stamp>.png` with create_new (capture.rs:130-160);
bytes must be a PNG. Web panels only accept http/https URLs (webpanels.rs:74).

## Findings

### F1 (medium): the nonce does not protect anything; a page can fire gestures at will

app/src/gesture.rs:75-78. The injected script never checks `e.isTrusted`.
The nonce lives in a closure the page cannot read, but the page does not need it.
The script itself posts the nonce when it sees mouse events, and the page can dispatch them:

```js
const o={bubbles:true,clientX:0,clientY:0,button:2};
window.dispatchEvent(new MouseEvent('mousedown',{...o}));
window.dispatchEvent(new MouseEvent('mousemove',{...o,buttons:2,clientX:100}));
window.dispatchEvent(new MouseEvent('mouseup',{...o}));   // -> posts tg:<nonce>:R
```
(`DR` and `U` the same way.) No user action needed. The nonce only blocks cross-origin
iframes and a page calling `chrome.webview.postMessage` directly.

Impact:
- Any page, including one in a background tab, hidden tab or the web panel, closes the user's
  active tab (DR), opens tabs in a loop (U, tab/WebView2 exhaustion), or navigates the
  active tab back/forward. The target is the active tab, not the sender (main.rs:244, :249).
- Tab closing is recoverable only via ReopenClosed; the unsaved page state is lost.

### F2 (medium): "Agent tabs get none" is false; agent tabs and panels have the handler

chromium_engine.rs:99 passes `gestures && !for_agent` as `enabled`, but `with_gestures`
still injects the script and installs the ipc handler for agent tabs. `enabled=false` only
sets `window.__tgOn=false` (gesture.rs:58, :75), a plain writable global. The page sets
`window.__tgOn=true` and uses the F1 trick. The handler does not know `for_agent`.
Same bypass for the user setting "gestures off": `set_gestures(false)` (chromium_engine.rs:225)
just writes `window.__tgOn=false`, which the page overrides.
Web panels (tabs.rs:375, for_agent=false, gestures from settings) get the handler too.

Impact: a hostile page opened by the AI agent can close or navigate the human's active tab,
and open tabs, with no agent permission involved. Breaks the earlier "web pages reach no IPC"
guarantee in docs/SECURITY-REVIEW-AGENT.md. It does not escalate to agent commands or the UI API.

## Minimal fix

1. gesture.rs script: ignore untrusted events: `if(!e.isTrusted)return;` in the mousedown,
   mousemove and mouseup listeners (cheap, closes the synthetic-event route).
2. Do not install the ipc handler or script when the view is for an agent or the gesture
   setting is off: in `with_gestures`, return `builder` unchanged if `!enabled` (and
   rebuild the view or keep a Rust-side flag for the toggle: the handler should
   check an `Rc<Cell<bool>>` set by `set_gestures`, not a page-writable global).
3. Bind the message to its sender: send the gesture only when the view is the active tab's
   view (pass the tab id or compare engine), so background tabs and panels cannot act.
4. Rate-limit NewTab from gestures (e.g. one per 500 ms).

## Verified fine

- Nonce quality: RandomState keys are OS random per process; unguessable (gesture.rs:50).
- Subframes: script returns when `window.top!==window`, so iframes hold no nonce.
- Capture trigger and destination, tiling (tile.rs:12-30, ids come from UI only), web panel
  URL scheme, shortcut forwarding: no page-reachable path found.

## Not verified / out of scope

- Not run: no PoC executed, no WebView2 available in this review.
- Assumed wry's `window.ipc` cannot be replaced by the page; irrelevant to F1.
- Agent screenshot (agent/exec.rs:172, capture.rs:33-62) accepts any absolute .png path and
  `force` truncates an existing file. Not page-reachable but outside Pictures\Godri; check that
  `force` needs human approval (not reviewed in depth).

## Correções

F1 e F2 corrigidos (app/src/gesture.rs, chromium_engine.rs, tabs.rs, factory.rs, main.rs).

- **isTrusted:** o script injetado ignora mousedown, mousemove e mouseup com `!e.isTrusted`.
  Eventos sintéticos da página não geram mais gesto.
- **Remetente:** cada view Chromium tem um id de processo (`gesture::new_view_id`). A mensagem
  chega ao núcleo como `UserEvent::Gesture(view_id, gesture)`. `Gate::admit` só aceita o gesto
  se o id é o da view da aba ativa (`Tabs::active_view_id`). Abas em segundo plano e painéis
  são descartados.
- **Limite:** `NewTab` por gesto no máximo uma vez a cada 500 ms (2 por segundo).
- **Agente e painel:** `ViewRole { Tab, Agent, Panel }`. Só `Tab` recebe script e handler IPC
  (`with_gestures` devolve o builder intacto nos outros casos).
- **Configuração desligada:** o estado vive em Rust (`EngineFactory.gestures`, lido por
  `Tabs::gestures_on` a cada mensagem). O global `window.__tgOn` e `Engine::set_gestures`
  foram removidos. A mudança vale na hora para abas já abertas, sem recriar a view.
- **Screenshot do agente (exec.rs):** um arquivo existente nunca é substituído em silêncio.
  `force` agora abre uma caixa de confirmação do usuário (`winsec::confirm`, "Não" é o padrão);
  se negar, a resposta é `overwrite_denied`.

Testes (gesture.rs): script contém a checagem `isTrusted` nos três eventos, remetente não ativo
descartado, configuração desligada descarta, agente e painel sem handler, limite de NewTab.
Não executado: WebView2 real (sem PoC); a verificação é por testes unitários.
