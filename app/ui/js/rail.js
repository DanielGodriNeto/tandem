(function (T) {
  "use strict";
  const { h, mount } = T.dom, S = T.store;
  let custom = null; // the open "Personalizar" body, repainted on every state change

  const settings = () => S.settings();
  const panelIds = () => S.PANEL_IDS.filter((id) => id !== "memory" || settings().showTechDetails);
  const shownPanels = () => panelIds().filter((id) => settings().panels.includes(id));
  const hiddenWeb = () => settings().hiddenWebPanels || [];
  const shownWeb = () => S.get().webPanels.filter((p) => !hiddenWeb().includes(p.id));

  /* "Name (Shortcut)": every icon says what it is and how to reach it from the keyboard. */
  function tip(name, actionId) {
    const a = T.actions.list().find((x) => x.id === actionId);
    const key = a ? T.actions.keyLabel(a) : "";
    return key ? name + " (" + key + ")" : name;
  }

  function railBtn(o) {
    return h("button", { class: "rail-btn" + (o.on ? " on" : ""), title: o.tip, "aria-label": o.tip, "aria-pressed": o.on == null ? null : String(o.on), onClick: o.click }, o.icon, o.badge || null);
  }

  function panelBtn(id) {
    const info = T.panels.info(id);
    return railBtn({ tip: tip(info.title, "panel-" + id), on: S.ui.panel === id, icon: T.icon(info.icon, 16), click: () => T.actions.togglePanel(id) });
  }

  function webBtn(p) {
    const on = S.ui.panel === "web" && S.get().webPanel === p.id;
    const unread = (S.get().panelUnread || {})[p.id] || 0;
    const badge = unread ? h("span", { class: "rail-badge" }, unread > 99 ? "99+" : String(unread)) : null;
    const name = unread ? p.title + " (" + unread + " não lidas)" : p.title;
    return railBtn({ tip: name, on, icon: T.panels.webInitial(p), badge, click: () => (on ? T.actions.togglePanel("web") : T.panels.showWebPanel(p.id)) });
  }

  function render() {
    const web = shownWeb();
    mount(document.getElementById("rail"),
      shownPanels().map(panelBtn),
      web.length ? h("div", { class: "rail-sep" }) : null, web.map(webBtn),
      railBtn({ tip: "Adicionar painel web", icon: T.icon("plus", 16), click: () => T.panels.addWebPanel() }),
      h("div", { class: "rail-grow" }),
      railBtn({ tip: "Personalizar a barra lateral", icon: T.icon("sliders", 16), click: openCustomize }));
    if (custom && custom.body.isConnected) custom.paint();
  }

  /* ---------- Personalizar ---------- */
  function toggle(label, on, change) {
    const b = h("button", { class: "toggle", role: "switch", "aria-label": label, "aria-checked": String(on) });
    b.addEventListener("click", () => change(b.getAttribute("aria-checked") !== "true"));
    return b;
  }

  function setPanelShown(id, on) {
    S.updateSettings((s) => { s.panels = S.PANEL_IDS.filter((p) => (p === id ? on : s.panels.includes(p))); });
    if (!on && S.ui.panel === id) T.actions.togglePanel(id);
  }

  function setWebShown(p, on) {
    S.updateSettings((s) => { s.hiddenWebPanels = (s.hiddenWebPanels || []).filter((i) => i !== p.id).concat(on ? [] : [p.id]); });
    if (!on && S.ui.panel === "web" && S.get().webPanel === p.id) T.actions.togglePanel("web");
  }

  function czRow(lead, name, on, change, extra) {
    return h("div", { class: "cz-row" }, lead, h("span", { class: "cz-name" }, name), extra || null, toggle(name, on, change));
  }

  function panelRow(id) {
    const info = T.panels.info(id);
    return czRow(T.icon(info.icon, 16), info.title, settings().panels.includes(id), (on) => setPanelShown(id, on));
  }

  function webRow(p) {
    const remove = h("button", { class: "ibtn sm", title: "Remover painel web", "aria-label": "Remover painel web", onClick: () => T.panels.removeWebPanel(p) }, T.icon("trash", 14));
    return czRow(T.panels.webInitial(p), p.title, !hiddenWeb().includes(p.id), (on) => setWebShown(p, on), remove);
  }

  function addRow() {
    const input = h("input", { class: "field", placeholder: "Endereço de um site, como exemplo.com", "aria-label": "Endereço do novo painel web", spellcheck: false });
    const add = () => { if (input.value.trim() && T.panels.addWebPanelUrl(input.value)) input.value = ""; };
    input.addEventListener("keydown", (e) => { if (e.key === "Enter") add(); });
    return h("div", { class: "cz-add" }, input, h("button", { class: "ibtn", title: "Adicionar painel web", "aria-label": "Adicionar painel web", onClick: add }, T.icon("plus", 16)));
  }

  function openCustomize() {
    const body = h("div", { class: "cz" }), add = addRow();
    const paint = () => mount(body,
      h("p", null, "Escolha o que aparece na barra lateral."),
      add, panelIds().map(panelRow),
      S.get().webPanels.length ? [h("div", { class: "cz-sep" }), S.get().webPanels.map(webRow)] : null);
    custom = { body, paint };
    paint();
    T.dialog.open("Personalizar a barra lateral", body);
  }

  T.rail = { render, tip };
})((window.T = window.T || {}));
