(function (T) {
  "use strict";
  /* Layout presets: each one sets the same four settings together and touches nothing else. */
  const KEYS = ["tabPosition", "stackStyle", "density", "showStatusBar"];
  const LIST = [
    { id: "classic", label: "Clássico", desc: "Abas no topo, pilhas em linha, barra de status.", set: { tabPosition: "top", stackStyle: "flat", density: "comfortable", showStatusBar: true } },
    { id: "sidebar", label: "Barra lateral", desc: "Abas em lista à esquerda, pilhas em sanfona.", set: { tabPosition: "left", stackStyle: "two", density: "comfortable", showStatusBar: true } },
    { id: "compact", label: "Compacto", desc: "Abas no topo em dois níveis, alturas reduzidas.", set: { tabPosition: "top", stackStyle: "two", density: "compact", showStatusBar: true } },
    { id: "focus", label: "Foco", desc: "Lista lateral compacta e sem barra de status.", set: { tabPosition: "left", stackStyle: "two", density: "compact", showStatusBar: false } },
  ];

  const find = (id) => LIST.find((p) => p.id === id) || null;

  function apply(id) {
    const p = find(id);
    if (!p) return;
    T.store.updateSettings((s) => { KEYS.forEach((k) => { s[k] = p.set[k]; }); });
  }

  /* The id of the preset whose four settings all match, or null for a custom mix. */
  function current() {
    const s = T.store.settings();
    const hit = LIST.find((p) => KEYS.every((k) => s[k] === p.set[k]));
    return hit ? hit.id : null;
  }

  T.presets = { list: LIST, apply, current };
})((window.T = window.T || {}));
