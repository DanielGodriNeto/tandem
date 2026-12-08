(function (T) {
  "use strict";

  function append(el, kids) {
    for (const k of kids) {
      if (k == null || k === false) continue;
      if (Array.isArray(k)) append(el, k);
      else el.appendChild(k instanceof Node ? k : document.createTextNode(String(k)));
    }
  }

  function applyProp(el, k, v) {
    if (k === "class") el.className = v;
    else if (k === "style" && typeof v === "object") for (const n in v) n.startsWith("--") ? el.style.setProperty(n, v[n]) : (el.style[n] = v[n]);
    else if (k === "dataset") Object.assign(el.dataset, v);
    else if (k.startsWith("on")) el.addEventListener(k.slice(2).toLowerCase(), v);
    else if (k.includes("-") || k === "role" || k === "list") el.setAttribute(k, v === true ? "" : v);
    else if (k in el) el[k] = v;
    else el.setAttribute(k, v === true ? "" : v);
  }

  function h(tag, props, ...kids) {
    const el = document.createElement(tag);
    if (props) for (const k in props) if (props[k] != null && props[k] !== false) applyProp(el, k, props[k]);
    append(el, kids);
    return el;
  }

  function mount(el, ...kids) {
    el.textContent = "";
    append(el, kids);
    return el;
  }

  T.dom = {
    h, mount,
    $: (s, r) => (r || document).querySelector(s),
    $$: (s, r) => Array.from((r || document).querySelectorAll(s)),
  };
})((window.T = window.T || {}));
