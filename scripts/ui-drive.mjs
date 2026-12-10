// Drives a Tandem view over the DevTools port (start the app with TANDEM_DEVTOOLS_PORT=9335).
// usage: node scripts/ui-drive.mjs <outdir> '[["click","#sel"],["shot","name"]]'  env: PORT, TARGET (url substring, default the UI)
// ["errors"] enables the console and prints "ERRORS <n>": errors and exceptions seen so far (run it first).
// usage: node viv.mjs <outdir> '<json steps>'  steps: ["shot",name] ["click",css] ["hover",css] ["key",name] ["wait",ms] ["js",expr] ["clickxy",x,y] ["hoverxy",x,y]
import fs from "node:fs";
const [out, stepsJson] = process.argv.slice(2);
const targets = await (await fetch(`http://127.0.0.1:${process.env.PORT || 9335}/json`)).json();
const t = targets.find(x => x.url.includes(process.env.TARGET || "tandem.localhost"));
const ws = new WebSocket(t.webSocketDebuggerUrl);
let id = 0; const pend = new Map();
let errors = 0;
ws.onmessage = e => {
  const m = JSON.parse(e.data);
  if (m.id && pend.has(m.id)) { pend.get(m.id)(m); pend.delete(m.id); }
  else if (m.method === "Runtime.exceptionThrown" || (m.method === "Runtime.consoleAPICalled" && m.params.type === "error") || (m.method === "Log.entryAdded" && m.params.entry.level === "error")) errors++;
};
await new Promise(r => ws.onopen = r);
const send = (method, params = {}) => new Promise(r => { const i = ++id; pend.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
const ev = async expr => (await send("Runtime.evaluate", { expression: expr, returnByValue: true, awaitPromise: true })).result?.result?.value;
const center = async css => ev(`(()=>{const e=document.querySelector(${JSON.stringify(css)}); if(!e) return null; const r=e.getBoundingClientRect(); return [r.x+r.width/2,r.y+r.height/2];})()`);
const mouse = (type, x, y) => send("Input.dispatchMouseEvent", { type, x, y, button: "left", clickCount: 1 });
const click = async (x, y) => { await mouse("mouseMoved", x, y); await mouse("mousePressed", x, y); await mouse("mouseReleased", x, y); };
for (const s of JSON.parse(stepsJson)) {
  const [a, b, c] = s;
  if (a === "shot") { const r = await send("Page.captureScreenshot", { format: "png" }); fs.writeFileSync(`${out}/${b}.png`, Buffer.from(r.result.data, "base64")); }
  else if (a === "click" || a === "hover") { const p = await center(b); if (!p) { console.log("NOTFOUND", b); continue; } a === "click" ? await click(...p) : await mouse("mouseMoved", ...p); }
  else if (a === "clickxy") await click(b, c);
  else if (a === "hoverxy") await mouse("mouseMoved", b, c);
  else if (a === "key") { await send("Input.dispatchKeyEvent", { type: "rawKeyDown", key: b, code: b, windowsVirtualKeyCode: c || 0 }); await send("Input.dispatchKeyEvent", { type: "keyUp", key: b, code: b, windowsVirtualKeyCode: c || 0 }); }
  else if (a === "type") await send("Input.insertText", { text: b });
  else if (a === "ctrlkey") { await send("Input.dispatchKeyEvent", { type: "rawKeyDown", key: b, code: b, windowsVirtualKeyCode: c, modifiers: 2 }); await send("Input.dispatchKeyEvent", { type: "keyUp", key: b, code: b, windowsVirtualKeyCode: c, modifiers: 2 }); }
  else if (a === "errors") { await send("Runtime.enable"); await send("Log.enable"); await new Promise(r => setTimeout(r, 500)); console.log(`ERRORS ${errors}`); }
  else if (a === "wait") await new Promise(r => setTimeout(r, b));
  else if (a === "js") console.log(String(JSON.stringify(await ev(b))).slice(0, 8000));
}
ws.close();
