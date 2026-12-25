// Starts the real EXE with its own data folder inside testdata, and looks at it.
//
//   node app.mjs start <exe> <runFolder> [bookFile...]   start and wait for the first page
//   node app.mjs eval <runFolder> "<javascript>"         run code in the page and print the result
//   node app.mjs shot <runFolder> <file.png>             screenshot
//   node app.mjs stop <runFolder>                        close the EXE that "start" opened
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';

const [, , command, ...args] = process.argv;
const TESTDATA = path.resolve(import.meta.dirname, '../../../testdata');
const inTestdata = (folder) => {
  const full = path.resolve(folder);
  if (!full.startsWith(TESTDATA + path.sep)) throw new Error(`REFUSED: ${full} is not inside ${TESTDATA}`);
  return full;
};
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const stateFile = (folder) => path.join(folder, 'run.json');

const pages = async (port) =>
  (await (await fetch(`http://127.0.0.1:${port}/json/list`)).json()).filter((p) => p.type === 'page');

const connect = async (port, wanted) => {
  const list = await pages(port);
  const page = (wanted && list.find((p) => p.url.includes(wanted))) || list[0];
  if (!page) throw new Error('the app has no open page');
  const socket = new WebSocket(page.webSocketDebuggerUrl);
  await new Promise((ok, bad) => { socket.onopen = ok; socket.onerror = () => bad(new Error('cannot connect')); });
  let id = 0;
  const waiting = new Map();
  socket.onmessage = (m) => { const d = JSON.parse(m.data); waiting.get(d.id)?.(d); waiting.delete(d.id); };
  const send = (method, params = {}) => new Promise((ok) => { waiting.set(++id, ok); socket.send(JSON.stringify({ id, method, params })); });
  return { send, close: () => socket.close(), url: page.url };
};

if (command === 'start') {
  const [exe, runFolder, ...books] = args;
  const folder = inTestdata(runFolder);
  fs.mkdirSync(folder, { recursive: true });
  const port = 9300 + Math.floor(Math.random() * 600);
  const started = Date.now();
  const child = spawn(path.resolve(exe), books.map((b) => path.resolve(b)), {
    detached: true, stdio: 'ignore',
    env: { ...process.env, ...JSON.parse(process.env.APP_ENV ?? '{}'),
      WEBVIEW2_USER_DATA_FOLDER: path.join(folder, 'webview'),
      WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port} ${process.env.WEBVIEW_ARGS ?? ''}` },
  });
  child.unref();
  fs.writeFileSync(stateFile(folder), JSON.stringify({ pid: child.pid, port }));
  for (let i = 0; i < 300; i++) {
    await sleep(100);
    const list = await pages(port).catch(() => []);
    if (list.length) { console.log(JSON.stringify({ pid: child.pid, port, ms: Date.now() - started, urls: list.map((p) => p.url) })); process.exit(0); }
  }
  console.log('no page after 30 s'); process.exit(1);
}
const folder = inTestdata(args[0]);
const { pid, port } = JSON.parse(fs.readFileSync(stateFile(folder), 'utf8'));
if (command === 'stop') { try { process.kill(pid); console.log('stopped', pid); } catch { console.log('was not running'); } }
if (command === 'eval') {
  const c = await connect(port, process.env.PAGE);
  const r = await c.send('Runtime.evaluate', { expression: args[1], awaitPromise: true, returnByValue: true });
  const e = r.result.exceptionDetails;
  console.log(e ? `ERROR ${e.exception?.description ?? e.text}` : typeof r.result.result.value === 'string' ? r.result.result.value : JSON.stringify(r.result.result.value));
  c.close();
}
if (command === 'shot') {
  const c = await connect(port, process.env.PAGE);
  const r = await c.send('Page.captureScreenshot', { format: 'png' });
  fs.writeFileSync(args[1], Buffer.from(r.result.data, 'base64'));
  console.log('saved', args[1], c.url);
  c.close();
}
