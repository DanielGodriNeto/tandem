(function (T) {
  "use strict";
  const U = T.util;
  /* Never exported and never imported: a local path, a place, and everything that switches the AI agent on. A pasted file must not turn the agent on or point the downloads somewhere. */
  const LOCAL = ["downloadDir", "startPage.city", "themeSchedule.place", "agentMode", "agentEvalHosts", "agentMaxTabs"];
  const MAX_LIST = 500;

  const isObject = (v) => v !== null && typeof v === "object" && !Array.isArray(v);

  function dropLocal(obj) {
    LOCAL.forEach((path) => {
      const keys = path.split(".");
      const last = keys.pop();
      const holder = keys.reduce((o, k) => (isObject(o) ? o[k] : undefined), obj);
      if (isObject(holder)) delete holder[last];
    });
    return obj;
  }

  /* Keeps the value only when it has the shape of the default; returns undefined otherwise. */
  function fit(def, value) {
    if (isObject(def)) {
      if (!isObject(value)) return undefined;
      const out = {};
      if (Object.keys(def).length === 0) return Object.assign(out, value);
      Object.keys(def).forEach((k) => { if (k in value) { const v = fit(def[k], value[k]); if (v !== undefined) out[k] = v; } });
      return out;
    }
    if (Array.isArray(def)) return Array.isArray(value) && value.length <= MAX_LIST ? value : undefined;
    return typeof value === typeof def && (typeof value !== "number" || Number.isFinite(value)) ? value : undefined;
  }

  /* The settings as pretty JSON, without what stays on this computer. */
  function exportText(settings, defaults) {
    const known = fit(defaults, U.clone(settings)) || {};
    return JSON.stringify(dropLocal(known), null, 2);
  }

  /* Reads pasted text. Returns { settings } with only the known, well-shaped values, or { error }. */
  function parse(text, defaults) {
    let raw;
    try { raw = JSON.parse(text); } catch (e) { return { error: "O texto não é um JSON válido." }; }
    if (!isObject(raw)) return { error: "O JSON precisa ser um objeto de configurações." };
    const settings = dropLocal(fit(defaults, raw) || {});
    const count = Object.keys(settings).length;
    return count ? { settings, count } : { error: "Nenhuma configuração conhecida no texto." };
  }

  T.settingsIO = { exportText, parse, LOCAL };
})((window.T = window.T || {}));
