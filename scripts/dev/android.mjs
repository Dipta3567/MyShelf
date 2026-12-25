// Drives the real APK on an emulator, with the same commands as the EXE (driver.mjs).
// The web view of an emulator can be asked from the PC. The one of a real phone cannot.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { App, sleep } from './driver.mjs';

export const NAME = 'com.myshelf.reader';
export const adb = (...a) => spawnSync('adb', a, { encoding: 'utf8', env: { ...process.env, MSYS_NO_PATHCONV: '1' }, maxBuffer: 1 << 28 }).stdout.trim();

/** Taps the thing with this text. A "?" at the end: only if it is there. */
export const tap = async (word, tries = 25) => {
  const text = word.replace(/\?$/, '').toLowerCase();
  for (let i = 0; i < (word.endsWith('?') ? 2 : tries); i++) {
    adb('shell', 'uiautomator', 'dump', '/sdcard/ui.xml');
    const node = adb('shell', 'cat', '/sdcard/ui.xml').split('<node').findLast((n) => [/ text="([^"]*)"/, /content-desc="([^"]*)"/].some((r) => r.exec(n)?.[1].toLowerCase() === text));
    const place = node && /bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"/.exec(node)?.slice(1).map(Number);
    if (place && place[2] > 0) { adb('shell', 'input', 'tap', `${(place[0] + place[2]) >> 1}`, `${(place[1] + place[3]) >> 1}`); await sleep(1200); return; }
    await sleep(500);
  }
  if (!word.endsWith('?')) throw new Error(`"${word}" is not on the screen`);
};

export class Phone extends App {
  constructor(folder) {
    super(folder);
    assert.equal(adb('shell', 'getprop', 'ro.kernel.qemu') || adb('shell', 'getprop', 'ro.boot.qemu'), '1', 'only on an emulator');
    this.port = 9222;
  }
  /** Forgets everything the app knows (not the books), and allows it to see files. */
  empty() { adb('shell', 'pm', 'clear', NAME); adb('shell', 'appops', 'set', NAME, 'MANAGE_EXTERNAL_STORAGE', 'allow'); }
  async start() {
    adb('shell', 'am', 'force-stop', NAME); await sleep(1000);
    const begin = Date.now();
    adb('shell', 'am', 'start', '-n', `${NAME}/.MainActivity`);
    return this.connectAgain(begin);
  }
  /** Waits for the page of the app, which this or another program has started. */
  async connectAgain(begin = Date.now()) {
    for (let i = 0; i < 60; i++) {
      const pid = adb('shell', 'pidof', NAME);
      if (pid) { adb('forward', 'tcp:9222', `localabstract:webview_devtools_remote_${pid}`); try { await super.window('', 1); return Date.now() - begin; } catch { /* not ready yet: tried again */ } }
      await sleep(200);
    }
    throw new Error('the app does not answer');
  }
  /** Adds /sdcard/MyShelf/<name> as a person does it. The dialog of Android opens where it was last. */
  async choose(name) {
    for (let left = 3; ; ) {
      try { for (const word of ['Choose a folder', 'Android SDK built for x86_64?', 'MyShelf', name, 'USE THIS FOLDER', 'ALLOW']) await tap(word, 8); break; }
      catch (e) {
        if (!--left) { await fs.promises.writeFile(path.join(this.folder, 'dialog.png'), spawnSync('adb', ['exec-out', 'screencap', '-p'], { maxBuffer: 1 << 28 }).stdout); throw e; }
        // The dialog was slower than the finger: back to the app, and once more.
        adb('shell', 'am', 'start', '-n', `${NAME}/.MainActivity`); adb('shell', 'am', 'force-stop', 'com.google.android.documentsui'); adb('shell', 'am', 'force-stop', 'com.android.documentsui'); await sleep(2000);
      }
    }
    await this.until('the folder is added', `window.__TAURI_INTERNALS__.invoke('library',{ask:{do:'roots'}}).then(r => r.length > 0)`, 60);
  }
  /** Everything is one window here, and the library is also the first page ("/"). */
  async window(part, seconds = 30) {
    if (part !== 'library') return super.window(part, seconds);
    await super.window('', seconds);
    await this.until('the library', `!location.pathname.includes('reader') && document.querySelector('[data-file]') !== null`, seconds);
  }
  async closeWindow() { adb('shell', 'input', 'keyevent', '4'); await sleep(2000); }
  async stop() { this.socket?.close(); adb('shell', 'am', 'force-stop', NAME); }
  /** Memory in MB. The browser part of Android has a process of its own. */
  memory() {
    const of = (name) => Number(/TOTAL PSS:\s+(\d+)/.exec(adb('shell', 'dumpsys', 'meminfo', name))?.[1] ?? 0) / 1024;
    const pages = adb('shell', 'ps', '-A', '-o', 'PID,NAME').split('\n').filter((l) => /sandboxed_process/.test(l)).map((l) => l.trim().split(/\s+/)[0]);
    return of(NAME) + pages.reduce((sum, pid) => sum + of(pid), 0);
  }
  crashes() { return adb('logcat', '-d', '-b', 'crash').split('\n').filter((l) => l.includes(NAME)).join('\n'); }
}
