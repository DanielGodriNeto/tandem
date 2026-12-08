(function (T) {
  "use strict";
  const real = !!(window.ipc && typeof window.ipc.postMessage === "function");

  function send(cmd, fields) {
    const msg = Object.assign({ cmd }, fields || {});
    if (real) window.ipc.postMessage(JSON.stringify(msg));
    else T.mock.handle(msg);
  }

  T.ipc = { send, isMock: !real };
})((window.T = window.T || {}));
