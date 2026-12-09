// Test harness for scripts/ui-check.mjs. Load it FIRST in a test page, then the scripts under test.
// In the page, call T_TEST(async () => { ...assertions... }) after the scripts load.
(function () {
  var errors = [];
  window.addEventListener('error', function (e) { errors.push(String(e.message)); });
  window.addEventListener('unhandledrejection', function (e) { errors.push(String(e.reason)); });
  var origError = console.error;
  console.error = function () { errors.push([].join.call(arguments, ' ')); origError.apply(console, arguments); };
  function finish(text) {
    var pre = document.createElement('pre');
    pre.id = 'ui-check';
    pre.textContent = text;
    document.body.appendChild(pre);
  }
  window.assert = function (cond, msg) { if (!cond) throw new Error('assert: ' + msg); };
  window.T_TEST = function (fn) {
    window.addEventListener('load', function () {
      Promise.resolve().then(fn).then(function () {
        finish(errors.length ? 'UI-CHECK:FAIL console: ' + errors.join(' | ') : 'UI-CHECK:PASS');
      }, function (e) { finish('UI-CHECK:FAIL ' + (e && e.message || e)); });
    });
  };
})();
