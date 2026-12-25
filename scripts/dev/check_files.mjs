// Proves with the real buttons of the real EXE that files change only when I say so, and that
// nothing is lost: rename, move, Recycle Bin, and going back to an older library.
//   node scripts/dev/check_files.mjs <MyShelf.exe> [runFolder]
// Generated books only. One small one of them ends in the Recycle Bin of the drive.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { App, TESTDATA, inTestdata, sleep } from './driver.mjs';

const [, , exe, run = path.join(TESTDATA, 'files-run')] = process.argv;
const app = App.prepare(exe, run);
const books = path.join(inTestdata(run), 'app', 'books');
const made = spawnSync('python', [path.join(import.meta.dirname, '../fixtures/other_books.py'), books], { encoding: 'utf8' });
assert.equal(made.status, 0, made.stderr);
// A name that nothing else in the Recycle Bin can have.
const unique = `myshelf-test-${crypto.randomBytes(6).toString('hex')}`;
fs.renameSync(path.join(books, 'Curious.epub'), path.join(books, `${unique}.epub`));
const hash = (file) => crypto.createHash('sha256').update(fs.readFileSync(file)).digest('hex');
const all = () => Object.fromEntries(fs.readdirSync(books, { recursive: true }).map(String).filter((n) => fs.statSync(path.join(books, n)).isFile()).sort().map((n) => [n.replaceAll('\\', '/'), hash(path.join(books, n))]));
const before = all();

let failed = 0;
const step = async (name, work) => {
  try { const note = await work(); console.log(`ok      ${name}${note ? `: ${note}` : ''}`); }
  catch (e) { failed++; console.log(`FAILED  ${name}: ${e.message.split('\n').slice(0, 5).join(' | ')}`); await app.shot(`failed-${failed}.png`).catch(() => {}); }
};
const rows = async () => (await app.ask('rows', { view: {}, offset: 0, limit: 100 })).rows;
const row = async (name) => (await rows()).find((r) => r.name === name);
const idle = () => app.until('idle', `window.__TAURI_INTERNALS__.invoke('library',{ask:{do:'status'}}).then(s => s.status.stage === '')`, 60);
const says = (text) => app.until(`"${text}"`, `document.body.innerText.includes(${JSON.stringify(text)})`);
/** The entry of the menu of a book. */
const choose = async (name, entry) => {
  await app.key('Escape');
  await app.until('no window is open', `!document.querySelector('dialog[open], .modal-open')`).catch(() => {});
  const { file } = await row(name);
  await app.click(`[data-file="${file}"] [aria-label^="More about"]`);
  await app.click(`text=${entry}`);
};
const type = async (label, text) => { await app.until(label, `!!document.querySelector('[aria-label="${label}"]')`); await app.type(`[aria-label="${label}"]`, text); };

try {
  await app.start();
  await says('Add the folder with your books');
  await app.ask('add_root', { path: books, exclude: [] });
  await app.until('all files', `window.__TAURI_INTERNALS__.invoke('library',{ask:{do:'tabs'}}).then(t => t.all === ${Object.keys(before).length})`, 60);
  await idle();
  await app.eval(`location.href = location.origin + '/library'`); await sleep(1000);
  await app.until('library', `document.querySelectorAll('[data-file]').length > 0`, 30);
  const garden = (await row('Garden.epub')).file;
  const [root] = await app.ask('roots');

  await step('a read-only folder refuses a rename', async () => {
    await app.ask('set_root', { root: root.id, read_only: true, exclude: [] });
    await choose('Garden.epub', 'Rename file');
    await type('New name', 'Changed');
    await app.click('button[type=submit]');
    await says('read-only in MyShelf');
    assert.deepEqual(all(), before);
    await app.ask('set_root', { root: root.id, read_only: false, exclude: [] });
  });
  await step('rename: "Cancel" changes nothing, "Rename file" changes only the name', async () => {
    await choose('Garden.epub', 'Rename file');
    await type('New name', 'Changed');
    await app.click('text=Cancel');
    await sleep(500);
    assert.deepEqual(all(), before);
    await choose('Garden.epub', 'Rename file');
    await type('New name', 'Night Garden');
    await app.click('button[type=submit]');
    await app.until('new name', `window.__TAURI_INTERNALS__.invoke('library',{ask:{do:'files',files:[${garden}]}}).then(r => r[0].name === 'Night Garden.epub')`);
    const now = all();
    assert.equal(now['Night Garden.epub'], before['Garden.epub']);
    assert.equal(now['Garden.epub'], undefined);
  });
  await step('rename never replaces another file, and never leaves the folder', async () => {
    const now = all();
    for (const name of [unique, `${unique}.epub`, '../outside.epub', 'a/b.epub', 'C:\\x.epub'])
      await assert.rejects(app.ask('rename', { file: garden, name }), undefined, name);
    assert.deepEqual(all(), now);
  });
  await step('move: the file is in the new folder, unchanged', async () => {
    await choose('Night Garden.epub', 'Move file');
    await type('Folder', 'Shelf/Green');
    await app.click('button[type=submit]');
    await app.until('new folder', `window.__TAURI_INTERNALS__.invoke('library',{ask:{do:'files',files:[${garden}]}}).then(r => r[0].folder.endsWith('Shelf/Green'))`);
    assert.equal(all()['Shelf/Green/Night Garden.epub'], before['Garden.epub']);
    // Out of the library folder: refused, and the answer does not matter as long as nothing moved.
    const now = all();
    await app.ask('move_into', { files: [garden], folder: '../../elsewhere' }).catch(() => {});
    assert.deepEqual(all(), now);
    assert.ok(!fs.existsSync(path.join(run, 'elsewhere')));
  });
  await step('delete: the file goes to the Recycle Bin and is whole there', async () => {
    const now = all();
    await choose(`${unique}.epub`, 'Delete file');
    await says('Recycle Bin');
    assert.deepEqual(all(), now, 'nothing happens before the answer');
    await app.click('text=Move to Recycle Bin');
    for (let i = 0; i < 100 && fs.existsSync(path.join(books, `${unique}.epub`)); i++) await sleep(100);
    const { [`${unique}.epub`]: gone, ...others } = now;
    assert.deepEqual(all(), others, 'only this one file is gone');
    // Asks Windows for this one name only.
    const find = `$n='${unique}'; (New-Object -ComObject Shell.Application).Namespace(10).Items() | Where-Object { $_.Name -like "$n*" } | ForEach-Object { $_.Path }`;
    const found = spawnSync('powershell.exe', ['-NoProfile', '-Command', find], { encoding: 'utf8' }).stdout.trim();
    assert.ok(found && !found.includes('\n'), `in the Recycle Bin: "${found}"`);
    assert.equal(hash(found), gone);
  });
  await step('going back to an older library brings the ratings back and touches no file', async () => {
    await app.ask('rate', { files: [garden], rating: 8 });
    assert.equal((await row('Night Garden.epub')).rating, 8);
    await app.click('[aria-label="View Menu"]');
    await app.click('text=Library settings');
    // The automatic backup from the first start is in the list already, and it is still empty.
    const ENTRIES = `[...document.querySelectorAll('button')].filter(b => b.innerText === 'Go back to this').length`;
    await app.until('the automatic backup', `${ENTRIES} === 1`);
    await app.click('text=Make a backup now');
    await app.until('the new backup, on top', `${ENTRIES} === 2`);
    await app.ask('rate', { files: [garden], rating: 2 });
    assert.equal((await row('Night Garden.epub')).rating, 2);
    const now = all();
    // The newest is the first one. "text=" would take the last of two equal buttons.
    assert.equal(await app.eval(`document.querySelector('ul.divide-y li button').innerText`), 'Go back to this');
    await app.click('ul.divide-y li button');
    await says('Go back to this library?');
    await app.click('text=Go back and restart').catch((e) => { if (!/no answer/.test(e.message)) throw e; });
    // The test's own invisible desktop ends with the first program, so the second start is made here.
    for (let i = 0; i < 100 && app.child.exitCode === null; i++) await sleep(100);
    assert.notEqual(app.child.exitCode, null, 'the program closes itself');
    await app.start();
    await app.until('library', `document.querySelectorAll('[data-file]').length > 0`, 30);
    assert.equal((await row('Night Garden.epub')).rating, 8);
    assert.deepEqual(all(), now);
  });
  await step('no request left the computer', async () => { await sleep(500); assert.deepEqual(app.outside(), []); });
  await step('no script errors', async () => assert.deepEqual(app.errors, []));
} catch (e) { failed++; console.log('FAILED ', e.message); await app.shot('failed-end.png').catch(() => {}); } finally { await app.stop(); }
console.log(failed ? `${failed} FAILED` : 'all passed');
process.exit(failed ? 1 : 0);
