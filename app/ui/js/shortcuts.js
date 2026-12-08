(function (T) {
  "use strict";
  const A = () => T.actions;

  function closeOverlays() {
    return T.menus.close() || T.palette.close() || T.dialog.cancelCurrent();
  }

  function digit(e) {
    return /^[1-9]$/.test(e.key) ? Number(e.key) : 0;
  }

  function ctrl(e, k) {
    const key = e.key.toLowerCase();
    const run = (id) => { e.preventDefault(); A().run(id); return true; };
    if (e.shiftKey && key === "t") return run("reopen");
    if (e.shiftKey && key === "tab") return run("prev-tab");
    if (key === "tab") return run("next-tab");
    if (key === "pagedown") return run("next-tab");
    if (key === "pageup") return run("prev-tab");
    if (e.shiftKey) return false;
    const map = { t: "new-tab", w: "close-tab", l: "focus-address", d: "bookmark", r: "reload", k: "palette", b: "panel-bookmarks", h: "panel-history", j: "panel-downloads", ",": "settings", "0": "zoom-reset", "+": "zoom-in", "=": "zoom-in", "-": "zoom-out" };
    if (map[key]) return run(map[key]);
    const n = digit(e);
    if (n) { e.preventDefault(); A().gotoIndex(n); return true; }
    return false;
  }

  function onKey(e) {
    if (e.key === "Escape") { if (closeOverlays()) e.preventDefault(); return; }
    if (T.palette.isOpen() || T.dialog.isOpen()) return;
    if (e.key === "F2") { e.preventDefault(); return A().run("palette"); }
    if (e.key === "F5") { e.preventDefault(); return A().run("reload"); }
    if (e.altKey && e.key === "ArrowLeft") { e.preventDefault(); return A().run("back"); }
    if (e.altKey && e.key === "ArrowRight") { e.preventDefault(); return A().run("forward"); }
    if (e.ctrlKey || e.metaKey) ctrl(e);
  }

  function init() { window.addEventListener("keydown", onKey, true); }

  T.shortcuts = { init };
})((window.T = window.T || {}));
