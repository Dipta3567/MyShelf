// Reads a normal EPUB and a PDF in the real program: pictures, GIF, film, sound, footnotes, Bangla, fonts, links.
//   node scripts/dev/check_normal.mjs <MyShelf.exe>
//   node scripts/dev/check_normal.mjs android          the APK that is installed on the emulator
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { App, TESTDATA, inTestdata, sleep } from './driver.mjs';

const phone = process.argv[2] === 'android';
const run = inTestdata(path.join(TESTDATA, phone ? 'normal-run-android' : 'normal-run'));
if (phone) { fs.rmSync(run, { recursive: true, force: true }); fs.mkdirSync(run); }
const { Phone, adb } = phone ? await import('./android.mjs') : {};
const app = phone ? new Phone(run) : App.prepare(process.argv[2], run);
const books = path.join(run, 'app', 'books'), there = '/storage/emulated/0/MyShelf/Normal';
const made = spawnSync('python', [path.join(import.meta.dirname, '../fixtures/normal_book.py'), books], { encoding: 'utf8' });
assert.equal(made.status, 0, made.stderr);

let failed = 0;
const step = async (name, work) => {
  try { const note = await work(); console.log(`ok      ${name}${note ? `: ${note}` : ''}`); }
  catch (e) { failed++; console.log(`FAILED  ${name}: ${e.message.split('\n').slice(0, 4).join(' | ')}`); await app.shot(`failed-${failed}.png`).catch(() => {}); }
};
const DOCS = `(document.querySelector('foliate-view')?.renderer?.getContents?.() ?? []).map(c => c.doc)`;
/** Something in the page of the book: `code` gets it as "e". */
const inBook = (css, code) => `(async () => { const d = ${DOCS}.find(d => d.querySelector(${JSON.stringify(css)})); const e = d?.querySelector(${JSON.stringify(css)}); return e ? await (async (e, d, w) => (${code}))(e, d, d.defaultView) : null; })()`;
const goto = (where) => app.eval(`document.querySelector('foliate-view').goTo(${JSON.stringify(where)}).then(() => true)`);
const open = async (name) => {
  const row = (await app.ask('rows', { view: {}, offset: 0, limit: 50 })).rows.find((r) => r.name === name);
  await app.click(`[data-file="${row.file}"]`);
  await app.window('reader');
  await app.until('the book', `document.querySelector('foliate-view')?.book?.sections?.length`, 40);
};
try {
  if (phone) { adb('shell', 'rm', '-rf', there); adb('shell', 'mkdir', '-p', '/storage/emulated/0/MyShelf'); adb('push', books, there); app.empty(); }
  await app.start();
  await app.until('first page', `document.body.innerText.includes('Add the folder with your books')`, 30);
  if (phone) await app.choose('Normal');
  else { await app.ask('add_root', { path: books, exclude: [] }); await app.eval(`location.href = location.origin + '/library'`); }
  await app.until('both books', `document.querySelectorAll('[data-file]').length === 2`, 60);
  await app.until('read', `window.__TAURI_INTERNALS__.invoke('library',{ask:{do:'status'}}).then(s => s.status.stage === '')`, 60);
  await step('covers in the library', async () => { const n = await app.until('covers', `[...document.querySelectorAll('[data-file] img')].filter(i => i.complete && i.naturalWidth > 0).length === 2 && 2`, 20); return `${n} pictures`; });
  await open('Normal.epub');
  await step('cover page made with SVG', async () => { await app.until('picture', inBook('#cover', `/^blob:/.test(e.getAttribute('xlink:href') ?? e.getAttribute('href')) && e.getBoundingClientRect().height > 50`)); await app.shot('cover.png'); });
  await goto('one.xhtml');
  await step('PNG, GIF and a picture inside the page', async () => {
    for (const [id, width] of [['png', 120], ['gif', 40], ['inline', 20]]) assert.equal(await app.until(id, inBook(`#${id}`, 'e.complete && e.naturalWidth')), width, id);
    await app.shot('chapter-1.png');
  });
  await step('the GIF moves', async () => {
    // The decoder of the browser counts the pictures in the file that the page really shows.
    assert.equal(await app.eval(inBook('#gif', `(async () => { const data = await (await fetch(e.src)).arrayBuffer(); const g = new ImageDecoder({ data, type: 'image/gif' }); await g.tracks.ready; return g.tracks.selectedTrack.frameCount; })()`)), 3);
  });
  await step('film plays', async () => assert.ok(await app.eval(inBook('#film', `(async () => { e.muted = true; await e.play(); await new Promise(r => setTimeout(r, 900)); e.pause(); return e.currentTime > 0.3 && e.videoWidth === 160; })()`))));
  await step('sound plays', async () => assert.ok(await app.eval(inBook('#tone', `(async () => { e.muted = true; await e.play(); await new Promise(r => setTimeout(r, 1000)); e.pause(); return e.currentTime > 0.1; })()`))));
  await step('style sheet, imported style sheet, background pictures', async () => {
    assert.deepEqual(await app.eval(inBook('.more', `[w.getComputedStyle(e).fontStyle, [...d.styleSheets].length > 0]`)), ['italic', true]);
    assert.match(await app.eval(inBook('.back', `w.getComputedStyle(e).backgroundImage`)), /^url\("blob:/);
    assert.match(await app.eval(inBook('#own', `e.getAttribute('style')`)), /blob:/);
  });
  await step('table, small letters above words, formula', async () => { for (const css of ['table td', 'ruby rt', 'math msup']) assert.ok(await app.eval(inBook(css, 'e.getBoundingClientRect().height > 0')), css); });
  await step('the footnote opens in a small window', async () => {
    await app.eval(inBook('#ref', `(e.dispatchEvent(new w.MouseEvent('click', { bubbles: true, cancelable: true })), true)`));
    await app.until('footnote', `[...document.querySelectorAll('foliate-view')].some(v => v.renderer?.getContents?.().some(c => c.doc?.body?.textContent.trim() === 'The words of the first footnote.'))`, 15);
    await sleep(700); await app.shot('footnote.png');
    await app.key('Escape'); await sleep(500);
  });
  await step('a link inside the book, and Bangla', async () => {
    await goto('one.xhtml');
    await app.until('link', inBook('#far', 'true'));
    await app.eval(inBook('#far', `(e.dispatchEvent(new w.MouseEvent('click', { bubbles: true, cancelable: true })), true)`));
    await app.until('chapter 2', `document.querySelector('foliate-view').lastLocation?.section?.current === 2 || document.querySelector('foliate-view').renderer.getContents().some(c => c.index === 2)`);
    assert.equal(await app.until('Bangla', inBook('#here', 'e.textContent')), 'নদীর ধারে একটি ছোট্ট গ্রাম ছিল। ক্ষুধার্ত শিশুরা স্কুলে যায়।');
    await app.shot('bangla.png');
    // A joined letter is narrower than its parts written one after the other.
    assert.ok(await app.eval(inBook('#here', `(() => { const wide = (t) => { const s = d.createElement('span'); s.textContent = t; e.append(s); const x = s.getBoundingClientRect().width; s.remove(); return x; }; return wide('ক্ষ') < wide('ক') + wide('ষ'); })()`)), 'joined letters');
  });
  await step('a middle click, Ctrl or Shift on a link to the internet opens no window', async () => {
    await goto('one.xhtml');
    await app.until('link', inBook('#web', 'true'));
    const before = (await app.pages()).length;
    for (const [button, modifiers] of [['middle', 0], ['left', 2], ['left', 8]]) {
      const at = await app.eval(inBook('#web', `(() => { const f = w.frameElement.getBoundingClientRect(), b = e.getClientRects()[0]; return { x: f.x + b.x + b.width / 2, y: f.y + b.y + b.height / 2 }; })()`));
      for (const type of ['mousePressed', 'mouseReleased']) await app.send('Input.dispatchMouseEvent', { type, ...at, button, clickCount: 1, modifiers });
      await sleep(1200);
      assert.equal((await app.pages()).length, before, `a window after ${button} ${modifiers}`);
      await app.shot(`link-${button}-${modifiers}.png`);
      await app.key('Escape'); await sleep(400);
    }
    assert.deepEqual(app.outside(), []);
  });
  await step('the font of the book is loaded', async () => assert.ok(await app.until('font', inBook('.bn', `(await d.fonts.load('16px "Own Bangla"', 'ক')).length > 0`), 10)));
  await app.closeWindow(); await app.window('library');
  await app.until('the list', `document.querySelectorAll('[data-file]').length === 2`);
  await step('PDF: pages, text', async () => {
    await open('Media.pdf');
    assert.equal(await app.eval(`document.querySelector('foliate-view').book.sections.length`), 3);
    await app.until('words', `${DOCS}.some(d => d.body.textContent.includes('Page 1 with media'))`, 30);
    await app.until('picture of the page', `${DOCS}.some(d => { const c = d.querySelector('canvas, img'); return c && (c.width || c.naturalWidth) > 100; })`, 20);
    await sleep(800); await app.shot('pdf.png');
    await app.closeWindow(); await app.window('library');
  });
  await step('no script errors, no request left the device', async () => { assert.deepEqual(app.errors, []); assert.deepEqual(app.outside(), []); });
} catch (e) { failed++; console.log('FAILED ', e.message); await app.shot('failed-end.png').catch(() => {}); } finally { await app.stop(); }
console.log(failed ? `${failed} FAILED` : 'all passed');
process.exit(failed ? 1 : 0);
