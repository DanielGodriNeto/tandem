(function (T) {
  "use strict";
  const mq = window.matchMedia ? window.matchMedia("(prefers-color-scheme: dark)") : null;

  function inkFor(hex) {
    const m = /^#?([0-9a-f]{6})$/i.exec(hex || "");
    if (!m) return "#1a120c";
    const n = parseInt(m[1], 16);
    const lin = (c) => { c /= 255; return c <= 0.03928 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4); };
    const L = 0.2126 * lin(n >> 16) + 0.7152 * lin((n >> 8) & 255) + 0.0722 * lin(n & 255);
    return L > 0.32 ? "#1a120c" : "#fbf6ee";
  }

  const toMinutes = (hhmm) => {
    const m = /^(\d{1,2}):(\d{2})$/.exec(hhmm || "");
    return m ? Number(m[1]) * 60 + Number(m[2]) : null;
  };

  /* Dark from `dark` until `light` (the window may cross midnight). null when the schedule is off or invalid. */
  function scheduledDark(sch, now) {
    if (!sch || !sch.enabled) return null;
    const light = toMinutes(sch.light), dark = toMinutes(sch.dark);
    if (light == null || dark == null || light === dark) return null;
    const m = now.getHours() * 60 + now.getMinutes();
    return light < dark ? m >= dark || m < light : m >= dark && m < light;
  }

  function isDark(s, now) {
    const scheduled = scheduledDark(s.themeSchedule, now);
    if (scheduled != null) return scheduled;
    return s.theme === "system" ? !mq || mq.matches : s.theme !== "light";
  }

  function apply(s) {
    const root = document.documentElement;
    const dark = isDark(s, new Date());
    root.dataset.theme = dark ? "dark" : "light";
    root.dataset.density = s.density === "compact" ? "compact" : "comfortable";
    root.style.setProperty("--accent", s.accent);
    root.style.setProperty("--accent-ink", inkFor(s.accent));
    root.style.setProperty("--ui-zoom", String(s.uiZoom || 1));
    const app = document.getElementById("app");
    app.dataset.tabpos = ["top", "bottom", "left", "right"].includes(s.tabPosition) ? s.tabPosition : "top";
    app.dataset.panelside = s.panelSide === "right" ? "right" : "left";
    app.classList.toggle("no-status", !s.showStatusBar);
  }

  function watchSystem() {
    if (mq) mq.addEventListener("change", () => apply(T.store.settings()));
    setInterval(() => apply(T.store.settings()), 60000); // follows the theme schedule
  }

  T.theme = { apply, watchSystem, inkFor, scheduledDark };
})((window.T = window.T || {}));
