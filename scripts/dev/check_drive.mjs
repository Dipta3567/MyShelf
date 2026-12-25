// A drive that comes and goes, in the real program:  node scripts/dev/check_drive.mjs <MyShelf.exe>
// The whole book folder vanishes and comes back, which is what the program sees when a drive is
// unplugged. No real drive is touched. It does not show that Windows recognises a USB drive: that
// needs a real one, or a virtual one, which needs administrator rights.
import assert from 'node:assert/strict';
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { App, TESTDATA, inTestdata, sleep } from './driver.mjs';

const run = inTestdata(path.join(TESTDATA, 'drive-run'));
const app = App.prepare(process.argv[2], run);
const [mine, other] = ['mine', 'other'].map((n) => path.join(run, n));
const manifest = JSON.parse(fs.readFileSync(path.join(TESTDATA, 'lib10k.manifest.json'), 'utf8')).filter((b) => !b.damaged && b.kind === 'original');
const fill = (disk, list) => list.forEach((b, i) => { const to = path.join(disk, 'Novels', `${i} ${path.basename(b.path)}`); fs.mkdirSync(path.dirname(to), { recursive: true }); fs.copyFileSync(path.join(TESTDATA, 'lib10k', b.path), to); });
const many = 1500;
fill(mine, manifest.slice(0, many)); fill(other, manifest.slice(many, many + 40));

const place = path.join(run, 'app', 'drive', 'Novels');
fs.mkdirSync(path.dirname(place));
/** A file that is just being read cannot be moved, so this tries for a moment. */
const move = async (from, to) => { for (let i = 0; ; i++) try { fs.renameSync(from, to); return; } catch (e) { if (i > 400) throw e; await sleep(20); } };
const plug = (disk) => move(path.join(disk, 'Novels'), place);
const unplug = (disk) => move(place, path.join(disk, 'Novels'));
const state = (disk) => crypto.createHash('sha256').update(fs.readdirSync(disk, { recursive: true, withFileTypes: true }).filter((e) => e.isFile()).map((e) => { const s = fs.statSync(path.join(e.parentPath, e.name)); return `${e.name} ${s.size} ${s.mtimeMs}`; }).sort().join('\n')).digest('hex');
const before = [state(mine), state(other)];

let failed = 0;
const step = async (name, work) => {
  try { const note = await work(); console.log(`ok      ${name}${note ? `: ${note}` : ''}`); }
  catch (e) { failed++; await app.shot(`failed-${failed}.png`).catch(() => {}); console.log(`FAILED  ${name}: ${e.message.split('\n').slice(0, 5).join(' | ')}`); }
};
const status = () => app.ask('status');
const idle = async (seconds = 60) => { await sleep(1000); await app.until('quiet', `window.__TAURI_INTERNALS__.invoke('library',{ask:{do:'status'}}).then(s => s.status.stage === '')`, seconds); };
const rows = async () => { const all = []; for (let part; !part || part.length === 500; all.push(...part)) part = (await app.ask('rows', { view: {}, offset: all.length, limit: 500 })).rows; return all; };
const states = async () => (await rows()).reduce((n, r) => ({ ...n, [r.state]: (n[r.state] ?? 0) + 1 }), {});
const deleted = async () => (await app.ask('changes', { filter: { kind: 'deleted' }, offset: 0, limit: 50 })).length;
const refresh = async () => { await app.ask('scan'); await sleep(800); await idle(); };

try {
  await plug(mine);
  await app.start();
  await app.until('first page', `document.body.innerText.includes('Add the folder with your books')`, 30);
  await app.ask('add_root', { path: place, exclude: [] });
  await app.eval(`location.href = location.origin + '/library'`);
  await step('unplugged in the middle of the first scan', async () => {
    await app.until('some books are read', `window.__TAURI_INTERNALS__.invoke('library',{ask:{do:'status'}}).then(s => s.status.stage !== '' && s.status.stage !== 'files')`, 40);
    const s = (await status()).status;
    await unplug(mine);
    await refresh();
    const now = await states();
    assert.equal(await deleted(), 0);
    assert.equal(now.deleted ?? 0, 0);
    return `at stage "${s.stage}" ${JSON.stringify(s).slice(0, 120)}; afterwards ${JSON.stringify(now)}, 0 deleted`;
  });
  await step('plugged in again: the scan goes on and finishes', async () => {
    await plug(mine);
    await sleep(6000); await idle(90); await refresh();
    const all = await rows();
    const bad = all.filter((r) => r.health !== 'ok');
    assert.equal(all.length, many);
    assert.ok(all.every((r) => r.state === 'present'), JSON.stringify(await states()));
    assert.equal(bad.length, 0, `${bad.length} books are called damaged because the drive was away, for example ${JSON.stringify(bad[0])}`);
    return `${all.length} books present, none called damaged`;
  });
  let book;
  await step('unplugged while a book is open', async () => {
    book = (await rows()).find((r) => r.format === 'epub' && r.chapters >= 10);
    await app.type('#library-search', `file:"${book.name}"`);
    await app.click(`[data-file="${book.file}"]`);
    await app.window('reader');
    await app.until('reader', `!!document.querySelector('foliate-view')`, 30);
    await sleep(2000);
    for (let i = 0; i < 4; i++) { await app.key('ArrowRight'); await sleep(400); }
    await unplug(mine);
    for (let i = 0; i < 6; i++) { await app.key('ArrowRight'); await sleep(400); }
    await sleep(2000);
    await app.shot('reading-without-drive.png');
    await app.closeWindow();
    await app.window('library');
    const now = (await app.ask('files', { files: [book.file] }))[0];
    assert.ok(now.fraction > 0);
    book = now;
    return `program still runs, progress kept: ${(now.fraction * 100).toFixed(1)} %`;
  });
  await step('"Refresh" while it is away: nothing counts as deleted', async () => {
    await refresh();
    const now = await states();
    assert.deepEqual(now, { away: many });
    assert.equal(await deleted(), 0);
    await app.shot('away.png');
    return JSON.stringify(now);
  });
  await step('opening a book of the missing drive gives a clear message', async () => {
    await assert.rejects(app.ask('open', { file: book.file }), /Connect the drive/);
  });
  await step('another drive is in the same place: its books are not taken', async () => {
    await plug(other);
    await refresh();
    const now = await states();
    assert.equal((await rows()).length, many, 'no strange books in the list');
    assert.equal(now.deleted ?? 0, 0);
    assert.equal(await deleted(), 0);
    await unplug(other);
    return JSON.stringify(now);
  });
  await step('away while the program is closed: starts normally, nothing deleted', async () => {
    await app.stop(); await sleep(2000);
    await app.start(); await sleep(3000); await idle();
    const now = await states();
    assert.deepEqual(now, { away: many });
    assert.equal(await deleted(), 0);
  });
  await step('back: everything is there, no new full scan, progress kept', async () => {
    await plug(mine);
    const begin = Date.now();
    await app.until('present', `window.__TAURI_INTERNALS__.invoke('library',{ask:{do:'rows',view:{},offset:0,limit:500}}).then(r => r.rows.every(x => x.state === 'present'))`, 40);
    const now = (await app.ask('files', { files: [book.file] }))[0];
    assert.equal(now.fraction, book.fraction);
    return `after ${((Date.now() - begin) / 1000).toFixed(1)} s without pressing anything`;
  });
  await unplug(mine);
  await step('nothing was written to either drive', async () => assert.deepEqual([state(mine), state(other)], before));
  await step('no request left the computer', async () => assert.deepEqual(app.outside(), []));
  await step('no script errors', async () => assert.deepEqual([...new Set(app.errors)], []));
} catch (e) { failed++; console.log('FAILED ', e.message); await app.shot('failed-end.png').catch(() => {}); } finally { await app.stop(); }
console.log(failed ? `${failed} FAILED` : 'all passed');
process.exit(failed ? 1 : 0);
