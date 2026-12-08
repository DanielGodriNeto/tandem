/* Agent bar: "Parar IA", and the banner shown while an agent tab waits for the human. */
(function (T) {
  "use strict";
  const { h, mount } = T.dom, S = T.store;
  const el = () => document.getElementById("agentbar");

  const waitingTab = (tabs) => tabs.find((t) => t.agent && t.agentWaiting && t.active) || tabs.find((t) => t.agent && t.agentWaiting) || null;

  function waitingRow(t) {
    const here = t.active;
    const action = here
      ? h("button", { class: "btn sm primary", onClick: () => T.ipc.send("agent_resume", { id: t.id }) }, "Devolver para a IA")
      : h("button", { class: "btn sm", onClick: () => T.ipc.send("select", { id: t.id }) }, "Ir para a aba");
    const label = t.agentWaitingBy === "godri" ? "Detectado pelo Godri" : "Mensagem da IA (não verificada)";
    const reason = String(t.agentWaiting || "");
    const shown = reason.length > 140 ? reason.slice(0, 139) + "…" : reason;
    const note = h("span", { class: "ab-note" }, label + ": " + shown);
    return [h("span", { class: "ab-tag" }, "IA"), h("span", { class: "ab-msg" }, "A IA pediu sua ajuda nesta aba"), note, action];
  }

  function idleRow(count) {
    const label = count === 1 ? "1 aba da IA aberta" : count + " abas da IA abertas";
    return [h("span", { class: "ab-tag" }, "IA"), h("span", { class: "ab-msg" }, label), h("button", { class: "btn sm danger", onClick: () => T.ipc.send("agent_stop") }, "Parar IA")];
  }

  function stoppedRow() {
    return [h("span", { class: "ab-tag" }, "IA"), h("span", { class: "ab-msg" }, "IA parada. Reinicie o Godri para liberar de novo.")];
  }

  function render() {
    const bar = el();
    if (!bar) return;
    const st = S.get(), agentTabs = st.tabs.filter((t) => t.agent);
    const waiting = waitingTab(agentTabs);
    let rows = null;
    if (st.agent.enabled && !st.agent.active) rows = stoppedRow();
    else if (waiting) rows = waitingRow(waiting);
    else if (st.agent.enabled && agentTabs.length) rows = idleRow(agentTabs.length);
    bar.hidden = !rows;
    bar.classList.toggle("waiting", !!waiting && st.agent.active);
    if (rows) mount(bar, ...rows);
  }

  T.agentbar = { render };
})((window.T = window.T || {}));
