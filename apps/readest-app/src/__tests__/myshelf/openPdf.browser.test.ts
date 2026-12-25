import { afterEach, describe, expect, it } from 'vitest';
import type { BookDoc } from '@/libs/document';
import { NO_CUT, type PageCut } from '@/myshelf/pdf/layout';
import { openPdf, pdfExtras } from '@/myshelf/pdf/openPdf';
import { usePdfPassword } from '@/myshelf/pdf/password';

// The files are made by scripts/fixtures/special_pdfs.py.
const load = async (name: string): Promise<File> => {
  const url = new URL(`../fixtures/myshelf/${name}`, import.meta.url).href;
  return new File([await (await fetch(url)).blob()], name, { lastModified: 1 });
};

type Pdf = BookDoc & {
  rendition: { viewport: { width: number; height: number } };
  destroy(): void;
  resolveCFI(cfi: string): { index: number };
};
const books: Pdf[] = [];
const open = async (name: string, cut: Partial<PageCut> = {}, ask = false) => {
  const book = (await openPdf(await load(name), { ...NO_CUT, ...cut, askPassword: ask })) as Pdf;
  books.push(book);
  return book;
};
const words = async (book: Pdf, section: number) =>
  (await book.sections![section]!.createDocument())
    .querySelector('.textLayer')!
    .textContent!.trim();

const question = async () => {
  for (let i = 0; i < 100; i++) {
    const { question } = usePdfPassword.getState();
    if (question) return question;
    await new Promise((resolve) => setTimeout(resolve, 20));
  }
  throw new Error('no password question');
};

afterEach(() => {
  for (const book of books.splice(0)) book.destroy();
});

describe('PDF with a password', () => {
  it('asks again after a wrong password, then opens, and does not ask twice', async () => {
    const opening = open('password.pdf', {}, true);
    const first = await question();
    expect(first).toMatchObject({ name: 'password.pdf', wrong: false });
    first.answer('sea');
    const second = await question();
    expect(second.wrong).toBe(true);
    second.answer('river');
    const book = await opening;
    expect(await words(book, 1)).toBe('Secret page 2');

    const again = await open('password.pdf', {}, true);
    expect(usePdfPassword.getState().question).toBeNull();
    expect(again.sections).toHaveLength(2);
  });

  it('gives up on "Cancel", and never asks when it is read in the background', async () => {
    const file = new File([await load('password.pdf')], 'other name.pdf');
    const opening = openPdf(file, { ...NO_CUT, askPassword: true });
    (await question()).answer(null);
    await expect(opening).rejects.toThrow();
    await expect(openPdf(file)).rejects.toThrow(/password/i);
    expect(usePdfPassword.getState().question).toBeNull();
  });
});

describe('page margins', () => {
  it('shows the whole page unless I choose otherwise', async () => {
    const { width, height } = (await open('margins.pdf')).rendition.viewport;
    expect([width, height]).toEqual([595, 842]);
  });

  it('finds the empty margins, and never cuts off what only one page has there', async () => {
    const book = await open('margins.pdf', { crop: 'auto' });
    const { width, height } = book.rendition.viewport;
    expect(width).toBeLessThan(400);
    expect(height).toBeLessThan(700);
    const noted = await pdfExtras(book)!.area(3);
    expect(noted.view[0]).toBeLessThan(60);
    expect(noted.view[1]).toBeLessThan(100);
    expect(await words(book, 3)).toContain('Far note');
  });

  it('cuts my own margins, and does not read out what is outside', async () => {
    const margins = { top: 10, right: 0, bottom: 20, left: 25 };
    const book = await open('margins.pdf', { crop: 'own', margins });
    const { width, height } = book.rendition.viewport;
    expect(width).toBeCloseTo(595 * 0.75, 1);
    expect(height).toBeCloseTo(842 * 0.7, 1);
    const text = await words(book, 3);
    expect(text).toContain('Words in the middle of page 4');
    expect(text).not.toContain('Far note');
  });
});

describe('double pages', () => {
  it('shows each half as a page, with the number of the page in the file', async () => {
    const book = await open('double.pdf', { split: true });
    expect(book.sections).toHaveLength(6);
    expect(book.rendition.viewport.width).toBeCloseTo(595, 1);
    expect(await words(book, 2)).toBe('Left half 2');
    expect(await words(book, 3)).toBe('Right half 2');
    expect((book as { pageList?: { label: string }[] }).pageList?.map((p) => p.label)).toEqual([
      '1',
      '1',
      '2',
      '2',
      '3',
      '3',
    ]);
    const extras = pdfExtras(book)!;
    expect([extras.filePage(3), extras.sectionOf(2)]).toEqual([1, 4]);
  });

  it('keeps the address of a place when splitting is switched on or off', async () => {
    const split = await open('double.pdf', { split: true });
    const whole = await open('double.pdf');
    for (const [section, page] of [
      [0, 0],
      [2, 1],
      [3, 1],
      [5, 2],
    ] as const) {
      const cfi = split.sections![section]!.cfi;
      expect(split.resolveCFI(cfi)!.index).toBe(section);
      expect(whole.resolveCFI(cfi)!.index).toBe(page);
    }
    expect(split.resolveCFI(whole.sections![2]!.cfi)!.index).toBe(4);
  });
});
