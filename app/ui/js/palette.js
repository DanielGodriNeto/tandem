(function (T) {
  "use strict";
  const { h, mount } = T.dom, S = T.store, U = T.util;
  let el = null, rows = [], sel = 0, release = null, scope = null, input, list;

  /* ---------- sources ---------- */
  function sources() {
    const st = S.get(), A = T.actions;
    const tabs = st.tabs.map((t) => ({ group: "Abas", icon: "tabs", title: t.title || t.url, sub: S.tabWs(t) + " · " + (t.engine === "internal" ? "interno" : t.engine), run: () => A.selectTab(t.id), active: t.active }));
    if (scope === "tabs") return tabs;
    const acts = A.list().map((a) => ({ group: "Ações", icon: a.icon, title: a.label, sub: T.actions.keyLabel(a), run: a.run }));
    const cats = T.settingsPage.categories().map((c) => ({ group: "Configurações", icon: c.icon, title: c.title, sub: "Configurações", run: () => { A.openInternal("tandem://settings", c.id); T.settingsPage.goto(c.id); } }));
    const bms = st.bookmarks.map((b) => ({ group: "Favoritos", icon: "star", title: b.title, sub: U.host(b.url), run: () => A.navigate(b.url) }));
    const hist = st.history.slice(0, 120).map((x) => ({ group: "Histórico", icon: "history", title: x.title || x.url, sub: U.host(x.url), run: () => A.navigate(x.url) }));
    return [].concat(tabs, acts, cats, bms, hist);
  }

  function rank(q) {
    const all = sources();
    if (!q) return all.filter((r) => r.group === "Abas" || r.group === "Ações").slice(0, 30);
    const out = all.map((r) => ({ r, s: Math.max(U.fuzzy(q, r.title), U.fuzzy(q, r.sub) - 8) + (r.group === "Ações" ? 4 : 0) + (r.active ? -3 : 0) }))
      .filter((x) => x.s >= 0).sort((a, b) => b.s - a.s).slice(0, 40).map((x) => x.r);
    if (scope !== "tabs") out.push({ group: "Web", icon: "search", title: "Pesquisar ou abrir \"" + q + "\"", sub: "Enter", run: () => T.actions.navigate(q) });
    return out;
  }

  /* ---------- view ---------- */
  function hilite(text, q) {
    const i = q ? text.toLowerCase().indexOf(q.toLowerCase()) : -1;
    if (i < 0) return text;
    return [text.slice(0, i), h("mark", null, text.slice(i, i + q.length)), text.slice(i + q.length)];
  }

  function paint() {
    const q = input.value.trim();
    rows = rank(q);
    sel = Math.min(sel, Math.max(rows.length - 1, 0));
    let last = "";
    mount(list, rows.length ? rows.map((r, i) => {
      const head = r.group !== last ? h("div", { class: "pal-h" }, (last = r.group)) : null;
      const row = h("div", { class: "pi" + (i === sel ? " hot" : ""), role: "option", onPointerMove: () => { if (sel !== i) { sel = i; mark(); } }, onClick: () => run(i) },
        T.icon(r.icon, 16), h("span", { class: "pi-t" }, hilite(r.title, q)), h("span", { class: "pi-s" }, r.sub || ""));
      return [head, row];
    }) : h("div", { class: "empty" }, T.icon("search", 24), h("b", null, "Nada encontrado"), h("p", null, "Tente outro termo.")));
  }

  function mark() {
    list.querySelectorAll(".pi").forEach((n, i) => { n.classList.toggle("hot", i === sel); if (i === sel) n.scrollIntoView({ block: "nearest" }); });
  }

  function run(i) {
    const r = rows[i];
    close();
    if (r) setTimeout(r.run, 0);
  }

  function onKey(e) {
    if (e.key === "ArrowDown" || e.key === "ArrowUp") { sel = (sel + (e.key === "ArrowDown" ? 1 : -1) + rows.length) % Math.max(rows.length, 1); mark(); }
    else if (e.key === "Enter") run(sel);
    else if (e.key === "Escape") close();
    else if (e.key === "Tab") { e.preventDefault(); return; }
    else return;
    e.preventDefault();
    e.stopPropagation();
  }

  function open(opts) {
    if (el) return close();
    scope = opts && opts.scope;
    T.menus.close();
    input = h("input", { placeholder: scope === "tabs" ? "Buscar nas abas abertas…" : "Buscar abas, favoritos, histórico, configurações e ações…", "aria-label": "Comandos rápidos", spellcheck: false, autocomplete: "off" });
    list = h("div", { class: "pal-list", role: "listbox" });
    const back = h("div", { class: "backdrop dim", onPointerDown: close });
    const box = h("div", { class: "pal", role: "dialog", "aria-label": "Comandos rápidos" },
      h("div", { class: "pal-in" }, T.icon("cmd", 18), input),
      list,
      h("div", { class: "pal-foot" }, h("span", null, h("span", { class: "kbd" }, "↑↓"), "navegar"), h("span", null, h("span", { class: "kbd" }, "Enter"), "abrir"), h("span", null, h("span", { class: "kbd" }, "Esc"), "fechar")));
    document.getElementById("overlay-root").append(back, box);
    el = { back, box };
    release = T.layout.hold();
    sel = 0;
    input.addEventListener("input", () => { sel = 0; paint(); });
    input.addEventListener("keydown", onKey);
    paint();
    input.focus();
  }

  function close() {
    if (!el) return false;
    el.back.remove(); el.box.remove();
    el = null;
    if (release) { release(); release = null; }
    return true;
  }

  T.palette = { open, close, isOpen: () => !!el };
})((window.T = window.T || {}));
