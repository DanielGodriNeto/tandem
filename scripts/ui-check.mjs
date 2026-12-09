// Headless UI check: node scripts/ui-check.mjs <test page under app/ui, e.g. tests/annotate.html>
// The page must write "UI-CHECK:PASS" (or "UI-CHECK:FAIL <why>") into document.body.
// Uncaught errors are caught by tests/harness.js and turn the result into FAIL.
// Exit code 0 = pass, 1 = fail.
import { createServer } from 'node:http';
import { readFile } from 'node:fs/promises';
import { execFile } from 'node:child_process';
import { join, extname, normalize, resolve } from 'node:path';

const ROOT = resolve('app/ui');
const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.svg': 'image/svg+xml', '.png': 'image/png', '.json': 'application/json' };
const CHROME = process.env.CHROME || 'C:/Program Files/Google/Chrome/Application/chrome.exe';

function serve() {
  return createServer(async (req, res) => {
    const path = normalize(join(ROOT, decodeURIComponent(req.url.split('?')[0])));
    if (!path.startsWith(ROOT)) { res.writeHead(403).end(); return; }
    try {
      const body = await readFile(path);
      res.writeHead(200, { 'content-type': TYPES[extname(path)] || 'application/octet-stream' }).end(body);
    } catch { res.writeHead(404).end(); }
  });
}

function dumpDom(url) {
  const args = ['--headless=new', '--disable-gpu', '--no-first-run', '--no-default-browser-check',
    '--virtual-time-budget=8000', '--window-size=1400,880', '--dump-dom', url];
  return new Promise((ok) => execFile(CHROME, args, { timeout: 60000, windowsHide: true, maxBuffer: 1 << 26 },
    (err, out) => ok(err && !out ? `UI-CHECK:FAIL chrome: ${err.message}` : out)));
}

const page = process.argv[2];
if (!page) { console.error('usage: node scripts/ui-check.mjs tests/<name>.html'); process.exit(2); }
const server = serve().listen(0, '127.0.0.1', async () => {
  const out = await dumpDom(`http://127.0.0.1:${server.address().port}/${page}`);
  server.close();
  const m = out.match(/UI-CHECK:(PASS|FAIL[^<]*)/);
  console.log(m ? m[0] : 'UI-CHECK:FAIL no result written');
  process.exit(m && m[1] === 'PASS' ? 0 : 1);
});
