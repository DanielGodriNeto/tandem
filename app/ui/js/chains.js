(function (T) {
  "use strict";
  /* Command chains: named lists of actions the palette runs one after another. Stored in settings, never
     imported from a pasted file (settings-io has no entry for them). A chain cannot hold another chain,
     and destructive actions are left out. */
  const MAX_CHAINS = 20, MAX_STEPS = 10, MAX_NAME = 40, STEP_MS = 150;
  const BLOCKED = new Set(["history-clear"]);

  const allowed = (id) => typeof id === "string" && !BLOCKED.has(id) && T.actions.list().some((a) => a.id === id);

  /* Keeps only well-formed chains: a name, and at least one known step. */
  function sanitize(raw) {
    if (!Array.isArray(raw)) return [];
    const out = [];
    for (const c of raw) {
      if (out.length >= MAX_CHAINS) break;
      if (c === null || typeof c !== "object" || typeof c.name !== "string" || !Array.isArray(c.steps)) continue;
      const name = c.name.trim().slice(0, MAX_NAME);
      const steps = c.steps.filter(allowed).slice(0, MAX_STEPS);
      if (name && steps.length) out.push({ name, steps });
    }
    return out;
  }

  const list = () => sanitize(T.store.settings().commandChains);
  const pause = (ms) => new Promise((r) => setTimeout(r, ms));

  async function run(chain) {
    for (const id of chain.steps) {
      if (!allowed(id)) continue;
      T.actions.run(id);
      await pause(STEP_MS);
    }
  }

  const labelOf = (id) => { const a = T.actions.list().find((x) => x.id === id); return a ? a.label : id; };
  const choices = () => T.actions.list().filter((a) => allowed(a.id)).map((a) => ({ id: a.id, label: a.label }));

  function save(next) { T.store.updateSettings((s) => { s.commandChains = sanitize(next); }); }
  const add = (chain) => save(list().concat([chain]));
  const remove = (i) => save(list().filter((_, k) => k !== i));

  T.chains = { sanitize, list, run, labelOf, choices, add, remove, MAX_NAME, MAX_STEPS };
})((window.T = window.T || {}));
