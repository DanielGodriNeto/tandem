# Rules for parallel UI agents

The repo is Godri, a browser. Its UI is plain HTML, CSS and JS under `app/ui/` (classic scripts on `window.T`, with no build step and no framework).

Several agents work in this same checkout at the same time, each on its own files.

## Files
- Edit **only the files named in your task**.
- Never edit:
  - `app/ui/index.html`, `app/build.rs`, `app/ui/js/settings.js`, `app/ui/js/main.js`;
  - any `.rs` file, `Cargo.*`, `.github/`, `.env*`.
- Do you need a new file wired into `index.html`, `build.rs` (UI_FILES) or `settings.js`? Then create the file and write the exact lines to add in your final report. The coordinator adds them.

## Testing
- Run the mock UI hidden with `python -m http.server <port> -d app/ui`. Use the port in your task, so that no two agents share one.
- Load a page that needs your new file this way:
  1. Inject it with a `<script src>` tag through the browser tool.
  2. Check that the console shows no errors.
  3. Exercise the feature.
- Never open a visible window. Use `Start-Process ... -WindowStyle Hidden`, or `run_in_background`.

## VERIFY command (pass/fail)
1. Write a test page at `app/ui/tests/<your-task>.html`. Copy `app/ui/tests/smoke.html`:
   - load `harness.js` first, then the scripts under test (`../js/...`);
   - call `T_TEST(async () => { assert(cond, 'msg'); ... })`.
2. Run `node scripts/ui-check.mjs tests/<your-task>.html` from the repo root.
   - It serves `app/ui` itself, runs Chrome headless with no window, and prints `UI-CHECK:PASS` (exit 0) or `UI-CHECK:FAIL <why>` (exit 1).
   - Any console error or uncaught exception counts as FAIL.
3. Commit the test page together with your change.

This is the VERIFY command for every UI task, so you need no python server.

The repo **is** a git repository (`main`, remote `origin`), even if your environment says otherwise.

## Code
- Use the existing style: look at `js/dom.js`, `js/util.js` and `css/tokens.css`.
- Use the CSS variables from `tokens.css`. Never hard-code colours.
- Functions stay under ~40 lines.
- No `innerHTML` with untrusted data. Use `textContent`.
- Never copy Vivaldi code or assets.
- The UI language is Portuguese (pt-BR).

## Git
- Commit only your own files, with `git add <your files>` (never `-A` or `.`).
- Use Conventional Commits, one logical unit per commit, and no AI attribution.
- Before each commit, check the diff for secrets and personal paths such as `C:\Users\<name>`.
- If `index.lock` exists, wait 3 s and retry, up to 5 times.
- Then run `git pull --rebase` and `git push`. If there is a conflict in a file that is not yours, stop and report it.

## Report
Keep the report under 150 words: the files touched, the commits, what you tested and how, and the lines the coordinator must add.
