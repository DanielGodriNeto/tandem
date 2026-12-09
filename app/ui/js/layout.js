(function (T) {
  "use strict";
  let el = null, holds = 0, last = "", lastPanel = "", lastOverlay = false, raf = 0;

  function rect() {
    const r = el.getBoundingClientRect();
    return { x: Math.round(r.left), y: Math.round(r.top), width: Math.round(r.width), height: Math.round(r.height) };
  }

  const panelHost = () => document.querySelector("#panel .wp-host");

  /* The web panel body, or all zeros when none is open (the core then hides its view). */
  function panelRect() {
    const host = panelHost();
    if (!host) return { x: 0, y: 0, width: 0, height: 0 };
    const r = host.getBoundingClientRect();
    return { x: Math.round(r.left), y: Math.round(r.top), width: Math.round(r.width), height: Math.round(r.height) };
  }

  function syncPanel() {
    const r = panelRect();
    const key = [r.x, r.y, r.width, r.height].join(",");
    if (key === lastPanel) return;
    lastPanel = key;
    T.ipc.send("panel_layout", r);
  }

  /* While an overlay covers a page view the core hides the views; the rects stay untouched. */
  function syncOverlay() {
    const open = holds > 0;
    if (open === lastOverlay) return;
    lastOverlay = open;
    T.ipc.send("overlay", { open });
  }

  function sync() {
    if (!el) return;
    syncOverlay();
    syncPanel();
    const r = rect();
    const key = [r.x, r.y, r.width, r.height].join(",");
    if (key === last) return;
    last = key;
    T.ipc.send("layout", r);
  }

  function schedule() {
    cancelAnimationFrame(raf);
    raf = requestAnimationFrame(sync);
  }

  function init(content) {
    el = content;
    new ResizeObserver(schedule).observe(el);
    new ResizeObserver(schedule).observe(document.getElementById("panel"));
    window.addEventListener("resize", schedule);
    schedule();
  }

  function hold() {
    holds++;
    schedule();
    let done = false;
    return () => { if (!done) { done = true; holds--; schedule(); } };
  }

  /* Hold the web view only if the overlay element covers the content rect. */
  function holdWhile(node) {
    const c = el.getBoundingClientRect(), r = node.getBoundingClientRect();
    const over = (b) => r.left < b.right && r.right > b.left && r.top < b.bottom && r.bottom > b.top;
    const host = panelHost();
    return over(c) || (host && over(host.getBoundingClientRect())) ? hold() : () => {};
  }

  T.layout = { init, sync: schedule, hold, holdWhile, isHeld: () => holds > 0 };
})((window.T = window.T || {}));
