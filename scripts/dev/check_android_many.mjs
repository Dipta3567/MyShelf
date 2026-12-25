// Measures the real APK with the 10,000 generated books, on an emulator:
//   node scripts/dev/check_android_many.mjs
// Needs: the APK is installed with access to files, the app is new and open, and the books are in
// /sdcard/MyShelf/Many. The folder is chosen in the dialog of Android, as a person does it. The web view of an emulator can be asked from the PC; the one of a phone cannot.
import assert from 'node:assert/strict';
import path from 'node:path';
import { TESTDATA, sleep } from './driver.mjs';
import { Phone, adb } from './android.mjs';

const FOLDER = '/storage/emulated/0/MyShelf/Many';
const app = new Phone(path.join(TESTDATA, 'logs'));
const memory = () => app.memory();
const state = () => adb('shell', `cd ${FOLDER} && find . -type f -exec stat -c '%n %s %Y' {} + | sort | md5sum`);
let failed = 0;
const step = async (name, work) => {
  try { const note = await work(); console.log(`ok      ${name}${note ? `: ${note}` : ''}`); }
  catch (e) { failed++; console.log(`FAILED  ${name}: ${e.message.split('\n').slice(0, 4).join(' | ')}`); await app.shot(`android-failed-${failed}.png`).catch(() => {}); }
};
const before = state();
adb('logcat', '-c');
try {
  if (!process.argv.includes('again')) {
    app.empty(); await app.start();
    await app.choose('Many');
    const started = Date.now();
    await step('the first books are on the screen while the rest is still being read', async () => {
      await app.until('rows', `document.querySelectorAll('[data-file]').length > 3`, 90);
      return `after ${((Date.now() - started) / 1000).toFixed(1)} s`;
    });
    let most = 0;
    await step('all 10,000 books are listed, read and grouped', async () => {
      for (;;) {
        const s = await app.ask('status');
        most = Math.max(most, memory());
        if (s.status.stage === '' && (await app.ask('tabs')).all === 10000) break;
        assert.ok(Date.now() - started < 45 * 60_000, `still ${JSON.stringify(s.status)} after 45 minutes`);
        await sleep(5000);
      }
      return `${Math.round((Date.now() - started) / 1000)} s, at most ${most.toFixed(0)} MB`;
    });
  }
  await step('second start until the books are on the screen', async () => {
    const begin = Date.now(); await app.start();
    await app.until('rows', `document.querySelectorAll('[data-file]').length > 3`, 40);
    const time = (Date.now() - begin - 1000) / 1000; // the driver waits 1 s before it starts the app
    assert.ok(time < 5, `${time.toFixed(1)} s, the goal is 5 s`);
    return `${time.toFixed(1)} s`;
  });
  await step('looking for changes at the start', async () => {
    const begin = Date.now();
    await sleep(1500);
    await app.until('quiet', `window.__TAURI_INTERNALS__.invoke('library',{ask:{do:'status'}}).then(s => s.status.stage === '')`, 90);
    return `about ${((Date.now() - begin) / 1000).toFixed(0)} s, in the background`;
  });
  await step('memory while the library is open', async () => { await sleep(3000); const m = memory(); assert.ok(m < 350, `${m.toFixed(0)} MB, the goal is 350 MB`); return `${m.toFixed(0)} MB`; });
  await step('scrolling', async () => {
    const r = await app.eval(`(async () => {
      const box = [...document.querySelectorAll('*')].filter(e => e.scrollHeight > e.clientHeight * 5 && /auto|scroll/.test(getComputedStyle(e).overflowY))[0];
      if (!box) return null;
      const times = []; let last = performance.now();
      for (let i = 0; i < 240; i++) { box.scrollTop += 120; await new Promise(requestAnimationFrame); const now = performance.now(); times.push(now - last); last = now; }
      box.scrollTop = box.scrollHeight; await new Promise(r => setTimeout(r, 1500));
      times.sort((a, b) => a - b);
      const shown = document.querySelectorAll('[data-file]').length; box.scrollTop = 0;
      return { middle: times[120], slow: times[228], worst: times[239], shown };
    })()`);
    assert.ok(r?.shown > 0, 'a list that scrolls');
    assert.ok(r.worst < 1000, JSON.stringify(r));
    return `a picture every ${r.middle.toFixed(0)} ms, 95% within ${r.slow.toFixed(0)} ms, worst ${r.worst.toFixed(0)} ms`;
  });
  for (const group of ['book', 'author', 'size', 'chapters']) await step(`group by ${group}`, async () => {
    const value = await app.eval(`[...document.querySelector('select').options].map(o => o.value).find(v => v.startsWith('${group}'))`);
    const time = await app.eval(`(async () => { const s = document.querySelector('select'); const begin = performance.now(); Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, 'value').set.call(s, ${JSON.stringify(value)}); s.dispatchEvent(new Event('change', { bubbles: true })); while (!document.querySelector('[data-group]') && performance.now() - begin < 12000) await new Promise(requestAnimationFrame); return performance.now() - begin; })()`);
    await app.select('select', '');
    await app.until('books', `document.querySelectorAll('[data-file]').length > 3 && !document.querySelector('[data-group]')`);
    assert.ok(time < 1000, `${time.toFixed(0)} ms, the goal is 1 s`);
    return `${time.toFixed(0)} ms`;
  });
  await step('search', async () => {
    await app.eval(`document.querySelector('#library-search').focus()`);
    const begin = Date.now();
    await app.send('Input.insertText', { text: 'wexley' });
    await app.until('results', `(() => { const r = [...document.querySelectorAll('[data-file]')]; return r.length > 0 && r.every(e => /wexley/i.test(e.innerText)); })()`);
    const time = Date.now() - begin;
    assert.ok(time < 500, `${time} ms, the goal is 500 ms`);
    return `${time} ms from the last letter`;
  });
  await step('no book file was changed', async () => assert.equal(state(), before));
  await step('no crash', async () => assert.equal(app.crashes(), ''));
} catch (e) { failed++; console.log('FAILED ', e.message); await app.shot('android-failed-end.png').catch(() => {}); }
console.log(failed ? `${failed} FAILED` : 'all passed');
process.exit(failed ? 1 : 0);
