/* Capture annotation editor. Keeps a list of operations and redraws the picture from it.
   T.annotate.open(dataUrl, onSave) -> handle {ready, add, count, save, close}. */
(function (T) {
  "use strict";
  const { h } = T.dom;
  const TOOLS = [["pen", "Caneta"], ["arrow", "Seta"], ["rect", "Retângulo"], ["text", "Texto"], ["blur", "Desfocar"]];
  const SWATCH_TOKENS = ["--servo", "--chromium", "--ok", "--warn", "--danger"];
  const STROKE = 4, BLOCK = 10, TEXT_SIZE = 28, MIN_DRAG = 3;
  let session = null;

  const cssVar = (name) => getComputedStyle(document.documentElement).getPropertyValue(name).trim();

  /* Shape helpers: a dragged box may run backwards, so normalise before drawing. */
  function box(op) {
    return { x: Math.min(op.x, op.x + op.w), y: Math.min(op.y, op.y + op.h), w: Math.abs(op.w), h: Math.abs(op.h) };
  }

  function strokeStyle(ctx, op) {
    ctx.strokeStyle = op.color;
    ctx.lineWidth = STROKE;
    ctx.lineCap = "round";
    ctx.lineJoin = "round";
  }

  function pixelate(ctx, b) {
    const small = document.createElement("canvas");
    small.width = Math.max(1, Math.round(b.w / BLOCK));
    small.height = Math.max(1, Math.round(b.h / BLOCK));
    small.getContext("2d").drawImage(ctx.canvas, b.x, b.y, b.w, b.h, 0, 0, small.width, small.height);
    ctx.save();
    ctx.imageSmoothingEnabled = false;
    ctx.drawImage(small, 0, 0, small.width, small.height, b.x, b.y, b.w, b.h);
    ctx.restore();
  }

  function drawArrow(ctx, op) {
    const ang = Math.atan2(op.y2 - op.y1, op.x2 - op.x1), head = 18, spread = 0.4;
    ctx.beginPath();
    ctx.moveTo(op.x1, op.y1);
    ctx.lineTo(op.x2, op.y2);
    ctx.lineTo(op.x2 - head * Math.cos(ang - spread), op.y2 - head * Math.sin(ang - spread));
    ctx.moveTo(op.x2, op.y2);
    ctx.lineTo(op.x2 - head * Math.cos(ang + spread), op.y2 - head * Math.sin(ang + spread));
    ctx.stroke();
  }

  const DRAWERS = {
    pen(ctx, op) {
      strokeStyle(ctx, op);
      ctx.beginPath();
      op.pts.forEach((p, i) => (i ? ctx.lineTo(p.x, p.y) : ctx.moveTo(p.x, p.y)));
      ctx.stroke();
    },
    arrow(ctx, op) { strokeStyle(ctx, op); drawArrow(ctx, op); },
    rect(ctx, op) {
      strokeStyle(ctx, op);
      const b = box(op);
      ctx.strokeRect(b.x, b.y, b.w, b.h);
    },
    text(ctx, op) {
      ctx.fillStyle = op.color;
      ctx.font = `${op.size}px ${cssVar("--font-ui")}`;
      ctx.textBaseline = "top";
      ctx.fillText(op.text, op.x, op.y);
    },
    blur(ctx, op) { pixelate(ctx, box(op)); },
  };

  function redraw() {
    const s = session, ctx = s.ctx;
    if (!ctx) return;
    ctx.drawImage(s.img, 0, 0);
    for (const op of s.ops) DRAWERS[op.type](ctx, op);
    if (s.draft) DRAWERS[s.draft.type](ctx, s.draft);
  }

  function isSignificant(op) {
    if (op.type === "pen") return op.pts.length > 1;
    if (op.type === "arrow") return Math.hypot(op.x2 - op.x1, op.y2 - op.y1) > MIN_DRAG;
    return Math.abs(op.w) > MIN_DRAG && Math.abs(op.h) > MIN_DRAG;
  }

  function commit(op) {
    session.ops.push(op);
    session.redo = [];
    redraw();
  }

  function undo() {
    if (!session.ops.length) return;
    session.redo.push(session.ops.pop());
    redraw();
  }

  function redo() {
    if (!session.redo.length) return;
    session.ops.push(session.redo.pop());
    redraw();
  }

  function toImage(ev) {
    const r = session.canvas.getBoundingClientRect();
    return { x: ((ev.clientX - r.left) * session.canvas.width) / r.width, y: ((ev.clientY - r.top) * session.canvas.height) / r.height };
  }

  function startDraft(p) {
    const color = session.color;
    if (session.tool === "pen") return { type: "pen", color, pts: [p] };
    if (session.tool === "arrow") return { type: "arrow", color, x1: p.x, y1: p.y, x2: p.x, y2: p.y };
    return { type: session.tool, color, x: p.x, y: p.y, w: 0, h: 0 };
  }

  function extendDraft(d, p) {
    if (d.type === "pen") d.pts.push(p);
    else if (d.type === "arrow") { d.x2 = p.x; d.y2 = p.y; }
    else { d.w = p.x - d.x; d.h = p.y - d.y; }
  }

  function onDown(ev) {
    if (ev.button !== 0) return;
    const p = toImage(ev);
    if (session.tool === "text") return beginText(p, ev);
    session.canvas.setPointerCapture(ev.pointerId);
    session.draft = startDraft(p);
  }

  function onMove(ev) {
    if (!session.draft) return;
    extendDraft(session.draft, toImage(ev));
    redraw();
  }

  function onUp() {
    const d = session && session.draft;
    if (!d) return;
    session.draft = null;
    if (isSignificant(d)) commit(d);
    else redraw();
  }

  function beginText(p, ev) {
    const stage = session.stage, color = session.color;
    const sr = stage.getBoundingClientRect();
    const input = h("input", {
      class: "annot-text", type: "text", maxlength: 200, autocomplete: "off",
      style: { left: `${ev.clientX - sr.left}px`, top: `${ev.clientY - sr.top}px`, color },
    });
    let done = false;
    const finish = () => {
      if (done) return;
      done = true;
      const text = input.value.trim();
      input.remove();
      if (text) commit({ type: "text", color, x: p.x, y: p.y, text, size: TEXT_SIZE });
    };
    input.onkeydown = (e) => {
      e.stopPropagation();
      if (e.key === "Enter") finish();
      else if (e.key === "Escape") { done = true; input.remove(); }
    };
    input.onblur = finish;
    stage.appendChild(input);
    input.focus();
  }

  function isTyping(el) {
    return !!el && (el.tagName === "INPUT" || el.tagName === "TEXTAREA");
  }

  function onKey(ev) {
    if (isTyping(ev.target)) return;
    if (ev.key === "Escape") { ev.preventDefault(); close(); return; }
    if (!(ev.ctrlKey || ev.metaKey)) return;
    const k = ev.key.toLowerCase();
    if (k !== "z" && k !== "y") return;
    ev.preventDefault();
    if (k === "z") undo();
    else redo();
  }

  function save() {
    const s = session;
    if (!s) return;
    const url = s.canvas.toDataURL("image/png");
    close();
    s.onSave(url);
  }

  function close() {
    if (!session) return;
    document.removeEventListener("keydown", onKey);
    session.root.remove();
    session = null;
  }

  function setTool(name) {
    session.tool = name;
    for (const b of session.toolButtons) b.setAttribute("aria-pressed", String(b.dataset.tool === name));
  }

  function setColor(index) {
    session.color = session.swatches[index];
    session.swatchButtons.forEach((b, i) => b.setAttribute("aria-pressed", String(i === index)));
  }

  function toolButton([name, label]) {
    const b = h("button", { type: "button", class: "annot-btn", dataset: { tool: name }, "aria-pressed": "false", onclick: () => setTool(name) }, label);
    session.toolButtons.push(b);
    return b;
  }

  function swatchButton(color, index) {
    const b = h("button", { type: "button", class: "annot-swatch", style: { background: color }, "aria-label": `Cor ${index + 1}`, onclick: () => setColor(index) });
    session.swatchButtons.push(b);
    return b;
  }

  function buildToolbar() {
    session.toolButtons = [];
    session.swatchButtons = [];
    return h("div", { class: "annot-toolbar", role: "toolbar", "aria-label": "Ferramentas de anotação" },
      TOOLS.map(toolButton),
      h("span", { class: "annot-sep" }),
      session.swatches.map(swatchButton),
      h("span", { class: "annot-sep" }),
      h("button", { type: "button", class: "annot-btn", onclick: undo }, "Desfazer"),
      h("button", { type: "button", class: "annot-btn", onclick: redo }, "Refazer"),
      h("span", { class: "annot-spacer" }),
      h("button", { type: "button", class: "annot-btn", onclick: () => close() }, "Cancelar"),
      h("button", { type: "button", class: "annot-btn annot-primary", onclick: save }, "Salvar"));
  }

  function buildOverlay() {
    session.canvas = h("canvas", { class: "annot-canvas", onpointerdown: onDown, onpointermove: onMove, onpointerup: onUp, onpointercancel: onUp });
    session.stage = h("div", { class: "annot-stage" }, session.canvas);
    session.root = h("div", { class: "annot-overlay", role: "dialog", "aria-modal": "true", "aria-label": "Editor de captura" },
      buildToolbar(), session.stage);
    document.body.appendChild(session.root);
  }

  function newSession(onSave) {
    return {
      onSave, ops: [], redo: [], draft: null, tool: "pen",
      swatches: SWATCH_TOKENS.map(cssVar), color: "", img: null, ctx: null,
    };
  }

  function open(dataUrl, onSave) {
    close();
    session = newSession(onSave);
    session.color = session.swatches[0];
    const img = new Image();
    session.ready = new Promise((ok, fail) => { img.onload = ok; img.onerror = fail; });
    img.src = dataUrl;
    session.img = img;
    buildOverlay();
    setTool("pen");
    setColor(0);
    document.addEventListener("keydown", onKey);
    const s = session;
    s.ready.then(() => {
      if (session !== s) return;
      s.canvas.width = img.naturalWidth;
      s.canvas.height = img.naturalHeight;
      s.ctx = s.canvas.getContext("2d");
      redraw();
    });
    return {
      ready: s.ready,
      add: (op) => { if (session === s) commit(op); },
      count: () => s.ops.length,
      save: () => { if (session === s) save(); },
      close: () => { if (session === s) close(); },
    };
  }

  T.annotate = { open };
})((window.T = window.T || {}));
