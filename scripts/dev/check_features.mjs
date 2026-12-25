// Proves the newer features in the real EXE, with generated books only:
//   node scripts/dev/check_features.mjs <MyShelf.exe> [runFolder]
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { App, TESTDATA, inTestdata, sleep } from './driver.mjs';

const [, , exe, run = path.join(TESTDATA, 'features-run')] = process.argv;
const app = App.prepare(exe, run, { globalViewSettings: { animated: true } });
const books = path.join(inTestdata(run), 'app', 'books');
const made = spawnSync('python', [path.join(import.meta.dirname, '../fixtures/other_books.py'), books], { encoding: 'utf8' });
assert.equal(made.status, 0, made.stderr);
const names = fs.readdirSync(books);
const hash = (name) => crypto.createHash('sha256').update(fs.readFileSync(path.join(books, name))).digest('hex');
const before = names.map(hash);

let failed = 0;
const step = async (name, work) => {
  try { const note = await work(); console.log(`ok      ${name}${note ? `: ${note}` : ''}`); }
  catch (e) { failed++; console.log(`FAILED  ${name}: ${e.message.split('\n').slice(0, 5).join(' | ')}`); await app.shot(`failed-${failed}.png`).catch(() => {}); }
};
const rows = async (view = {}) => (await app.ask('rows', { view, offset: 0, limit: 100 })).rows;
const row = async (name) => (await rows()).find((r) => r.name === name);
const idle = () => app.until('idle', `window.__TAURI_INTERNALS__.invoke('library',{ask:{do:'status'}}).then(s => s.status.stage === '')`, 60);
const library = async () => { await app.eval(`location.href = location.origin + '/library'`); await sleep(800); await app.until('library', `document.querySelectorAll('[data-file]').length > 0`, 30); await sleep(400); };
const open = async (name) => { const r = await row(name); await app.click(`[data-file="${r.file}"]`); await app.window('reader'); await app.until(`${name} is open`, `document.querySelector('foliate-view')?.renderer?.getContents?.()?.length > 0`, 40); await sleep(800); };
const TEXT = `(() => { const v = document.querySelector('foliate-view'); return (v?.renderer?.getContents?.() ?? []).map(c => c.doc?.body?.textContent ?? '').join(' '); })()`;
const says = (text) => app.until(`"${text}"`, `document.body.innerText.includes(${JSON.stringify(text)})`, 20);
const viewMenu = async (entry) => { await app.click('[aria-label="View Menu"]'); await app.click(`text=${entry}`); };

try {
  await app.start();
  await app.until('first-run page', `document.body.innerText.includes('Add the folder with your books')`, 30);
  await app.ask('add_root', { path: books, exclude: [] });
  await app.until('all files', `window.__TAURI_INTERNALS__.invoke('library',{ask:{do:'tabs'}}).then(t => t.all === ${names.length})`, 60);
  await idle();
  await library();

  await step('every format is in the list, with its chapters', async () => {
    const list = await rows();
    assert.equal(list.length, names.length);
    for (const r of list.filter((r) => r.title.startsWith('Lamp') || r.name.startsWith('Lamp'))) assert.equal(`${r.name}: ${r.chapters} ${r.health}`, `${r.name}: 3 ok`);
    await app.shot('1-library.png');
    return list.map((r) => r.format).join(', ');
  });
  for (const name of names.filter((n) => n.startsWith('Lamp') || n.startsWith('Comic')))
    await step(`${name} opens in the reader`, async () => {
      await open(name);
      if (!name.startsWith('Comic')) await app.until('its text', `${TEXT}.includes('quiet harbour wall')`, 20);
      await app.shot(`2-${name}.png`);
      await app.closeWindow();
      await app.window('library');
    });
  await step('a book cannot reach the internet', async () => {
    await open('Curious.epub');
    await app.until('its text', `${TEXT}.includes('quiet harbour wall')`);
    await sleep(3000);
    const left = await app.eval(`(() => { const v = document.querySelector('foliate-view'); return v.renderer.getContents().map(c => c.doc.documentElement.outerHTML).join(' ').match(/(?:url\\(|@import|<link[^>]*)[^;)>]*(?:example\\.com|googleapis|jsdelivr|cdnjs)[^;)>]*/g) })()`);
    assert.equal(left, null);
    await app.shot('3-curious.png');
    await app.closeWindow(); await app.window('library');
  });
  await step('page overview: small pages, and a click goes there', async () => {
    await open('Garden.epub');
    const where = () => app.eval(`document.querySelector('foliate-view').lastLocation?.fraction ?? 0`);
    const start = await where();
    await app.eval(`document.querySelector('[aria-label="Header Bar"]')?.dispatchEvent(new MouseEvent('mouseover', { bubbles: true })) || true`);
    await app.click('[aria-label="View Options"]');
    await app.click('text=Page Overview');
    await app.until('small pages', `document.querySelectorAll('foliate-view').length >= 5`, 20);
    await sleep(2500);
    await app.shot('4-overview.png');
    const parts = await app.eval(`[...document.querySelectorAll('button')].map(b => parseFloat((b.ariaLabel ?? '').match(/^([\\d.]+)% ·/)?.[1])).filter(Number.isFinite)`);
    assert.ok(parts.length >= 4 && parts.at(-1) - parts[0] > 10, `whole pages, not single lines: ${parts}`);
    await app.eval(`(() => { const all = [...document.querySelectorAll('dialog button, [role=dialog] button, .modal button')].filter(b => /^\\d/.test(b.ariaLabel ?? '')); all.at(-1).click(); return all.length; })()`);
    await app.until('closed', `document.querySelectorAll('foliate-view').length === 1`, 10);
    await sleep(1000);
    const end = await where();
    assert.ok(end > start, `${start} -> ${end}`);
    await app.closeWindow(); await app.window('library');
    return `${start.toFixed(2)} -> ${end.toFixed(2)}`;
  });
  await step('my own picture as cover', async () => {
    await library();
    const r = await row('Garden.epub');
    await app.click(`[data-file="${r.file}"] [aria-label^="More about"]`);
    await app.click('text=About this book');
    await app.click('text=Change the cover');
    await app.eval(`(async () => { const c = document.createElement('canvas'); c.width = 400; c.height = 600; const x = c.getContext('2d'); x.fillStyle = '#c02060'; x.fillRect(0, 0, 400, 600); const b = await new Promise(r => c.toBlob(r)); const d = new DataTransfer(); d.items.add(new File([b], 'c.png', { type: 'image/png' })); const i = [...document.querySelectorAll('input[type=file]')].find(i => i.accept === 'image/*'); i.files = d.files; i.dispatchEvent(new Event('change', { bubbles: true })); return true; })()`);
    await app.until('new cover on the screen', `[...document.querySelectorAll('img')].some(i => /-own/.test(decodeURIComponent(i.src)) && i.complete && i.naturalWidth > 0)`, 15);
    await app.shot('5-cover.png');
    assert.ok((await row('Garden.epub')).own_cover > 0);
    await library();
  });
  await step('my own column: groups and search', async () => {
    const list = await rows();
    await app.ask('column', { files: list.filter((r) => /^Lamp/.test(r.name)).map((r) => r.file), name: 'Lent to', value: 'Rina' });
    await library();
    await app.until('column in the list of groups', `[...document.querySelector('select').options].some(o => o.value === 'column:Lent to')`);
    await app.select('select', 'column:Lent to');
    await app.until('groups', `document.querySelectorAll('[data-group]').length >= 1 && document.body.innerText.includes('Rina')`);
    await app.shot('6-column.png');
    await viewMenu('Groups as rows of covers'); await app.key('Escape'); await sleep(1200);
    await app.shot('7-rows.png');
    await viewMenu('Groups as rows of covers'); await app.key('Escape');
    await app.select('select', '');
  });
  await step('notes and reviews of all books', async () => {
    const r = await row('Garden.epub');
    await app.ask('review', { content: r.content, review: 'Quiet and lovely. The marigold chapter is the best.' });
    await library();
    await viewMenu('Notes of all books');
    await says('The marigold chapter is the best');
    await app.type('[aria-label="Search notes"]', 'nothing like this');
    await says('Nothing was found');
    await app.type('[aria-label="Search notes"]', 'marigold');
    await says('The marigold chapter is the best');
    await app.shot('8-notes.png');
    await library();
  });
  await step('search inside all books', async () => {
    await app.ask('text_switch', { on: true });
    await app.until('index', `window.__TAURI_INTERNALS__.invoke('library',{ask:{do:'text_status'}}).then(s => s.done > 0 && s.done === s.total)`, 60);
    await library();
    await app.eval(`(() => { const b = [...document.querySelectorAll('button')].find(b => (b.innerText || b.ariaLabel || '').includes('Search inside books')); b.click(); return true; })()`);
    await app.type('[aria-label="Words to look for"]', 'marigold');
    await app.key('Enter');
    await app.until('result', `document.querySelectorAll('[data-found]').length === 1`);
    await app.shot('9-search.png');
    await library();
  });
  await step('kids mode shows one collection and nothing else', async () => {
    const list = await rows();
    await app.ask('tag', { files: list.filter((r) => /Garden|Comic/.test(r.name)).map((r) => r.file), kind: 'collection', name: 'Kids', on: true });
    await library();
    await viewMenu('Library settings');
    await says('Kids mode');
    await app.click('text=Start kids mode');
    await says('My Books');
    await sleep(800);
    await app.shot('10-kids.png');
    assert.ok(!(await app.eval(`!!document.querySelector('#library-search, [aria-label="View Menu"], [aria-label="Settings Menu"]')`)), 'no search and no menus');
    assert.ok(!(await app.text()).includes('Lamp'), 'only the chosen books');
    await app.eval(`location.reload()`); await sleep(2500);
    await says('My Books');
    await app.click('[aria-label="Leave kids mode"]');
    const [, a, b] = (await app.until('sum', `(document.body.innerText.match(/how much is (\\d+) × (\\d+)/) || null)`)).map(Number);
    await app.eval(`(() => { const i = [...document.querySelectorAll('input')].find(i => i.getClientRects().length); i.focus(); return true; })()`);
    await app.send('Input.insertText', { text: `${a * b}` });
    await app.click('text=Leave');
    await app.until('normal library', `!!document.querySelector('#library-search')`);
  });
  await step('a bundle holds the chosen books', async () => {
    const list = (await rows()).filter((r) => /Garden|Lamp.txt/.test(r.name));
    // The folder of the portable copy is its own. Any other one has to be chosen in the dialog.
    const own = path.join(run, 'app', 'out');
    fs.mkdirSync(own);
    const file = await app.ask('bundle', { files: list.map((r) => r.file), folder: own, name: 'For my phone' });
    assert.ok(fs.statSync(file).size > 2000);
    let refused = '';
    await app.ask('bundle', { files: list.map((r) => r.file), folder: path.join(TESTDATA, 'logs'), name: 'No' }).catch((e) => { refused = e.message; });
    assert.match(refused, /not chosen/, 'only into a folder that I chose');
  });
  await step('reading aloud with a voice of Windows; sound can be encoded', async () => {
    await open('Garden.epub');
    await app.eval(`(() => { const b = [...document.querySelectorAll('button')].find(b => b.ariaLabel === 'Speak'); b.click(); return true; })()`);
    await app.until('speaking', `[...document.querySelectorAll('button')].some(b => /Pause/.test(b.ariaLabel ?? ''))`, 30);
    // The clock of the small player moves only while sound is played. 12 seconds are several
    // sentences: the program once crashed when the second one began. The book opens where it was
    // left, so the clock does not begin at 0.
    const CLOCK = `(() => { const m = document.body.innerText.match(/Chapter \\d+ · (\\d+):(\\d\\d) ·/); return m && m[1] * 60 + +m[2]; })()`;
    await sleep(3000);
    const begin = await app.eval(CLOCK);
    assert.equal(typeof begin, 'number', 'the player shows a clock');
    await app.until('the clock moves 12 seconds', `${CLOCK} >= ${begin + 12}`, 45);
    await app.shot('11-speak.png');
    const aac = await app.eval(`AudioEncoder.isConfigSupported({ codec: 'mp4a.40.2', sampleRate: 44100, numberOfChannels: 1, bitrate: 96000, aac: { format: 'adts' } }).then(s => s.supported)`);
    await app.closeWindow(); await app.window('library');
    return `AAC ${aac ? 'yes' : 'no, WAV is used'}`;
  });
  // The window of the book that was read aloud is a small library now, with a player at the bottom.
  // This also proves that the player does not lie over the menu.
  await step('Light mode: nothing moves, also in an open book, and back again', async () => {
    const moving = `({ light: document.documentElement.dataset.light, turn: getComputedStyle(document.querySelector('button')).transitionDuration })`;
    const inBook = async () => { await open('Garden.epub'); const moves = await app.eval(`document.querySelector('foliate-view').renderer.hasAttribute('animated')`); await app.closeWindow(); await app.window('library'); return moves; };
    const choose = async (mode) => { await viewMenu('Library settings'); await app.until('the choice', `document.querySelector('[role=dialog] select, dialog select, .modal select') !== null`); await app.select('[role=dialog] select, dialog select, .modal select', mode); await app.until(`light is ${mode}`, `window.__TAURI_INTERNALS__.invoke('library',{ask:{do:'light'}}).then(l => l.mode === '${mode}' && document.documentElement.dataset.light === String(l.on))`); await app.shot(`12-light-${mode}.png`); await library(); };
    // On Windows pages do not move unless I switch it on, which this copy does from the start.
    const device = await app.ask('light');
    await choose('on');
    const on = { ...(await app.eval(moving)), book: await inBook() };
    await choose('off');
    const off = { ...(await app.eval(moving)), book: await inBook() };
    await choose('auto');
    assert.deepEqual([on.light, on.book, off.light, off.book], ['true', false, 'false', true]);
    assert.ok(parseFloat(on.turn) < 0.001, `a button still moves: ${on.turn}`);
    return `this device is ${device.weak ? 'weak' : 'not weak'}`;
  });
  await step('no book file was changed', async () => names.forEach((n, i) => assert.equal(hash(n), before[i], n)));
  await step('no request left the computer', async () => {
    await sleep(500);
    assert.deepEqual(app.outside(), []);
    return `${app.stopped.length} stopped by the app's own rules`;
  });
  await step('no script errors', async () => assert.deepEqual(app.errors, []));
  if (failed) console.log(app.logs.filter((l) => /^(error|warning)/.test(l)).slice(-15).join('\n'));
} catch (e) { failed++; console.log('FAILED ', e.message); await app.shot('failed-end.png').catch(() => {}); } finally { await app.stop(); }
console.log(failed ? `${failed} FAILED` : 'all passed');
process.exit(failed ? 1 : 0);
