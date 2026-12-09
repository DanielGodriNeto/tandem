/* Keyboard shortcuts: one lookup built from the action list plus the user's overrides (settings.shortcuts). */
(function (T) {
  "use strict";
  const A = () => T.actions;
  const ARROWS = { ArrowLeft: "←", ArrowRight: "→", ArrowUp: "↑", ArrowDown: "↓", " ": "Space" };
  const CHORD_MS = 1500;
  const defaultClock = { set: (fn, ms) => setTimeout(fn, ms), clear: (id) => clearTimeout(id) };
  let capturing = null;
  let pending = null; // { first: "Ctrl+K", timer } while a chord waits for its second key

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

  /* A chord is two steps joined by one space, e.g. "Ctrl+K Ctrl+B". */
  const chordFirsts = (map) => new Set([...map.keys()].filter((k) => k.includes(" ")).map((k) => k.split(" ")[0]));

  /* The id that already owns this binding, or null. Catches a single key that equals a chord's first step, and the reverse. */
  function conflictOf(c, map) {
    const [first, second] = c.split(" ");
    if (second === undefined) {
      if (map.has(c)) return map.get(c);
      for (const [k, id] of map) if (k.startsWith(c + " ")) return id;
      return null;
    }
    return map.get(first) || map.get(c) || null;
  }

  function closeOverlays() {
    return T.cycler.close() || T.capture.close() || T.menus.closeLevel() || T.palette.close() || T.dialog.cancelCurrent() || T.findbar.close();
  }

  function endChord(clock = defaultClock) {
    if (!pending) return;
    clock.clear(pending.timer);
    pending = null;
  }

  /* Waits CHORD_MS for the second step and shows a hint while it waits. */
  function startChord(first, clock = defaultClock) {
    endChord(clock);
    const timer = clock.set(() => { pending = null; }, CHORD_MS);
    pending = { first, timer };
    T.toast.show(first + " … aguardando a segunda tecla");
  }

  function runKey(map, key, e) {
    const id = map.get(key);
    if (!id) return false;
    e.preventDefault();
    A().run(id);
    return true;
  }

  function onKey(e) {
    if (capturing) return;
    if (e.key === "Escape") { endChord(); if (closeOverlays()) e.preventDefault(); return; }
    if (T.palette.isOpen() || T.dialog.isOpen()) return;
    const c = combo(e);
    if (!c) return; // modifier alone: a chord keeps waiting
    const map = A().bindings();
    if (pending) {
      const first = pending.first;
      endChord();
      if (runKey(map, first + " " + c, e)) return;
    }
    if (/^Ctrl\+[1-9]$/.test(c)) { e.preventDefault(); return A().gotoIndex(Number(c.slice(5))); }
    if (runKey(map, c, e)) return;
    if (chordFirsts(map).has(c)) startChord(c);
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

  /* Pure parsing and conflicts, plus the chord timeout with a fake clock. Returns true when all pass. */
  function selfTest() {
    const map = new Map([["Ctrl+K Ctrl+B", "sidebar"], ["Ctrl+T", "newtab"]]);
    const fired = [];
    const fake = { set: (fn, ms) => { fired.push(ms); return fn; }, clear: () => {} };
    startChord("Ctrl+K", fake);
    const waiting = pending !== null && fired[0] === CHORD_MS;
    pending.timer(); // simulate the 1500 ms timeout firing
    const expired = pending === null;
    return combo({ key: "k", ctrlKey: true }) === "Ctrl+K"
      && combo({ key: "ArrowLeft", altKey: true }) === "Alt+←"
      && chordFirsts(map).has("Ctrl+K")
      && conflictOf("Ctrl+K", map) === "sidebar"
      && conflictOf("Ctrl+T", map) === "newtab"
      && conflictOf("Ctrl+B", map) === null
      && conflictOf("Ctrl+K Ctrl+B", map) === "sidebar"
      && conflictOf("Ctrl+T Ctrl+X", map) === "newtab"
      && conflictOf("Ctrl+Z Ctrl+Y", map) === null
      && waiting && expired;
  }

  T.shortcuts = { init, replay, combo, valid, conflictOf, capture, cancelCapture, isCapturing: () => !!capturing, _selfTest: selfTest };
})((window.T = window.T || {}));
