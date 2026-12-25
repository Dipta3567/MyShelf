import { beforeEach, describe, expect, it, vi } from 'vitest';

const ask = vi.hoisted(() => vi.fn());
vi.mock('@/myshelf/library/api', async (original) => ({
  ...(await original<typeof import('@/myshelf/library/api')>()),
  ask,
}));

import { booksToSend } from '@/myshelf/library/openBook';

const opened = (file: number, format: string) => ({
  key: `key${file}`,
  format,
  path: `E:\\Books\\${file}.${format}`,
  row: { title: `Book ${file}`, author: 'A. Writer' },
});

describe('sending files to a nearby device', () => {
  beforeEach(() => {
    ask.mockReset();
    ask.mockImplementation((_what: string, { file }: { file: number }) =>
      Promise.resolve(opened(file, file === 2 ? 'zip' : 'epub')),
    );
  });

  it('gives each file its own entry with its own path, and counts the ZIP files it left out', async () => {
    const { books, left } = await booksToSend([1, 2, 3]);
    expect(books.map((book) => book.filePath)).toEqual(['E:\\Books\\1.epub', 'E:\\Books\\3.epub']);
    expect(left).toBe(1);
  });

  it('only asks the library where the files are', async () => {
    await booksToSend([1]);
    expect(ask.mock.calls).toEqual([['open', { file: 1 }]]);
  });
});
