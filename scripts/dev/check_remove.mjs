// Proves that taking a "read in place" book out of the library never touches the original file:
//   node scripts/dev/check_remove.mjs <MyShelf.exe> [older program that still shows Readest's own shelf]
// 1. MyShelf: "Remove from the list", clicked like a person does, for an open-read EPUB and PDF.
// 2. Readest's own "Delete" on Readest's own shelf, for the same books.
import assert from 'node:assert/strict';
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { App, TESTDATA, inTestdata, sleep } from './driver.mjs';

const [, , exe, older] = process.argv;
const run = inTestdata(path.join(TESTDATA, 'remove-run'));
const app = App.prepare(exe, run);
const books = path.join(run, 'app', 'books');
fs.mkdirSync(books, { recursive: true });
const manifest = JSON.parse(fs.readFileSync(path.join(TESTDATA, 'lib10k.manifest.json'), 'utf8'));
const pick = (ext) => manifest.filter((b) => b.ext === ext && !b.damaged && b.kind === 'original').slice(0, 2);
const chosen = [...pick('epub'), ...pick('pdf')].map((b, i) => {
  const name = `Remove ${i + 1}.${b.ext}`;
  fs.copyFileSync(path.join(TESTDATA, 'lib10k', b.path), path.join(books, name));
  return name;
});
const state = () => Object.fromEntries(chosen.map((n) => { const f = path.join(books, n); const s = fs.statSync(f); return [n, [crypto.createHash('sha256').update(fs.readFileSync(f)).digest('hex'), s.size, s.mtimeMs]]; }));
const before = state();
const find = (name, folder = path.join(run, 'app')) => fs.readdirSync(folder, { recursive: true, withFileTypes: true }).filter((e) => e.name === name && !path.join(e.parentPath, e.name).startsWith(books)).map((e) => path.join(e.parentPath, e.name))[0];
const shelf = () => JSON.parse(fs.readFileSync(find('library.json'), 'utf8')).filter((b) => !b.deletedAt);
let failed = 0;
const step = async (name, work) => {
  try { const note = await work(); console.log(`ok      ${name}${note ? `: ${note}` : ''}`); }
  catch (e) { failed++; await app.shot(`failed-${failed}.png`).catch(() => {}); console.log(`FAILED  ${name}: ${e.message.split('\n').slice(0, 5).join(' | ')}`); }
};
const count = (n) => app.until(`${n} files in the list`, `(document.querySelector('[data-testid=count]')?.innerText ?? '').startsWith('${n} file')`, 20);

try {
  await app.start();
  await app.until('first page', `document.body.innerText.includes('Add the folder with your books')`, 30);
  await app.ask('add_root', { path: books, exclude: [] });
  await app.until('scan', `window.__TAURI_INTERNALS__.invoke('library',{ask:{do:'tabs'}}).then(t => t.all === 4)`, 60);
  await app.eval(`location.href = location.origin + '/library'`);
  await count(4);
  await app.until('all read', `window.__TAURI_INTERNALS__.invoke('library',{ask:{do:'status'}}).then(s => s.status.stage === '')`, 60);
  const rows = (await app.ask('rows', { view: {}, offset: 0, limit: 50 })).rows;
  await step('all four books were opened in the reader, in place', async () => {
    for (const name of chosen) {
      const row = rows.find((r) => r.name === name);
      await app.click(`[data-file="${row.file}"]`);
      await app.window('reader');
      await app.until('reader', `!!document.querySelector('foliate-view')`, 30);
      await sleep(1500);
      await app.key('ArrowRight'); await sleep(1200);
      await app.closeWindow();
      await app.window('library');
    }
    const known = shelf();
    for (const name of chosen) assert.ok(known.some((b) => b.filePath && path.resolve(b.filePath) === path.join(books, name)), `${name} is in the reader's own list, read in place`);
  });
  for (const name of [chosen[0], chosen[2]]) await step(`MyShelf, buttons "Remove from the list" and yes: ${name}`, async () => {
    const row = rows.find((r) => r.name === name);
    const had = await app.eval(`parseInt(document.querySelector('[data-testid=count]').innerText)`);
    await app.click(`[data-file="${row.file}"] [aria-label^="More about"]`);
    await app.click('text=Remove from the list');
    await app.until('question', `document.body.innerText.includes('on the disk, and you can put')`);
    await app.shot(`question-${path.extname(name).slice(1)}.png`);
    await app.click('text=Remove from the list');
    await count(had - 1);
    assert.equal(await app.eval(`!!document.querySelector('[data-file="${row.file}"]')`), false, 'gone from the list');
    assert.deepEqual(state(), before, 'the files are unchanged');
    return 'gone from the list, original file unchanged (SHA-256, size, time)';
  });
  await step('no script errors', async () => assert.deepEqual(app.errors, []));
} catch (e) { failed++; console.log('FAILED ', e.message); await app.shot('failed-end.png').catch(() => {}); } finally { await app.stop(); }

if (older) {
  await sleep(3000);
  fs.copyFileSync(older, path.join(run, 'app', 'MyShelf.exe'));
  console.log(`\nReadest's own shelf, with the same data: ${shelf().length} books`);
  try {
    await app.start();
    await sleep(6000);
    await app.shot('old-shelf.png');
    fs.writeFileSync(path.join(run, 'old-shelf.txt'), await app.text());
    for (const name of [chosen[1], chosen[3]]) await step(`Readest's own "Delete"${name.endsWith('.pdf') ? ' with "Purge all reading data"' : ''}: ${name}`, async () => {
      const book = shelf().find((b) => path.basename(b.filePath ?? '') === name);
      const all = name.endsWith('.pdf'); // once with "Purge all reading data" too, the strongest form
      await app.eval('location.reload()').catch(() => {}); // leaves the selection mode of the step before
      await sleep(3000);
      await app.click('[aria-label="Select Books"], [title="Select Books"]');
      await sleep(500);
      const at = await app.until('book on the shelf', `(() => { const e = [...document.querySelectorAll('.bookitem-main')].find(e => (e.closest('[role=button]') ?? e.parentElement).innerText.includes(${JSON.stringify(book.title)})); if (!e) return null; const b = e.getBoundingClientRect(); return { x: b.x + b.width / 2, y: b.y + b.height / 2 }; })()`);
      for (const type of ['mousePressed', 'mouseReleased']) { await app.send('Input.dispatchMouseEvent', { type, ...at, button: 'left', clickCount: 1 }); await sleep(80); }
      await sleep(500);
      await app.click('text=Delete');
      await sleep(800);
      if (all) await app.click('text=Purge all reading data').catch(() => app.click('[role=checkbox][aria-label*="Purge"], [aria-label="Purge all reading data"], input[type=checkbox]'));
      await sleep(300);
      await app.shot(`old-question-${all ? 'purge' : 'delete'}.png`);
      await app.click(all ? 'text=Purge & Delete' : 'text=Delete');
      for (let i = 0; i < 100 && shelf().some((b) => b.hash === book.hash); i++) await sleep(100);
      assert.ok(!shelf().some((b) => b.hash === book.hash), 'gone from Readest\'s list');
      assert.deepEqual(state(), before, 'the files are unchanged');
      return 'gone from Readest\'s list, original file unchanged (SHA-256, size, time)';
    });
  } catch (e) { failed++; console.log('FAILED ', e.message); await app.shot('failed-old.png').catch(() => {}); } finally { await app.stop(); }
}
console.log(failed ? `${failed} FAILED` : 'all passed');
process.exit(failed ? 1 : 0);
