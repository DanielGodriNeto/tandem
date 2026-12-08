/* Screenshots: page capture goes straight to Pictures\Godri; area capture shows the frozen page to drag a box on. */
(function (T) {
  "use strict";
  const { h } = T.dom;
  const MIN_SIDE = 8;
  let box = null, release = null;

  function page() { T.ipc.send("capture", { area: false }); }
  function area() { T.ipc.send("capture", { area: true }); }
  function full() { T.ipc.send("capture", { full: true }); }
  function copy() { T.ipc.send("capture", { copy: true }); }
  function copyFull() { T.ipc.send("capture", { full: true, copy: true }); }

  /* Puts the picture (a data URL) on the clipboard as a PNG. */
  async function toClipboard(url) {
    try {
      const blob = await (await fetch(url)).blob();
      await navigator.clipboard.write([new ClipboardItem({ "image/png": blob })]);
      T.toast.show("Captura copiada");
    } catch (_) {
      T.toast.show("Não foi possível copiar a captura");
    }
  }

  function close() {
    if (!box) return false;
    box.remove();
    box = null;
    if (release) release();
    release = null;
    return true;
  }

  /* The picture may differ in size from its box on screen (DPI), so scale each axis on its own. */
  function crop(img, r, shown) {
    const sx = img.naturalWidth / shown.width, sy = img.naturalHeight / shown.height;
    const c = document.createElement("canvas");
    c.width = Math.max(1, Math.round(r.w * sx));
    c.height = Math.max(1, Math.round(r.h * sy));
    c.getContext("2d").drawImage(img, r.x * sx, r.y * sy, r.w * sx, r.h * sy, 0, 0, c.width, c.height);
    return c.toDataURL("image/png").split(",")[1];
  }

  function rectOf(a, b) {
    return { x: Math.min(a.x, b.x), y: Math.min(a.y, b.y), w: Math.abs(a.x - b.x), h: Math.abs(a.y - b.y) };
  }

  function pick(img, frame, sel, finish) {
    let start = null;
    const at = (e) => {
      const f = frame.getBoundingClientRect();
      return { x: T.util.clamp(e.clientX - f.left, 0, f.width), y: T.util.clamp(e.clientY - f.top, 0, f.height) };
    };
    const paint = (r) => {
      sel.style.display = r ? "block" : "none";
      if (r) Object.assign(sel.style, { left: r.x + "px", top: r.y + "px", width: r.w + "px", height: r.h + "px" });
    };
    frame.addEventListener("pointerdown", (e) => { start = at(e); frame.setPointerCapture(e.pointerId); paint(rectOf(start, start)); });
    frame.addEventListener("pointermove", (e) => { if (start) paint(rectOf(start, at(e))); });
    frame.addEventListener("pointerup", (e) => {
      if (!start) return;
      const r = rectOf(start, at(e));
      start = null;
      if (r.w < MIN_SIDE || r.h < MIN_SIDE) return paint(null);
      finish(r);
    });
  }

  /* `url` is a data URL of the page as the core captured it; `mode` is "crop" (default) or "copy". */
  function onCapture(url, mode) {
    close();
    if (mode === "copy") return void toClipboard(url);
    const img = new Image();
    img.onload = () => {
      release = T.layout.hold();
      const sel = h("div", { class: "cap-sel" });
      const frame = h("div", { class: "cap-frame" }, img, sel);
      const hint = h("div", { class: "cap-hint" }, "Arraste para escolher a área. Esc cancela.");
      const c = document.getElementById("content").getBoundingClientRect();
      box = h("div", { class: "cap", style: { left: c.left + "px", top: c.top + "px", width: c.width + "px", height: c.height + "px" } }, frame, hint);
      document.getElementById("overlay-root").appendChild(box);
      pick(img, frame, sel, (r) => {
        const shown = frame.getBoundingClientRect();
        T.ipc.send("capture_save", { png: crop(img, r, shown) });
        close();
      });
    };
    img.onerror = () => T.toast.show("Não foi possível abrir a captura");
    img.src = url;
  }

  T.capture = { page, area, full, copy, copyFull, onCapture, close, isOpen: () => !!box };
})((window.T = window.T || {}));
