(function (T) {
  "use strict";
  const { h, mount } = T.dom, S = T.store, U = T.util;
  const el = {};
  let dragging = false, pending = 0;

  function build() {
    const bar = document.getElementById("statusbar");
    el.toast = h("div", { class: "toast", id: "toast", role: "status", "aria-live": "polite" });
    el.info = h("div", { class: "st-info" });
    el.progress = h("div", { class: "st-progress", "aria-hidden": "true" });
    el.zoom = h("input", { type: "range", min: 25, max: 300, step: 5, value: 100, "aria-label": "Zoom da página" });
    el.pct = h("span", { class: "pct num" }, "100%");
    el.reset = h("button", { class: "btn ghost", title: "Zoom padrão (Ctrl+0)", onClick: () => T.actions.setZoom(1) }, "Redefinir");
    el.zoomBox = h("div", { class: "st-zoom" }, h("span", { title: "Zoom" }, T.icon("zoom", 14)), el.zoom, el.pct, el.reset);
    el.mem = h("button", { class: "mem-pill num", title: "Abrir painel de memória", onClick: () => T.actions.togglePanel("memory") });
    el.clock = h("span", { class: "clock num", title: "Hora local" });
    mount(bar, el.toast, el.progress,
      h("button", { class: "ibtn", title: "Configurações", "aria-label": "Configurações", onClick: () => T.actions.openInternal("tandem://settings") }, T.icon("sliders", 14)),
      h("button", { class: "ibtn", title: "Mostrar/ocultar painel lateral", "aria-label": "Alternar painel lateral", onClick: () => T.actions.run("toggle-panel") }, T.icon("panel", 14)),
      el.info, h("div", { class: "st-right" }, el.zoomBox, el.mem, el.clock));
    wire();
    tick();
    setInterval(tick, 15000);
  }

  function wire() {
    el.zoom.addEventListener("pointerdown", () => { dragging = true; });
    window.addEventListener("pointerup", () => { dragging = false; });
    el.zoom.addEventListener("input", () => {
      paintZoom(Number(el.zoom.value) / 100);
      cancelAnimationFrame(pending);
      pending = requestAnimationFrame(() => T.actions.setZoom(Number(el.zoom.value) / 100));
    });
  }

  function paintZoom(z) {
    el.zoom.value = Math.round(z * 100);
    el.zoom.style.setProperty("--p", ((U.clamp(z * 100, 25, 300) - 25) / 275) * 100 + "%");
    el.pct.textContent = Math.round(z * 100) + "%";
    el.reset.style.visibility = Math.abs(z - 1) > 0.005 ? "visible" : "hidden";
  }

  function tick() {
    el.clock.textContent = new Date().toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" });
  }

  /* Link under the pointer. The core must send hoverUrl on the active tab; until then nothing shows. */
  function hoverSpan(t) {
    const url = t && typeof t.hoverUrl === "string" ? t.hoverUrl : "";
    return h("span", { class: "st-hover" + (url ? " on" : ""), title: url }, url);
  }

  function render() {
    const t = S.activeTab(), st = S.get(), m = st.memory;
    const internal = !t || t.engine === "internal";
    el.zoomBox.classList.toggle("off", internal);
    if (!dragging) paintZoom(internal ? 1 : t.zoom || 1);
    el.progress.classList.toggle("on", !!(t && t.loading));
    const tech = !!S.settings().showTechDetails;
    mount(el.info, hoverSpan(t), tech ? engineLabel(t, internal) : null, tech ? h("span", { class: "sep" }) : null,
      h("span", { class: "ellipsis num" }, S.wsTabs().length + " abas em " + (S.ui.workspace || "Geral")));
    el.mem.style.display = tech ? "" : "none";
    el.mem.textContent = m.appMB + " MB" + (m.hibernatedTabs ? " · " + m.hibernatedTabs + (m.hibernatedTabs === 1 ? " hibernada" : " hibernadas") : "");
  }

  function engineLabel(t, internal) {
    const eng = internal ? "Interno" : t.engine === "servo" ? "Servo" : "Chromium";
    return h("span", { style: { display: "inline-flex", alignItems: "center", gap: ".375rem" } }, h("span", { class: "dot " + (internal ? "" : t.engine) }), h("span", { style: { color: "var(--text-2)" } }, eng));
  }

  T.statusbar = { build, render };
})((window.T = window.T || {}));
