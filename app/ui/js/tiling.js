/* Tiling: Ctrl+click tabs to pick them, then show them side by side (2 to 4 Chromium tabs). */
(function (T) {
  "use strict";
  const S = T.store;
  const MAX = 4;
  let picked = [];

  const isPicked = (id) => picked.includes(id);
  const isTiled = () => S.get().tabs.some((t) => t.tiled);

  function toggle(id) {
    picked = isPicked(id) ? picked.filter((x) => x !== id) : picked.concat(id);
    T.tabs.render();
  }

  /* The picked tabs plus `extra` and the active tab, in tab-bar order. */
  function arrange(extra) {
    const want = new Set(picked.concat(extra == null ? [] : [extra]));
    const active = S.activeTab();
    if (active) want.add(active.id);
    const ids = S.wsTabs().filter((t) => want.has(t.id)).map((t) => t.id);
    if (ids.length < 2) return T.toast.show("Ctrl+clique em outra aba para escolher com quem ficar lado a lado");
    if (ids.length > MAX) return T.toast.show("O lado a lado aceita até " + MAX + " abas");
    picked = [];
    T.ipc.send("tile", { ids });
    T.tabs.render();
  }

  function untile() { T.ipc.send("untile"); }

  /* Forgets picks for tabs that no longer exist. */
  function prune() {
    const live = new Set(S.get().tabs.map((t) => t.id));
    picked = picked.filter((id) => live.has(id));
  }

  T.tiling = { toggle, arrange, untile, isPicked, isTiled, prune };
})((window.T = window.T || {}));
