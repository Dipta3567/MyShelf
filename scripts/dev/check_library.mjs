// Proves the main library features in the real EXE, with generated books only:
//   node scripts/dev/check_library.mjs <MyShelf.exe> [runFolder]
import assert from 'node:assert/strict';
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { App, TESTDATA, inTestdata, sleep } from './driver.mjs';

const [, , exe, run = path.join(TESTDATA, 'ui-run')] = process.argv;
const app = App.prepare(exe, run);
const books = path.join(inTestdata(run), 'app', 'books');
const manifest = JSON.parse(fs.readFileSync(path.join(TESTDATA, 'lib10k.manifest.json'), 'utf8'));

// 12 novels with all their copies: other covers, translations, PDFs, missing chapters, damaged files.
const novels = new Map();
for (const b of manifest) novels.set(b.novel, [...(novels.get(b.novel) ?? []), b]);
const variety = (list) => new Set(list.map((b) => b.kind)).size;
const chosen = [...novels.values()].sort((a, b) => variety(b) - variety(a)).slice(0, 12);
const files = chosen.flat();
const extra = manifest.find((b) => b.ext === 'epub' && !b.damaged && !files.includes(b));
for (const b of files) {
  const to = path.join(books, b.path);
  fs.mkdirSync(path.dirname(to), { recursive: true });
  fs.copyFileSync(path.join(TESTDATA, 'lib10k', b.path), to);
}
const hash = (file) => crypto.createHash('sha256').update(fs.readFileSync(file)).digest('hex');
const snapshot = () => Object.fromEntries(files.map((b) => [b.path, fs.existsSync(path.join(books, b.path)) ? hash(path.join(books, b.path)) : null]));
const before = snapshot();

const results = [];
const step = async (name, work) => {
  const started = Date.now();
  try { const note = await work(); results.push([name, 'ok', Date.now() - started, note ?? '']); }
  catch (e) { results.push([name, 'FAILED', Date.now() - started, e.message.split('\n').slice(0, 6).join(' | ')]); await app.shot(`failed-${results.length}.png`).catch(() => {}); }
  const [, state, ms, note] = results.at(-1);
  console.log(`${state.padEnd(6)} ${String(ms).padStart(6)} ms  ${name}${note ? `\n                   ${note}` : ''}`);
};
const idle = () => app.until('scan finished', `window.__TAURI_INTERNALS__.invoke('library',{ask:{do:'status'}}).then(s => s.status.stage === '')`, 60);
const count = () => app.until('list count', `document.querySelector('[data-testid=count]')?.innerText`);
const back = async () => { await app.eval(`location.href = location.origin + '/library'`); await app.until('library is back', `!!document.querySelector('[data-testid=count]') && !!document.querySelector('.bookshelf')`); await sleep(600); };
const view = (patch) => app.ask('rows', { view: patch, offset: 0, limit: 500 });

try {
  await step('starts and shows the first-run page', async () => {
    const ms = await app.start();
    await app.until('first-run page', `document.body.innerText.includes('Add the folder with your books')`, 30);
    await app.shot('1-first-run.png');
    return `${ms} ms to the first page`;
  });
  await step('adds a folder and lists every file, none merged', async () => {
    await app.ask('add_root', { path: books, exclude: [] });
    await app.until('scan started', `window.__TAURI_INTERNALS__.invoke('library',{ask:{do:'tabs'}}).then(t => t.all === ${files.length})`, 60);
    await idle();
    await app.until('all files on the screen', `document.querySelector('[data-testid=count]')?.innerText.startsWith('${files.length} files')`);
    await sleep(1500);
    await app.shot('2-grid.png');
    return `${files.length} files`;
  });
  await step('EPUB and PDF tabs', async () => {
    for (const kind of ['epub', 'pdf']) {
      await app.click(`text=${kind.toUpperCase()}`);
      const wanted = files.filter((b) => b.ext === kind).length;
      await app.until(kind, `document.querySelector('[data-testid=count]').innerText.startsWith('${wanted} files')`);
    }
    await app.click('text=All');
  });
  await step('list and table layouts', async () => {
    for (const [name, label] of [['list', 'List'], ['table', 'Table']]) {
      await app.click('[aria-label="View Menu"]');
      await app.click(`text=${label}`);
      await app.key('Escape');
      await app.until(name, `document.querySelectorAll('[data-file]').length > 5`);
      await app.shot(`3-${name}.png`);
    }
    await app.click('[aria-label="View Menu"]'); await app.click('text=Covers'); await app.key('Escape');
  });
  await step('search', async () => {
    const word = chosen[0][0].title.split(' ')[0];
    await app.type('#library-search', word);
    await app.until('fewer files', `parseInt(document.querySelector('[data-testid=count]').innerText) < ${files.length}`);
    const text = await count();
    await app.click('[aria-label="Clear Search"]');
    await app.until('all files again', `document.querySelector('[data-testid=count]').innerText.startsWith('${files.length} files')`);
    return `"${word}": ${text}`;
  });
  await step('groups by copies, then opens one group', async () => {
    await app.select('select', 'book');
    await app.until('groups', `document.querySelectorAll('[data-group]').length > 5`);
    await sleep(500);
    await app.shot('4-groups.png');
    await app.click('[data-group]');
    await app.until('files of the group', `document.querySelectorAll('[data-file]').length > 0`);
    const text = await count();
    await app.shot('5-group.png');
    return text;
  });
  await step('every grouping loads', async () => {
    const all = await app.eval(`[...document.querySelector('select').options].map(o => o.value).filter(Boolean)`);
    const empty = [];
    for (const key of all) {
      await app.select('select', key);
      const { files: sum, total } = await app.ask('groups', { view: { groups: [key], sort: ['title'] }, offset: 0, limit: 500 });
      if (total === 0) empty.push(key);
      await app.until(`groups by ${key}`, total ? `document.querySelectorAll('[data-group]').length > 0 && !document.querySelector('[role=alert]')` : `document.body.innerText.includes('No file fits this view')`);
      if (!['tag', 'collection', 'subject', 'mine', 'author'].includes(key)) assert.ok(sum <= files.length, `${key}: ${sum}`);
    }
    await app.select('select', '');
    return `${all.length} groupings; without files here: ${empty.join(', ') || 'none'}`;
  });
  const many = chosen.map((l) => l.filter((b) => !b.damaged)).sort((a, b) => b.length - a.length)[0];
  await step('compare screen names the most complete copy', async () => {
    const rows = (await view({ search: '', sort: ['title'] })).rows;
    const work = rows.filter((r) => many.some((b) => b.path.endsWith(r.name))).map((r) => r.work).filter((w) => w !== null)[0];
    const copies = await app.ask('versions', { work });
    await app.click(`[data-file="${copies[0].file}"] [aria-label^="More about"]`).catch(async () => {
      await app.type('#library-search', copies[0].title);
      await app.click(`[data-file="${copies[0].file}"] [aria-label^="More about"]`);
    });
    await app.click('text=Compare copies');
    await app.until('copies', `document.body.innerText.includes('Copies of this book')`);
    await app.shot('6-copies.png');
    await app.click('text=Compare ');
    await app.until('verdict', `!!document.querySelector('[data-testid=verdict]')?.innerText`);
    await sleep(500);
    await app.shot('7-compare.png');
    const sentence = await app.text('[data-testid=verdict]');
    await app.key('Escape');
    return `${copies.length} copies: ${sentence}`;
  });
  await back().catch((e) => results.push(['back to the library', 'FAILED', 0, e.message]));

  const readable = (await view({ sort: ['title'] })).rows.filter((r) => r.state === 'present' && r.health === 'ok');
  const epub = readable.find((r) => r.format === 'epub' && r.chapters >= 5);
  const pdf = readable.find((r) => r.format === 'pdf' && (r.pages ?? 0) >= 3);
  for (const [kind, row] of [['EPUB', epub], ['PDF', pdf]]) {
    await step(`reads an ${kind} in place and saves progress and chapters`, async () => {
      await app.type('#library-search', `file:"${row.name}"`);
      await app.click(`[data-file="${row.file}"]`);
      await app.window('reader');
      await app.until('reader', `!!document.querySelector('foliate-view')`, 30);
      await sleep(3500);
      await app.shot(`8-reader-${kind}.png`);
      for (let i = 0; i < 6; i++) { await app.key('ArrowRight'); await sleep(500); }
      await sleep(2500);
      const now = (await app.ask('files', { files: [row.file] }))[0];
      assert.ok(now.fraction > 0, `progress is ${now.fraction}`);
      assert.ok(now.read > 0, `${now.read} chapters read after six pages`);
      await app.closeWindow();
      assert.equal((await app.pages()).filter((p) => p.url.includes('reader')).length, 0, 'the reader window closed');
      await app.window('library');
      return `${row.name}: ${(now.fraction * 100).toFixed(1)} %, ${now.read} chapters read, status "${now.status}"`;
    });
  }
  await step('details page', async () => {
    await app.type('#library-search', `file:"${epub.name}"`);
    await app.click(`[data-file="${epub.file}"] [aria-label^="More about"]`);
    await app.click('text=About this book');
    await app.until('chapters', `document.querySelectorAll('[role=checkbox]').length > 2`);
    await app.shot('9-details.png');
    await app.key('Escape');
  });
  await step('new, moved, deleted and returned files are noticed', async () => {
    await app.click('[aria-label="Clear Search"]').catch(() => {});
    const [a, b] = files.filter((f) => !f.damaged && !f.path.endsWith(epub.name) && f.kind === 'original');
    const keep = path.join(inTestdata(run), 'kept'); fs.mkdirSync(keep, { recursive: true });
    const has = (kind) => app.until(`change "${kind}"`, `window.__TAURI_INTERNALS__.invoke('library',{ask:{do:'changes',filter:{kind:'${kind}'},offset:0,limit:50}}).then(c => c.length > 0)`, 30);
    fs.copyFileSync(path.join(TESTDATA, 'lib10k', extra.path), path.join(books, 'Brand new.epub')); await has('added');
    fs.renameSync(path.join(books, a.path), path.join(books, 'Moved here.epub')); await has('moved');
    fs.renameSync(path.join(books, b.path), path.join(keep, 'b.epub')); await has('deleted');
    fs.renameSync(path.join(keep, 'b.epub'), path.join(books, b.path)); await has('returned');
    await app.click('text=Changes');
    await app.until('changes on the screen', `document.querySelectorAll('[data-change]').length >= 4`);
    await app.shot('10-changes.png');
    fs.renameSync(path.join(books, 'Moved here.epub'), path.join(books, a.path));
    await sleep(4000); await idle();
  });
  await step('removing a book from the list leaves the file alone (the reader itself: check_remove.mjs)', async () => {
    // Only the list of the library. The buttons of the reader itself are pressed in check_remove.mjs.
    const file = path.join(epub.folder, epub.name);
    const was = hash(file);
    const library = JSON.parse(fs.readFileSync(findLibrary(), 'utf8'));
    assert.ok(library.some((b) => b.filePath && path.resolve(b.filePath) === path.resolve(file)), 'the book is in the reader as "read in place"');
    await app.click('text=All');
    await app.ask('remove', { files: [epub.file] });
    assert.equal(hash(file), was, 'the file is unchanged after "Remove from the list"');
    await app.ask('put_back', { files: [epub.file] });
  });
  await step('delete button: asks first, "Cancel" keeps the file', async () => {
    await app.until('list', `document.querySelectorAll('[data-file]').length > 0`);
    await app.type('#library-search', `file:"${epub.name}"`);
    await app.click(`[data-file="${epub.file}"] [aria-label^="More about"]`);
    await app.click('text=Delete file');
    await app.until('question', `document.body.innerText.includes('Recycle Bin')`);
    await app.shot('11-question.png');
    await app.click('text=Cancel');
    assert.ok(fs.existsSync(path.join(epub.folder, epub.name)));
  });
  await step('no book file was changed by the whole test', async () => { assert.deepEqual(snapshot(), before); return `${files.length} files compared by SHA-256`; });
  await step('no request left the computer', async () => {
    const outside = [...new Set(app.requests.filter((u) => /^(https?|wss?):/.test(u) && !/^https?:\/\/([a-z]+\.)?localhost(:\d+)?\//.test(u)))];
    assert.deepEqual(outside, []);
    return `${app.requests.length} requests, all inside the app`;
  });
  await step('no script errors', async () => { assert.deepEqual([...new Set(app.errors)], []); });
} finally { await app.stop(); }

function findLibrary() {
  const stack = [path.join(inTestdata(run), 'app')];
  while (stack.length) for (const e of fs.readdirSync(stack.pop(), { withFileTypes: true })) {
    const p = path.join(e.parentPath, e.name);
    if (e.isDirectory() && e.name !== 'books') stack.push(p); else if (e.name === 'library.json') return p;
  }
  throw new Error('library.json not found');
}
fs.writeFileSync(path.join(inTestdata(run), 'log.txt'), [...app.logs, ...app.errors].join('\n'));
const bad = results.filter((r) => r[1] !== 'ok').length;
console.log(bad ? `${bad} of ${results.length} FAILED` : `all ${results.length} passed`);
process.exit(bad ? 1 : 0);
