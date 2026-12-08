/* Keyboard shortcuts: one lookup built from the action list plus the user's overrides (settings.shortcuts). */
(function (T) {
  "use strict";
  const A = () => T.actions;
  const ARROWS = { ArrowLeft: "←", ArrowRight: "→", ArrowUp: "↑", ArrowDown: "↓", " ": "Space" };
  let capturing = null;

  /* "Ctrl+Shift+T", "Alt+←", "F5": same spelling as the labels in the action list. */
  function combo(e) {
    if (["Control", "Shift", "Alt", "Meta"].includes(e.key)) return "";
    const key = ARROWS[e.key] || (e.key.length === 1 ? e.key.toUpperCase() : e.key);
    const letter = /^[A-Za-z]$/.test(e.key);
    const parts = [];
    if (e.ctrlKey || e.metaKey) parts.push("Ctrl");
    if (e.altKey) parts.push("Alt");
    if (e.shiftKey && (letter || e.key.length > 1)) parts.push("Shift"); // a shifted symbol is already its own key
    return parts.concat(key).join("+");
  }

  /* A binding needs a modifier or an F-key, otherwise it would steal normal typing. */
  const valid = (c) => /^(Ctrl|Alt)\+/.test(c) || /^(Shift\+)?F([1-9]|1[0-2])$/.test(c);

  function closeOverlays() {
    return T.cycler.close() || T.capture.close() || T.menus.close() || T.palette.close() || T.dialog.cancelCurrent() || T.findbar.close();
  }

  function onKey(e) {
    if (capturing) return;
    if (e.key === "Escape") { if (closeOverlays()) e.preventDefault(); return; }
    if (T.palette.isOpen() || T.dialog.isOpen()) return;
    const c = combo(e);
    if (/^Ctrl\+[1-9]$/.test(c)) { e.preventDefault(); return A().gotoIndex(Number(c.slice(5))); }
    const id = c && A().bindings().get(c);
    if (id) { e.preventDefault(); A().run(id); }
  }

  /* Settings editor: the next valid key press (or Escape/Backspace) is delivered to done(combo|null|""). */
  function capture(done) {
    cancelCapture();
    const handler = (e) => {
      e.preventDefault();
      e.stopImmediatePropagation();
      const c = combo(e);
      if (!c) return;
      if (e.key === "Escape") finish(null);
      else if (e.key === "Backspace" || e.key === "Delete") finish("");
      else finish(c);
    };
    const finish = (value) => { cancelCapture(); done(value); };
    capturing = handler;
    window.addEventListener("keydown", handler, true);
  }

  function cancelCapture() {
    if (!capturing) return;
    window.removeEventListener("keydown", capturing, true);
    capturing = null;
  }

  function init() { window.addEventListener("keydown", onKey, true); }

  /* The core forwards shortcuts pressed while a Chromium page had the keyboard. */
  function replay(info) {
    const e = new KeyboardEvent("keydown", { key: String(info.key), ctrlKey: !!info.ctrlKey, shiftKey: !!info.shiftKey, altKey: !!info.altKey, bubbles: true, cancelable: true });
    window.dispatchEvent(e);
  }

  T.shortcuts = { init, replay, combo, valid, capture, cancelCapture, isCapturing: () => !!capturing };
})((window.T = window.T || {}));
