import {
  BlobReader,
  BlobWriter,
  TextReader,
  TextWriter,
  ZipReader,
  ZipWriter,
} from '@zip.js/zip.js';
import { describe, expect, it, vi } from 'vitest';
import { convertToEpub } from '@/services/send/conversion/convertToEpub';

// In Node the package wants a Buffer. The app runs in a browser and gives an ArrayBuffer.
vi.mock('mammoth', async (original) => {
  const { default: real } = await original<
    typeof import('mammoth') & { default: typeof import('mammoth') }
  >();
  const convertToHtml: typeof real.convertToHtml = (input, options) =>
    real.convertToHtml(
      { ...input, buffer: Buffer.from((input as { arrayBuffer: ArrayBuffer }).arrayBuffer) },
      options,
    );
  return { default: { convertToHtml } };
});

const W = 'xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"';
const FILES = {
  '[Content_Types].xml':
    '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>',
  '_rels/.rels':
    '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="r1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>',
  'word/document.xml': `<w:document ${W}><w:body><w:p><w:r><w:t>A quiet harbour.</w:t></w:r></w:p></w:body></w:document>`,
  // The file asks for every paragraph to become something else.
  'mammoth/style-map': 'p => blockquote.fromfile:fresh',
};

describe('a DOCX that brings its own style rules', () => {
  it('is read without them, because a bad rule could freeze the app', async () => {
    const zip = new ZipWriter(new BlobWriter());
    for (const [name, text] of Object.entries(FILES)) await zip.add(name, new TextReader(text));
    const bytes = await (await zip.close()).arrayBuffer();
    const book = await convertToEpub({ kind: 'docx', bytes, fileName: 'Harbour.docx' });
    let pages = '';
    for (const entry of await new ZipReader(new BlobReader(book.file)).getEntries()) {
      if (/\.x?html$/.test(entry.filename) && !entry.directory)
        pages += await entry.getData(new TextWriter());
    }
    expect(pages).toContain('A quiet harbour.');
    expect(pages).not.toContain('blockquote');
  });
});
