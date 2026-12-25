// Draws pages of a PDF as PNG pictures, to look at them:
//   node scripts/pdf_pictures.mjs <file.pdf> <output folder> [pages, for example 1,3,8]
import fs from 'node:fs';
import http from 'node:http';
import { createRequire } from 'node:module';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const { chromium } = createRequire(path.join(ROOT, 'apps/readest-app/package.json'))('playwright');
const [, , file, folder, wanted] = process.argv;
if (!file || !folder) throw new Error('Usage: node scripts/pdf_pictures.mjs <file.pdf> <output folder> [pages]');
const PDFJS = path.join(ROOT, 'packages/foliate-js/node_modules/pdfjs-dist');
const served = { '/pdf.mjs': [path.join(PDFJS, 'build/pdf.min.mjs'), 'text/javascript'], '/worker.mjs': [path.join(PDFJS, 'build/pdf.worker.min.mjs'), 'text/javascript'], '/file.pdf': [path.resolve(file), 'application/pdf'] };
const server = http.createServer((request, answer) => {
  const [name, type] = served[request.url] ?? [];
  answer.writeHead(name || request.url === '/' ? 200 : 404, { 'content-type': type ?? 'text/html' });
  answer.end(name ? fs.readFileSync(name) : '<!DOCTYPE html><canvas></canvas>');
});
await new Promise((done) => server.listen(0, '127.0.0.1', done));
fs.mkdirSync(folder, { recursive: true });
const browser = await chromium.launch();
try {
  const tab = await browser.newPage();
  await tab.goto(`http://127.0.0.1:${server.address().port}/`);
  const count = await tab.evaluate(async () => {
    const pdfjs = await import('/pdf.mjs');
    pdfjs.GlobalWorkerOptions.workerSrc = '/worker.mjs';
    window.book = await pdfjs.getDocument({ url: '/file.pdf' }).promise;
    return window.book.numPages;
  });
  const pages = wanted ? wanted.split(',').map(Number) : Array.from({ length: count }, (_, i) => i + 1);
  for (const number of pages) {
    const picture = await tab.evaluate(async (n) => {
      const page = await window.book.getPage(n);
      const viewport = page.getViewport({ scale: 1.5 });
      const canvas = document.createElement('canvas');
      [canvas.width, canvas.height] = [viewport.width, viewport.height];
      await page.render({ canvas, viewport }).promise;
      return canvas.toDataURL('image/png');
    }, number);
    fs.writeFileSync(path.join(folder, `page-${String(number).padStart(3, '0')}.png`), Buffer.from(picture.split(',')[1], 'base64'));
  }
  console.log(`${pages.length} of ${count} pages -> ${path.resolve(folder)}`);
} finally {
  await browser.close();
  server.close();
}
