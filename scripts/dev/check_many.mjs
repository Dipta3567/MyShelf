// Measures the real EXE with the 10,000 generated books, which are only read:
//   node scripts/dev/check_many.mjs <MyShelf.exe> [runFolder]
// Like a weak PC (see hidden_desktop.py), with Light mode and three times as much time:
//   MYSHELF_TEST_MEMORY=1500 MYSHELF_TEST_CORES=12,13 node scripts/dev/check_many.mjs <MyShelf.exe>
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { App, TESTDATA, inTestdata, sleep } from './driver.mjs';

const [, , exe, run = path.join(TESTDATA, 'many-run')] = process.argv;
const source = inTestdata(path.join(TESTDATA, 'lib10k'));
const books = path.join(inTestdata(run), 'app', 'books');
/** Names, sizes and times of all files, to see that nothing changed. */
const state = () => fs.readdirSync(books, { recursive: true, withFileTypes: true }).filter((e) => e.isFile()).map((e) => { const s = fs.statSync(path.join(e.parentPath, e.name)); return `${e.name} ${s.size} ${s.mtimeMs}`; }).sort().join('\n');
const weak = Boolean(process.env.MYSHELF_TEST_MEMORY);
/** PROMPT.md 11.4: the old laptop may need three times as long. */
const slower = weak ? 3 : 1;
let failed = 0;
const step = async (name, work) => {
  try { const note = await work(); console.log(`ok      ${name}${note ? `: ${note}` : ''}`); }
  catch (e) { failed++; console.log(`FAILED  ${name}: ${e.message.split('\n').slice(0, 4).join(' | ')}`); }
};
/** Memory of the program and of the browser part that belongs to it, in MB. */
const memory = () => Number(spawnSync('powershell.exe', ['-NoProfile', '-Command', `$all = Get-CimInstance Win32_Process; $mine = @($all | ? { $_.ExecutablePath -like '${path.join(inTestdata(run), 'app')}*' -or ($_.Name -eq 'msedgewebview2.exe' -and $_.CommandLine -like '*many-run*') }); [int](($mine | % { (Get-Process -Id $_.ProcessId -ErrorAction SilentlyContinue).PrivateMemorySize64 } | Measure-Object -Sum).Sum / 1MB)`], { encoding: 'utf8' }).stdout);

const app = App.prepare(exe, run);
// Second names for the same generated files (hard links): quick, and they need no space.
for (const e of fs.readdirSync(source, { recursive: true, withFileTypes: true })) {
  const to = path.join(books, path.relative(source, path.join(e.parentPath, e.name)));
  if (e.isDirectory()) fs.mkdirSync(to, { recursive: true });
  else { fs.mkdirSync(path.dirname(to), { recursive: true }); fs.linkSync(path.join(e.parentPath, e.name), to); }
}
const before = state();
const count = before.split('\n').length;
const status = () => app.ask('status');
try {
  await app.start();
  await app.until('first page', `document.body.innerText.includes('Add the folder with your books')`, 30);
  if (weak) await app.ask('set_setting', { key: 'light', value: 'on' });
  const started = Date.now();
  await app.ask('add_root', { path: books, exclude: [] });
  await app.eval(`location.href = location.origin + '/library'`);
  await step('the first books are on the screen while the rest is still being read', async () => {
    await app.until('rows', `document.querySelectorAll('[data-file]').length > 5`, 60);
    const s = await status();
    return `after ${((Date.now() - started) / 1000).toFixed(1)} s, stage "${s.status.stage}"`;
  });
  let most = 0;
  await step(`${count} books are listed, read and grouped`, async () => {
    for (;;) {
      const s = await status();
      most = Math.max(most, memory());
      if (s.status.stage === '' && (await app.ask('tabs')).all === count) break;
      assert.ok(Date.now() - started < slower * 15 * 60_000, `still "${s.status.stage}" after ${slower * 15} minutes`);
      await sleep(3000);
    }
    return `${Math.round((Date.now() - started) / 1000)} s, at most ${most} MB`;
  });
  await app.stop();
  // On a busy PC the browser part needs a while to close, and only then its folder is free.
  for (let i = 0; i < 40 && memory() > 0; i++) await sleep(1000);

  await step('second start until the books are on the screen', async () => {
    const begin = Date.now();
    await app.start();
    await app.until('rows', `document.querySelectorAll('[data-file]').length > 5`, 30);
    return `${((Date.now() - begin) / 1000).toFixed(1)} s`;
  });
  await sleep(6000);
  await step('memory while the library is open', async () => `${memory()} MB`);
  await step('scrolling through the whole list', async () => {
    const r = await app.eval(`(async () => {
      const box = [...document.querySelectorAll('*')].filter(e => e.scrollHeight > e.clientHeight * 5 && /auto|scroll/.test(getComputedStyle(e).overflowY))[0];
      if (!box) return null;
      const times = []; let last = performance.now();
      for (let i = 0; i < 240; i++) {
        box.scrollTop += 180;
        await new Promise(requestAnimationFrame);
        const now = performance.now(); times.push(now - last); last = now;
      }
      box.scrollTop = box.scrollHeight; await new Promise(r => setTimeout(r, 1500));
      times.sort((a, b) => a - b);
      return { height: box.scrollHeight, middle: times[120], slow: times[228], worst: times[239], shown: document.querySelectorAll('[data-file]').length };
    })()`);
    assert.ok(r, 'a list that scrolls');
    assert.ok(r.shown > 0 && r.shown < 400, `${r.shown} books in the page at once`);
    // Three times as long is allowed on the imitated weak PC (PROMPT.md section 11.4).
    const limit = process.env.MYSHELF_TEST_MEMORY ? 150 : 50;
    assert.ok(r.slow < limit, `95% of the pictures should be faster than ${limit} ms: ${JSON.stringify(r)}`);
    return `a picture every ${r.middle.toFixed(0)} ms, 95% within ${r.slow.toFixed(0)} ms, worst ${r.worst.toFixed(0)} ms, ${r.shown} books in the page`;
  });
  await app.shot('end-of-list.png');
  for (const group of ['book', 'author', 'size', 'chapters']) await step(`group by ${group}`, async () => {
    const value = await app.eval(`[...document.querySelector('select').options].map(o => o.value).find(v => v === '${group}' || v.startsWith('${group}'))`);
    assert.ok(value, await app.eval(`[...document.querySelector('select').options].map(o => o.value).join(' ')`));
    const begin = Date.now();
    await app.select('select', value);
    await app.until('groups', `document.querySelectorAll('[data-group]').length > 0`, 20);
    const time = Date.now() - begin;
    await sleep(700);
    await app.shot(`group-${group}.png`);
    await app.select('select', '');
    await app.until('books', `document.querySelectorAll('[data-file]').length > 5 && !document.querySelector('[data-group]')`);
    return `${time} ms`;
  });
  await step('search', async () => {
    await app.click('#library-search');
    const begin = Date.now();
    await app.send('Input.insertText', { text: 'wexley' });
    await app.until('results', `(() => { const r = [...document.querySelectorAll('[data-file]')]; return r.length > 0 && r.every(e => /wexley/i.test(e.innerText)); })()`);
    return `${Date.now() - begin} ms from the last letter`;
  });
  await step('no book file was changed', async () => assert.equal(state(), before));
  await step('no request left the computer', async () => assert.deepEqual(app.outside(), []));
  await step('no script errors', async () => assert.deepEqual(app.errors, []));
} catch (e) { failed++; console.log('FAILED ', e.message); await app.shot('failed-end.png').catch(() => {}); } finally { await app.stop(); }
console.log(failed ? `${failed} FAILED` : 'all passed');
process.exit(failed ? 1 : 0);
