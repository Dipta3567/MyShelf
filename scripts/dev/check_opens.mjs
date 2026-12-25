// Starts the real EXE with one book after another, and checks that it is shown and that nothing goes out.
//   node scripts/dev/check_opens.mjs <MyShelf.exe> <book> [book...]
import path from 'node:path';
import { App, TESTDATA, sleep } from './driver.mjs';
const [, , exe, ...books] = process.argv;
let bad = 0;
for (const book of books) {
  const app = App.prepare(exe, path.join(TESTDATA, `opens-run-${path.extname(book).slice(1)}`));
  try {
    const ms = await app.start([path.resolve(book)]);
    await app.until('reader', `location.pathname.includes('reader') && !!document.querySelector('foliate-view')`, 40);
    await sleep(4000);
    const shot = await app.shot(`${path.extname(book).slice(1)}.png`);
    const outside = [...new Set(app.requests.filter((u) => /^(https?|wss?):/.test(u) && !/^https?:\/\/([a-z]+\.)?localhost(:\d+)?\//.test(u)))];
    if (outside.length || app.errors.length) bad++;
    console.log(path.basename(book), `${ms} ms`, 'requests outside:', outside, 'errors:', app.errors, 'security messages:', app.logs.filter((l) => /Content Security|Refused/i.test(l)), shot);
  } catch (e) { bad++; console.log(path.basename(book), 'FAILED', e.message, app.logs.slice(-8)); }
  finally { await app.stop(); }
}
process.exit(bad ? 1 : 0);
