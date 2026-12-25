// Makes a film of two seconds (a moving square) for the PDF tests, with the test browser.
//   cd apps/readest-app; node ../../scripts/fixtures/make_film.mjs
import { writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import path from 'node:path';

const { chromium } = createRequire(path.resolve('package.json'))('playwright');
const browser = await chromium.launch();
const page = await browser.newPage();
const bytes = await page.evaluate(async () => {
  const canvas = Object.assign(document.createElement('canvas'), { width: 160, height: 90 });
  const context = canvas.getContext('2d');
  const recorder = new MediaRecorder(canvas.captureStream(15), { mimeType: 'video/webm;codecs=vp8' });
  const parts = [];
  recorder.ondataavailable = (event) => parts.push(event.data);
  recorder.start();
  for (let i = 0; i < 30; i++) {
    context.fillStyle = '#205080';
    context.fillRect(0, 0, 160, 90);
    context.fillStyle = '#ffd040';
    context.fillRect(i * 4, 30, 30, 30);
    await new Promise((resolve) => setTimeout(resolve, 66));
  }
  await new Promise((resolve) => {
    recorder.onstop = resolve;
    recorder.stop();
  });
  return [...new Uint8Array(await new Blob(parts).arrayBuffer())];
});
await browser.close();
const file = path.resolve('src/__tests__/fixtures/myshelf/film.webm');
writeFileSync(file, Buffer.from(bytes));
console.log(file, bytes.length, 'bytes');
