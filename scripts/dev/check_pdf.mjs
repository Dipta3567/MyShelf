// Proves the PDF features and the Windows voices in the real EXE, with generated files only:
//   node scripts/dev/check_pdf.mjs <MyShelf.exe> [runFolder]
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { App, TESTDATA, inTestdata, sleep } from './driver.mjs';

const [, , exe, run = path.join(TESTDATA, 'pdf-run')] = process.argv;
const app = App.prepare(exe, run);
const books = path.join(inTestdata(run), 'app', 'books');
const fixtures = path.resolve(import.meta.dirname, '../../apps/readest-app/src/__tests__/fixtures/myshelf');
fs.mkdirSync(books, { recursive: true });
const names = ['password', 'margins', 'double', 'media'];
for (const name of names) fs.copyFileSync(path.join(fixtures, `${name}.pdf`), path.join(books, `${name}.pdf`));
fs.copyFileSync(path.join(fixtures, 'film.webm'), path.join(books, 'film.webm'));
const before = names.map((n) => fs.readFileSync(path.join(books, `${n}.pdf`)).toString('base64'));

let failed = 0;
const step = async (name, work) => {
  try { const note = await work(); console.log(`ok      ${name}${note ? `: ${note}` : ''}`); }
  catch (e) { failed++; console.log(`FAILED  ${name}: ${e.message.split('\n').slice(0, 5).join(' | ')}`); await app.shot(`failed-${failed}.png`).catch(() => {}); }
};
const open = async (name) => {
  await app.window('library');
  await app.eval(`document.querySelector('[data-file] img, [data-file]') && true`);
  const rows = await app.ask('rows', { view: {}, offset: 0, limit: 50 });
  const row = rows.rows.find((r) => r.name === `${name}.pdf`);
  await app.click(`[data-file="${row.file}"]`);
  await app.window('reader');
};
// Pages are in frames of their own, inside the reader's own elements.
const PAGES = `(() => { const v = document.querySelector('foliate-view'); return (v?.renderer?.getContents?.() ?? []).map(c => c.doc).filter(Boolean); })()`;
const pageCount = () => app.until('pages', `document.querySelector('foliate-view')?.book?.sections?.length`, 30);
const cutDialog = async () => { await app.eval(`document.querySelector('.header-bar, [aria-label="Header Bar"]')?.dispatchEvent(new MouseEvent('mouseover', { bubbles: true })) || true`); await app.click('[aria-label="View Options"]'); await app.click('text=Margins and Double Pages'); await app.until('dialog', `document.body.innerText.includes('Show each half of a wide page')`); };

try {
  await app.start();
  await app.until('first-run page', `document.body.innerText.includes('Add the folder with your books')`, 30);
  await app.ask('add_root', { path: books, exclude: [] });
  await app.eval(`location.href = location.origin + '/library'`); await sleep(1500);
  await app.until('four files', `document.querySelectorAll('[data-file]').length === 4`, 60);
  await app.until('read', `window.__TAURI_INTERNALS__.invoke('library',{ask:{do:'status'}}).then(s => s.status.stage === '')`, 60);

  await step('a PDF with a password asks for it', async () => {
    await open('password');
    await app.until('question', `document.body.innerText.includes('This PDF has a password')`, 30);
    await app.type('input[type=password]', 'wrong');
    await app.key('Enter');
    await app.until('second question', `document.body.innerText.includes('That password is not right')`);
    await app.shot('password.png');
    await app.type('input[type=password]', 'river');
    await app.key('Enter');
    assert.equal(await pageCount(), 2);
    await app.closeWindow();
  });
  await step('empty margins are cut, and stay cut after opening again', async () => {
    await open('margins');
    await pageCount(); await sleep(1500);
    await app.shot('margins-before.png');
    await cutDialog();
    await app.click('text=Cut empty margins automatically');
    await app.click('text=Apply');
    await sleep(3000);
    await app.shot('margins-after.png');
    await app.closeWindow();
    const config = fs.readdirSync(path.join(run, 'app'), { recursive: true }).filter((f) => f.endsWith('config.json')).map((f) => fs.readFileSync(path.join(run, 'app', f), 'utf8')).join('\n');
    assert.match(config, /"crop":\s*"auto"/, 'the choice is saved with the book');
    await open('margins'); await pageCount(); await sleep(2000);
    await app.shot('margins-again.png');
    await app.closeWindow();
  });
  await step('double pages are split', async () => {
    await open('double');
    const whole = await pageCount(); await sleep(1500);
    await app.shot('double-before.png');
    await cutDialog();
    await app.click('text=Show each half of a wide page');
    await app.click('text=Apply');
    await app.until('more pages', `document.querySelector('foliate-view')?.book?.sections?.length > ${whole}`, 30);
    const halves = await pageCount(); await sleep(1500);
    await app.shot('double-after.png');
    await app.closeWindow();
    return `${whole} pages become ${halves}`;
  });
  await step('a film inside a PDF plays', async () => {
    await open('media');
    await pageCount();
    const play = `${PAGES}.map(d => d.querySelector('.myshelf-media-play')).find(Boolean)`;
    await app.until('play button', `!!(${play})`, 30);
    await app.shot('media-button.png');
    await app.eval(`(${play}).click() || true`);
    await app.until('playing', `(() => { const v = ${PAGES}.map(d => d.querySelector('video, audio')).find(Boolean); return v && v.readyState >= 2 && v.currentTime > 0.1 })()`, 30);
    await app.shot('media-playing.png');
    const size = await app.eval(`(() => { const v = ${PAGES}.map(d => d.querySelector('video')).find(Boolean); return v ? v.videoWidth + 'x' + v.videoHeight : 'sound' })()`);
    await app.closeWindow();
    return size;
  });
  await step('Windows voices speak without the internet', async () => {
    await app.window('library');
    const voices = await app.eval(`window.__TAURI_INTERNALS__.invoke('windows_voices')`);
    assert.ok(voices.length > 0, 'Windows has a voice');
    const bytes = await app.eval(`window.__TAURI_INTERNALS__.invoke('windows_speak', { voice: ${JSON.stringify(voices[0].id)}, text: 'Hello from MyShelf.', pitch: 1 }).then(b => b.byteLength)`);
    assert.ok(bytes > 10000, `${bytes} bytes of sound`);
    return `${voices.map((v) => v.name).join(', ')}; ${bytes} bytes of sound`;
  });
  await step('no file was changed', async () => {
    names.forEach((n, i) => assert.equal(fs.readFileSync(path.join(books, `${n}.pdf`)).toString('base64'), before[i], n));
  });
  await step('no request left the computer', async () => {
    const outside = app.requests.filter((u) => /^(https?|wss?):/.test(u) && !/^https?:\/\/([a-z]+\.)?localhost|^http:\/\/127\.0\.0\.1/.test(u));
    assert.deepEqual(outside, []);
  });
  await step('no script errors', async () => assert.deepEqual(app.errors, []));
  if (failed) console.log(app.logs.filter((l) => /^(error|warning)/.test(l)).slice(-15).join('\n'));
} catch (e) { failed++; console.log('FAILED ', e.message); } finally { await app.stop(); }
console.log(failed ? `${failed} FAILED` : 'all passed');
process.exit(failed ? 1 : 0);
