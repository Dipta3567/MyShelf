// Installs MyShelf-setup.exe for real, uses the installed program with generated books, uninstalls it,
// compares Windows with the time before, and removes the data that this run made:
//   node scripts/dev/check_installer.mjs <MyShelf-setup.exe>
// Run it in a normal PowerShell window, not as administrator. It stops at once if MyShelf is already
// installed or has data on this PC. The program runs on an invisible desktop.
import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { App, TESTDATA, inTestdata, sleep } from './driver.mjs';

const setup = path.resolve(process.argv[2]);
if (!fs.existsSync(setup)) { console.log(`STOPPED: ${setup} does not exist`); process.exit(2); }
const { LOCALAPPDATA, APPDATA, USERPROFILE } = process.env;
const place = path.join(LOCALAPPDATA, 'MyShelf');
const data = [path.join(APPDATA, 'com.myshelf.reader'), path.join(LOCALAPPDATA, 'com.myshelf.reader')];
const links = [path.join(APPDATA, 'Microsoft/Windows/Start Menu/Programs/MyShelf.lnk'), path.join(USERPROFILE, 'Desktop/MyShelf.lnk')];
const UNINSTALL = 'HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\MyShelf';
const TYPES = ['epub', 'mobi', 'azw', 'azw3', 'fb2', 'cbz', 'pdf', 'txt', 'md', 'rbooks'];

const run = inTestdata(path.join(TESTDATA, 'installer-run'));
fs.rmSync(run, { recursive: true, force: true, maxRetries: 20, retryDelay: 250 });
// The worst place for my books: the folder of the program itself. (Any other folder must be chosen in a
// dialog, and a script cannot do that.) `given` is an ordinary folder.
const mine = path.join(place, 'my books'), given = path.join(run, 'given');
fs.mkdirSync(run, { recursive: true });

const reg = (...args) => { const r = spawnSync('reg', args, { encoding: 'utf8', maxBuffer: 1 << 28 }); return r.status === 0 ? r.stdout : ''; };
/** What Windows knows for this person about programs and file types, as lines. */
const windowsNow = () => {
  const lines = [], file = path.join(run, 'export.reg');
  for (const key of ['HKCU\\Software\\Classes', 'HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall', 'HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run', 'HKCU\\Software\\RegisteredApplications', 'HKCU\\Software\\MyShelf']) {
    fs.rmSync(file, { force: true });
    if (spawnSync('reg', ['export', key, file, '/y']).status !== 0) continue; // there is no such key
    let at = '';
    for (const line of fs.readFileSync(file, 'utf16le').replaceAll('\\\r\n  ', '').split('\r\n')) {
      if (line.startsWith('[')) at = line.slice(1, -1);
      // Windows writes its own diary there.
      if (line && at && !at.includes('\\Classes\\Local Settings')) lines.push(line.startsWith('[') ? at : `${at} | ${line.replace(/\\(["\\])/g, '$1')}`);
    }
  }
  assert.ok(lines.length > 100, 'the registry could not be read');
  return new Set(lines);
};
const files = (folder) => !fs.existsSync(folder) ? {} : Object.fromEntries(fs.readdirSync(folder, { recursive: true, withFileTypes: true }).filter((f) => f.isFile())
  .map((f) => path.join(f.parentPath, f.name)).map((f) => [path.relative(folder, f), `${crypto.createHash('sha256').update(fs.readFileSync(f)).digest('hex')} ${fs.statSync(f).mtimeMs}`]));
const standard = (type) => /REG_SZ\s+(\S.*)/.exec(reg('query', `HKCU\\Software\\Classes\\.${type}`, '/ve'))?.[1].trim() ?? '';

let failed = 0;
const step = async (name, work) => {
  try { const note = await work(); console.log(`ok     ${name}${note ? `: ${note}` : ''}`); }
  catch (e) { failed++; console.log(`FAILED ${name}: ${e.message.split('\n').slice(0, 12).join(' | ')}`); }
};
const until = async (what, test, seconds = 90) => { for (let i = 0; i < seconds * 4; i++) { if (test()) return; await sleep(250); } throw new Error(`waited ${seconds} s for: ${what}`); };

// Nothing of the person at this PC may be in the way.
for (const there of [place, ...data, ...links]) if (fs.existsSync(there)) { console.log(`STOPPED: ${there} exists already`); process.exit(2); }
if (reg('query', UNINSTALL) || reg('query', 'HKCU\\Software\\MyShelf')) { console.log('STOPPED: MyShelf is already installed'); process.exit(2); }

const before = windowsNow(), types = Object.fromEntries(TYPES.map((t) => [t, standard(t)]));
const machine = reg('query', 'HKLM\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall');
console.log(`standard programs before: ${JSON.stringify(types)}`);
let booksBefore, app;
try {
  await step('no administrator rights: this window has none, and the installer asks for none', async () => {
    const groups = execFileSync('whoami', ['/groups'], { encoding: 'utf8' });
    assert.ok(groups.includes('S-1-16-8192'), 'this window does not run with normal rights');
    const asks = /requestedExecutionLevel[^>]*level="(\w+)"/.exec(fs.readFileSync(setup, 'latin1'))?.[1];
    assert.equal(asks, 'asInvoker');
    return `normal rights, "${asks}"`;
  });
  await step('installs', async () => {
    const started = Date.now();
    const r = spawnSync(setup, ['/S'], { timeout: 180_000 });
    assert.equal(r.status, 0, `${r.error ?? r.status}`);
    assert.ok(fs.existsSync(path.join(place, 'myshelf.exe')));
    return `${place}, ${Date.now() - started} ms, ${Object.keys(files(place)).length} files`;
  });
  await step('is in the list of installed programs of this person only', async () => {
    assert.ok(reg('query', UNINSTALL).includes('MyShelf'));
    assert.equal(reg('query', 'HKLM\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall'), machine);
    return links.filter((l) => fs.existsSync(l)).map((l) => path.basename(path.dirname(l))).join(', ');
  });
  await step('no helper for the Explorer', async () => {
    assert.deepEqual(Object.keys(files(place)).filter((f) => /thumbnail/i.test(f)), []);
    const added = [...windowsNow()].filter((l) => !before.has(l));
    assert.deepEqual(added.filter((l) => /InprocServer32|ShellEx/i.test(l)), []);
  });
  await step('file types of other programs stay with them', async () => {
    const now = Object.fromEntries(TYPES.map((t) => [t, standard(t)]));
    for (const t of TYPES) if (types[t] || ['pdf', 'txt', 'md'].includes(t)) assert.equal(now[t], types[t], t);
    return JSON.stringify(now);
  });

  const r = spawnSync('python', [path.join(import.meta.dirname, '../fixtures/normal_book.py'), given], { encoding: 'utf8' });
  assert.equal(r.status, 0, r.stderr);
  fs.cpSync(given, mine, { recursive: true });
  booksBefore = { ...files(mine), ...Object.fromEntries(Object.entries(files(given)).map(([k, v]) => [`given/${k}`, v])) };
  app = new App(run);
  app.other = path.join(place, 'myshelf.exe');
  await step('the installed program starts and lists the books', async () => {
    const ms = await app.start();
    await app.until('first page', `document.body.innerText.includes('Add the folder with your books')`, 40);
    await app.ask('add_root', { path: mine, exclude: [] });
    await app.until('the books', `window.__TAURI_INTERNALS__.invoke('library',{ask:{do:'status'}}).then(s => s.status.stage === '')`, 60);
    const all = Object.keys(files(mine)).length;
    await app.until('all books', `window.__TAURI_INTERNALS__.invoke('library',{ask:{do:'tabs'}}).then(t => t.all === ${all})`, 60);
    await app.stop(); await sleep(1500);
    return `${ms} ms, ${all} books, data in ${data.filter((d) => fs.existsSync(d)).join(' and ')}`;
  });
  await app.stop(); await sleep(1500); // also after a failure: two copies cannot share one browser folder
  await step('"Open with" opens a book by the command that Windows has', async () => {
    const classes = [...windowsNow()].filter((l) => !before.has(l) && /\\shell\\open\\command \| .*myshelf\.exe/i.test(l));
    assert.ok(classes.length > 0, 'no command');
    for (const line of classes.filter((l) => !/myshelf:|\\Classes\\myshelf\\/i.test(l))) assert.ok(line.includes(`"${path.join(place, 'myshelf.exe')}" "%1"`), line);
    const book = path.join(given, Object.keys(files(given)).find((f) => f.endsWith('.epub')));
    await app.start([book]);
    await app.window('reader', 40).catch(() => app.until('the reader', `location.pathname.includes('reader')`, 5));
    await app.until('the text', `!!document.querySelector('foliate-view')?.book?.sections?.length`, 60);
    await sleep(3000); await app.shot('installed.png');
    await app.stop(); await sleep(2000);
    return path.basename(book);
  });
  await step('nothing went to the internet', async () => assert.deepEqual(app.outside(), []));
} catch (e) { failed++; console.log(`FAILED preparation: ${e.stack}`); }
finally {
  await app?.stop?.().catch?.(() => {});
  await sleep(1500);
  // Books that are copied into the app are in its data folder.
  if (fs.existsSync(data[0])) { fs.mkdirSync(path.join(data[0], 'Readest', 'Books', 'test'), { recursive: true }); fs.cpSync(given, path.join(data[0], 'Readest', 'Books', 'test'), { recursive: true }); }
  const dataBefore = Object.assign({}, ...data.map(files));
  await step('uninstalls', async () => {
    const r = spawnSync(path.join(place, 'uninstall.exe'), ['/S'], { timeout: 120_000 });
    assert.equal(r.status, 0, `${r.error ?? r.status}`);
    // The uninstaller goes on as a copy of itself in the folder for temporary files.
    await until('the list of programs', () => !reg('query', UNINSTALL));
    await sleep(4000);
  });
  await step('my books are the same: content and date', async () => {
    const now = { ...files(mine), ...Object.fromEntries(Object.entries(files(given)).map(([k, v]) => [`given/${k}`, v])) };
    assert.ok(Object.keys(now).length > 0);
    assert.deepEqual(now, booksBefore);
    return `${Object.keys(now).length} files`;
  });
  await step('library, notes and copied books stay', async () => {
    const now = Object.assign({}, ...data.map(files));
    assert.deepEqual(now, dataBefore);
    const copied = Object.keys(now).filter((f) => /\.(epub|pdf|cbz|fb2|mobi|txt)$/i.test(f));
    return `${Object.keys(now).length} files, copied books: ${copied.length}`;
  });
  await step('no program and no shortcut is left', async () => {
    const left = Object.keys(files(place)).filter((f) => f !== 'stderr.txt' && !f.startsWith('my books')); // written by the test
    assert.deepEqual([...left, ...links.filter((l) => fs.existsSync(l))], []);
  });
  await step('Windows is as before', async () => {
    const after = windowsNow();
    const changes = [...[...after].filter((l) => !before.has(l)).map((l) => `+ ${l}`), ...[...before].filter((l) => !after.has(l)).map((l) => `- ${l}`)];
    fs.writeFileSync(path.join(run, 'registry-changes.txt'), changes.join('\n'));
    // Two differences are fine: the installer remembers its folder for the next installation, and a key
    // without anything in it is gone (one with values would show up here as a line with " | ").
    const fine = (l) => /^\+ HKEY_CURRENT_USER\\Software\\MyShelf(\\MyShelf( \| @=.*)?)?$/.test(l) || /^- [^|]*\\OpenWithProgids$/.test(l);
    assert.deepEqual(changes.filter((l) => !fine(l)), []);
    for (const t of TYPES) assert.equal(standard(t), types[t], t);
  });
  // None of this existed when the test began, so it is the test's own.
  for (const mineToo of [...data, mine, path.join(place, 'stderr.txt')]) fs.rmSync(mineToo, { recursive: true, force: true, maxRetries: 20, retryDelay: 250 });
  if (fs.existsSync(place) && !fs.readdirSync(place).length) fs.rmdirSync(place);
  reg('delete', 'HKCU\\Software\\MyShelf', '/f');
  await step('the test leaves nothing behind', async () => {
    assert.deepEqual([place, ...data, ...links].filter((f) => fs.existsSync(f)), []);
    assert.equal(reg('query', 'HKCU\\Software\\MyShelf'), '');
  });
  console.log(failed ? `${failed} FAILED` : 'All passed');
}
process.exit(failed ? 1 : 0);
