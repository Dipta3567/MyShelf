// Proves Wi-Fi sync, backup and the reader's new settings in the real EXE, with generated books only:
//   node scripts/dev/check_sync.mjs <MyShelf.exe> <myshelf-tool.exe>
// The app allows one running copy, so the "PC" runs first, then an empty "phone" gets what it sent.
import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { App, TESTDATA, inTestdata, sleep } from './driver.mjs';

const [, , exe, tool] = process.argv;
process.env.MYSHELF_SYNC_ONLY_HERE = '1';
const manifest = JSON.parse(fs.readFileSync(path.join(TESTDATA, 'lib10k.manifest.json'), 'utf8'));
const chosen = manifest.filter((b) => b.ext === 'epub' && !b.damaged).slice(0, 3);
const message = path.join(TESTDATA, 'sync-message.json');
const answer = path.join(TESTDATA, 'sync-answer.json');
// Files of an earlier run would look like a result of this one.
for (const old of [message, answer]) fs.rmSync(inTestdata(old), { force: true });

let app; let failed = 0;
const step = async (name, work) => {
  try { const note = await work(); console.log(`ok      ${name}${note ? `: ${note}` : ''}`); }
  catch (e) { failed++; console.log(`FAILED  ${name}: ${e.message.split('\n').slice(0, 5).join(' | ')}`); await app?.shot(`failed-${failed}.png`).catch(() => {}); }
};
const device = async (name) => {
  app = App.prepare(exe, path.join(TESTDATA, name));
  const books = path.join(inTestdata(app.folder), 'app', 'books');
  for (const b of chosen) { const to = path.join(books, path.basename(b.path)); fs.mkdirSync(books, { recursive: true }); fs.copyFileSync(path.join(TESTDATA, 'lib10k', b.path), to); }
  await app.start();
  await app.until('first page', `document.body.innerText.includes('Add the folder with your books')`, 30);
  await app.ask('add_root', { path: books, exclude: [] });
  await app.until('books are read', `window.__TAURI_INTERNALS__.invoke('library',{ask:{do:'status'}}).then(async s => s.status.stage === '' && (await window.__TAURI_INTERNALS__.invoke('library',{ask:{do:'tabs'}})).all === 3)`, 60);
  await app.eval(`location.href = location.origin + '/library'`); await sleep(1500);
  await app.until('books on the screen', `document.querySelectorAll('[data-file]').length === 3`, 30);
};
const first = async () => { const rows = (await app.ask('rows', { view: {}, offset: 0, limit: 10 })).rows; return rows.find((r) => r.name === path.basename(chosen[0].path)); };
const configs = () => { const root = path.join(app.folder, 'app'); return fs.readdirSync(root, { recursive: true }).filter((f) => f.endsWith('config.json') && /[0-9a-f]{32}/.test(f)).map((f) => JSON.parse(fs.readFileSync(path.join(root, f), 'utf8'))).filter((c) => c.location); };
const openSync = async () => { await app.window('library'); await app.click('[aria-label="Settings Menu"]'); await app.click('text=Advanced Settings').catch(() => {}); await app.click('text=Wi-Fi Sync'); await app.until('sync window', `document.body.innerText.includes('Show a code on this device')`); };
const done = () => app.until('result', `document.querySelector('[role=alert]')?.innerText || document.body.innerText.includes('Both devices now know the same')`, 60).then((v) => assert.equal(v, true));

let place; let backup;
try {
  await device('sync-pc');
  await step('PC: reads a book and rates it', async () => {
    const row = await first();
    await app.click(`[data-file="${row.file}"]`);
    await app.window('reader');
    await app.until('book', `!!document.querySelector('foliate-view')?.renderer`, 30); await sleep(2500);
    for (let i = 0; i < 6; i++) { await app.key('ArrowRight'); await sleep(700); }
    await app.shot('reading.png');
    await sleep(2500); await app.closeWindow(); await app.window('library');
    await app.ask('rate', { files: [row.file], rating: 8 });
    await app.ask('tag', { files: [row.file], kind: 'tag', name: 'From the PC', on: true });
    place = configs()[0]?.location;
    assert.ok(place, 'the place is saved');
    return place;
  });
  await step('PC: sends everything with address and code', async () => {
    const other = spawn(tool, ['wait', message], { stdio: ['ignore', 'pipe', 'inherit'] });
    const [address, code] = (await new Promise((ok) => other.stdout.once('data', (d) => ok(String(d))))).trim().split(' ');
    await openSync();
    await app.shot('sync-choose.png');
    await app.click('text=Connect to the other device');
    await app.type('input[placeholder^="192.168"]', address);
    await app.type('input[placeholder^="XXXXX"]', code);
    await app.shot('sync-connect.png');
    await app.click('text=Connect');
    await done();
    await app.shot('sync-done.png');
    const sent = fs.readFileSync(message, 'utf8');
    assert.ok(!sent.includes('testdata') && !/filePath/.test(sent), 'no folder of this PC is sent');
    return `${sent.length} letters sent`;
  });
  await step('a wrong code is refused', async () => {
    const other = spawn(tool, ['wait', answer], { stdio: ['ignore', 'pipe', 'ignore'] });
    const [address] = (await new Promise((ok) => other.stdout.once('data', (d) => ok(String(d))))).trim().split(' ');
    await app.click('text=Sync another device'); await app.click('text=Connect to the other device');
    await app.type('input[placeholder^="192.168"]', address);
    await app.type('input[placeholder^="XXXXX"]', 'ABCDE-FGHJK-MNPQR-STVWX');
    await app.click('text=Connect');
    const said = await app.until('error', `document.querySelector('[role=alert]')?.innerText`, 60);
    other.kill();
    assert.ok(!fs.existsSync(answer), 'nothing was read');
    return said;
  });
  await step('PC: the backup contains the library', async () => {
    backup = await app.ask('export');
    assert.equal(Object.keys(backup.books).length > 0, true);
  });
  const pcErrors = app.errors; await app.stop(); await sleep(3000);

  await device('sync-phone');
  await step('phone: starts without progress', async () => { const row = await first(); assert.equal(row.rating ?? 0, 0); assert.equal(configs().length, 0); });
  await step('phone: shows a code and takes everything over', async () => {
    await openSync();
    await app.click('text=Show a code on this device');
    const [address, code] = JSON.parse(await app.until('code', `(() => { const d = [...document.querySelectorAll('dd')].map(e => e.innerText); return d.length === 2 && JSON.stringify(d) })()`, 20));
    assert.ok(address.startsWith('127.0.0.1:'), address);
    await app.shot('sync-code.png');
    await new Promise((ok, bad) => { const p = spawn(tool, ['call', address, code, message, answer], { stdio: 'inherit' }); p.once('exit', (c) => (c ? bad(new Error(`tool ended with ${c}`)) : ok())); });
    await done();
    await app.shot('sync-phone-done.png');
    const row = await first();
    assert.equal(row.rating, 8);
    const details = JSON.stringify(await app.ask('details', { file: row.file }));
    assert.ok(details.includes('From the PC'), 'the tag arrived');
    assert.equal(configs()[0]?.location, place, 'the place arrived');
  });
  await step('phone: the book opens at the place from the PC', async () => {
    await app.eval(`location.href = location.origin + '/library'`); await sleep(2000);
    const row = await first();
    await app.click(`[data-file="${row.file}"]`);
    await app.window('reader');
    await app.until('book', `!!document.querySelector('foliate-view')?.lastLocation?.cfi`, 30); await sleep(1500);
    const here = await app.eval(`document.querySelector('foliate-view').lastLocation.fraction`);
    const chapter = await app.eval(`document.querySelector('foliate-view').lastLocation.tocItem?.label ?? ''`);
    assert.match(chapter, /4/, `it opened at "${chapter}"`);
    await app.shot('phone-reading.png');
    await app.closeWindow();
    return `${chapter}, ${(here * 100).toFixed(1)} %`;
  });
  await step('no script errors', async () => assert.deepEqual([...pcErrors, ...app.errors], []));
  if (failed) console.log(app.logs.filter((l) => /^(error|warning)/.test(l)).slice(-15).join('\n'));
} catch (e) { failed++; console.log('FAILED ', e.message); } finally { await app?.stop(); }
console.log(failed ? `${failed} FAILED` : 'all passed');
process.exit(failed ? 1 : 0);
