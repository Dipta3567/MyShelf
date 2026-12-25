// Drives the real MyShelf EXE for tests: starts a portable copy inside testdata,
// clicks, types, reads the page, and closes it. Nothing outside testdata is touched.
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';

export const TESTDATA = path.resolve(import.meta.dirname, '../../../testdata');
export const inTestdata = (folder) => {
  const full = path.resolve(folder);
  if (!full.startsWith(TESTDATA + path.sep)) throw new Error(`REFUSED: ${full} is not inside ${TESTDATA}`);
  return full;
};
export const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

export class App {
  /** A new, empty portable copy. The settings.json beside the EXE keeps all its data there. */
  static prepare(exe, folder, settings = {}) {
    const full = inTestdata(folder);
    // The browser part of an earlier run needs a moment to let go of its files.
    fs.rmSync(full, { recursive: true, force: true, maxRetries: 20, retryDelay: 250 });
    fs.mkdirSync(path.join(full, 'app'), { recursive: true });
    fs.copyFileSync(exe, path.join(full, 'app', 'MyShelf.exe'));
    fs.writeFileSync(path.join(full, 'app', 'settings.json'), JSON.stringify(settings));
    return new App(full);
  }
  constructor(folder) { this.folder = inTestdata(folder); this.requests = []; this.stopped = []; this.sent = new Map(); this.errors = []; this.logs = []; }

  /** The program. A test of the installer sets it to the installed one. */
  get exe() { return this.other ?? path.join(this.folder, 'app', 'MyShelf.exe'); }

  async start(files = []) {
    const port = 9300 + Math.floor(Math.random() * 600);
    // On a desktop of its own, so that it never disturbs (or is disturbed by) the person at the PC.
    this.child = spawn('python', [path.join(import.meta.dirname, 'hidden_desktop.py'), this.exe, ...files], {
      stdio: ['ignore', 'ignore', 'inherit'],
      env: { ...process.env, WEBVIEW2_USER_DATA_FOLDER: path.join(this.folder, 'webview'),
        WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}` },
    });
    // The copy never outlives its test.
    process.once('exit', () => this.child.kill());
    for (const signal of ['SIGTERM', 'SIGINT']) process.once(signal, () => process.exit(2));
    this.port = port;
    const started = Date.now();
    for (let i = 0; i < 300; i++) {
      const page = (await this.pages().catch(() => []))[0];
      if (page) { await this.connect(page); return Date.now() - started; }
      await sleep(100);
    }
    throw new Error('the app showed no page within 30 s');
  }
  /** Addresses outside this computer that were really asked. */
  outside() {
    const left = this.requests.filter((u) => /^(https?|wss?):/.test(u) && !/^https?:\/\/([a-z]+\.)?localhost|^http:\/\/127\.0\.0\.1/.test(u));
    for (const u of this.stopped) { const at = left.indexOf(u); if (at >= 0) left.splice(at, 1); }
    return left;
  }
  async pages() { return (await (await fetch(`http://127.0.0.1:${this.port}/json/list`)).json()).filter((p) => p.type === 'page' && p.url.startsWith('http')); }
  /** Continues in the window whose address contains `part`. A book opens in a window of its own. */
  async window(part, seconds = 30) {
    for (let i = 0; i < seconds * 10; i++) {
      const page = (await this.pages().catch(() => [])).find((p) => new URL(p.url).pathname.includes(part));
      if (page) { await this.connect(page); return; }
      await sleep(100);
    }
    throw new Error(`no window with "${part}" within ${seconds} s`);
  }
  /** Closes the current window like its own button does. */
  async closeWindow() {
    await this.eval(`setTimeout(() => document.querySelector('#titlebar-close').click(), 50) && true`);
    await sleep(2500);
  }
  async connect(page) {
    this.socket?.close();
    const socket = new WebSocket(page.webSocketDebuggerUrl);
    await new Promise((ok, bad) => { socket.onopen = ok; socket.onerror = () => bad(new Error('cannot connect')); });
    this.socket = socket; this.id = 0; this.waiting = new Map();
    socket.onmessage = (m) => {
      const d = JSON.parse(m.data);
      if (d.id) { this.waiting.get(d.id)?.(d); this.waiting.delete(d.id); return; }
      if (d.method === 'Network.requestWillBeSent') { this.requests.push(d.params.request.url); this.sent.set(d.params.requestId, d.params.request.url); }
      // The browser tells about a request first, and then that the app's own rules (CSP) stopped it before it left.
      if (d.method === 'Network.loadingFailed' && d.params.blockedReason === 'csp') this.stopped.push(this.sent.get(d.params.requestId));
      if (d.method === 'Runtime.exceptionThrown') this.errors.push(d.params.exceptionDetails.exception?.description ?? d.params.exceptionDetails.text);
      if (d.method === 'Runtime.consoleAPICalled') this.logs.push(`${d.params.type}: ${d.params.args.map((a) => a.value ?? a.description ?? '').join(' ')}`.slice(0, 400));
      if (d.method === 'Log.entryAdded') this.logs.push(`${d.params.entry.level}: ${d.params.entry.text} ${d.params.entry.url ?? ''}`.slice(0, 400));
    };
    for (const domain of ['Runtime', 'Network', 'Log', 'Page']) await this.send(`${domain}.enable`);
  }
  /** A window that closes never answers, so nothing waits longer than 15 s. */
  send(method, params = {}) {
    return new Promise((ok, bad) => {
      const id = ++this.id;
      const timer = setTimeout(() => bad(new Error(`no answer to ${method}`)), 15_000);
      this.waiting.set(id, (answer) => { clearTimeout(timer); ok(answer); });
      this.socket.send(JSON.stringify({ id, method, params }));
    });
  }

  async eval(code) {
    const r = await this.send('Runtime.evaluate', { expression: code, awaitPromise: true, returnByValue: true, userGesture: true });
    const e = r.result?.exceptionDetails;
    if (e || r.error) throw new Error(e ? (e.exception?.description ?? e.exception?.value ?? e.text) : r.error.message);
    return r.result.result.value;
  }
  /** Asks the library engine the same way the screen does. */
  ask(what, details = {}) { return this.eval(`window.__TAURI_INTERNALS__.invoke('library', { ask: ${JSON.stringify({ do: what, ...details })} })`); }
  /** What the folder dialog does after a choice. */
  allow(folder) { return this.eval(`window.__TAURI_INTERNALS__.invoke('allow_paths_in_scopes', ${JSON.stringify({ paths: [folder], isDirectory: true })})`); }

  async until(what, code, seconds = 20) {
    const end = Date.now() + seconds * 1000;
    let last;
    while (Date.now() < end) {
      try { const value = await this.eval(code); if (value) return value; last = value; } catch (e) { last = e.message; }
      await sleep(100);
    }
    await this.shot('failed.png').catch(() => {});
    throw new Error(`waited ${seconds} s for: ${what} (last: ${JSON.stringify(last)})`);
  }
  /** Clicks the middle of an element with a real mouse event. `target` is CSS, or "text=Label". */
  async click(target, { button = 'left', shift = false } = {}) {
    const find = target.startsWith('text=')
      ? `[...document.querySelectorAll('button,[role=button],[role=menuitem],[role=tab],[role=radio],a,label')].filter(e => e.getClientRects().length && (e.innerText || e.ariaLabel || '').trim().startsWith(${JSON.stringify(target.slice(5))})).reduce((best, e) => best && (best.innerText || best.ariaLabel || '').trim() === ${JSON.stringify(target.slice(5))} && (e.innerText || e.ariaLabel || '').trim() !== ${JSON.stringify(target.slice(5))} ? best : e, null)`
      : `[...document.querySelectorAll(${JSON.stringify(target)})].filter(e => e.getClientRects().length)[0]`;
    // A long list moves its rows a moment after scrolling. A click waits until the place stays the same.
    let last = '';
    const at = await (async () => {
      for (;;) {
        const place = await this.until(`clickable ${target}`, `(() => { const e = ${find}; if (!e || e.disabled) return null; e.scrollIntoView({ block: 'nearest', behavior: 'instant' }); const b = e.getBoundingClientRect(); return { x: b.x + b.width / 2, y: b.y + b.height / 2 }; })()`, 10);
        if (JSON.stringify(place) === last) return place;
        last = JSON.stringify(place);
        await sleep(80);
      }
    })();
    const event = (type) => this.send('Input.dispatchMouseEvent', { type, ...at, button, clickCount: 1, modifiers: shift ? 8 : 0 });
    await this.send('Input.dispatchMouseEvent', { type: 'mouseMoved', ...at });
    await event('mousePressed'); await event('mouseReleased');
    await sleep(150);
  }
  async type(selector, text) {
    await this.click(selector);
    await this.eval(`(() => { const e = document.activeElement; e.select?.(); })()`);
    await this.send('Input.insertText', { text });
  }
  /** Chooses an entry of a native list. */
  select(selector, value) {
    return this.eval(`(() => { const e = document.querySelector(${JSON.stringify(selector)}); Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, 'value').set.call(e, ${JSON.stringify(value)}); e.dispatchEvent(new Event('change', { bubbles: true })); return true; })()`);
  }
  text(selector = 'body') { return this.eval(`document.querySelector(${JSON.stringify(selector)})?.innerText ?? ''`); }
  async key(key) { for (const type of ['keyDown', 'keyUp']) await this.send('Input.dispatchKeyEvent', { type, key, code: key, ...(key === 'Enter' && type === 'keyDown' ? { text: '\r' } : {}), windowsVirtualKeyCode: { Escape: 27, Enter: 13, ArrowRight: 39, ArrowLeft: 37, PageDown: 34 }[key] }); await sleep(100); }
  async shot(name) {
    const r = await this.send('Page.captureScreenshot', { format: 'png' });
    const file = path.join(this.folder, name);
    fs.writeFileSync(file, Buffer.from(r.result.data, 'base64'));
    return file;
  }
  /** Closes only the program that this test started. */
  async stop() {
    this.socket?.close();
    if (!this.child || this.child.exitCode !== null) return;
    const gone = new Promise((r) => this.child.once('exit', r));
    this.child.kill();
    await Promise.race([gone, sleep(5000)]);
  }
}
