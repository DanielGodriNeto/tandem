(function (T) {
  "use strict";
  let el = null, holds = 0, last = "", raf = 0;

  function rect() {
    const r = el.getBoundingClientRect();
    return { x: Math.round(r.left), y: Math.round(r.top), width: Math.round(r.width), height: holds > 0 ? 0 : Math.round(r.height) };
  }

  function sync() {
    if (!el) return;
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
    const hit = r.left < c.right && r.right > c.left && r.top < c.bottom && r.bottom > c.top;
    return hit ? hold() : () => {};
  }

  T.layout = { init, sync: schedule, hold, holdWhile, isHeld: () => holds > 0 };
})((window.T = window.T || {}));
