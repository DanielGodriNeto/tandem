(function (T) {
  "use strict";
  const { h } = T.dom;
  let current = null;

  function mountDialog(title, body, actions, onCancel) {
    const release = T.layout.hold();
    const back = h("div", { class: "backdrop dim", onPointerDown: (e) => { if (e.target === back) onCancel(); } });
    const dlg = h("div", { class: "dlg", role: "dialog", "aria-modal": "true", "aria-label": title }, h("h3", null, title), body, actions);
    document.getElementById("overlay-root").append(back, dlg);
    current = { dlg, back, release, cancel: onCancel };
    return () => { back.remove(); dlg.remove(); release(); current = null; };
  }

  function ask(opts) {
    return new Promise((resolve) => {
      const inputs = opts.fields.map((f) => h("input", { class: "field", value: f.value || "", placeholder: f.placeholder || "", spellcheck: false }));
      const body = h("div", { style: { display: "grid", gap: ".625rem" } }, opts.text ? h("p", null, opts.text) : null,
        opts.fields.map((f, i) => h("label", null, f.label, inputs[i])));
      let done;
      const finish = (v) => { done(); resolve(v); };
      const submit = () => {
        const out = {};
        opts.fields.forEach((f, i) => { out[f.key] = inputs[i].value.trim(); });
        if (opts.fields[0].required !== false && !out[opts.fields[0].key]) { inputs[0].focus(); return; }
        finish(out);
      };
      const acts = h("div", { class: "acts" },
        h("button", { class: "btn ghost", onClick: () => finish(null) }, "Cancelar"),
        h("button", { class: "btn primary", onClick: submit }, opts.ok || "Salvar"));
      done = mountDialog(opts.title, body, acts, () => finish(null));
      inputs.forEach((n) => n.addEventListener("keydown", (e) => { if (e.key === "Enter") submit(); }));
      inputs[0].focus(); inputs[0].select();
    });
  }

  function confirm(opts) {
    return new Promise((resolve) => {
      let done;
      const finish = (v) => { done(); resolve(v); };
      const acts = h("div", { class: "acts" },
        h("button", { class: "btn ghost", onClick: () => finish(false) }, "Cancelar"),
        h("button", { class: "btn primary", onClick: () => finish(true) }, opts.ok || "Confirmar"));
      done = mountDialog(opts.title, h("p", null, opts.text), acts, () => finish(false));
      acts.lastChild.focus();
    });
  }

  /* A dialog with a ready-made body and one close button; returns the function that closes it. */
  function open(title, body) {
    let done;
    const close = () => done();
    const acts = h("div", { class: "acts" }, h("button", { class: "btn ghost", onClick: close }, "Fechar"));
    done = mountDialog(title, body, acts, close);
    return close;
  }

  function cancelCurrent() {
    if (!current) return false;
    current.cancel();
    return true;
  }

  T.dialog = { ask, confirm, open, cancelCurrent, isOpen: () => !!current };
})((window.T = window.T || {}));
