(function (T) {
  "use strict";
  let timer = 0;

  function show(text) {
    const node = document.getElementById("toast");
    const bar = document.getElementById("statusbar");
    if (!node || !text) return;
    node.textContent = text;
    node.classList.add("on");
    bar.classList.add("peek");
    T.layout.sync();
    clearTimeout(timer);
    timer = setTimeout(hide, 3200);
  }

  function hide() {
    document.getElementById("toast").classList.remove("on");
    document.getElementById("statusbar").classList.remove("peek");
    T.layout.sync();
  }

  T.toast = { show };
})((window.T = window.T || {}));
