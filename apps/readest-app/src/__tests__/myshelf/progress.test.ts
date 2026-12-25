import { describe, expect, it } from 'vitest';
import { chapterTarget, readerFormat, toReaderBook } from '@/myshelf/library/openBook';
import { chapterFraction, finishedBetween, secondsSince, toPosition } from '@/myshelf/progress';
import { row } from './row';

const progress = {
  fraction: 0.4,
  pageinfo: { current: 40, next: 42, total: 100 },
  section: { current: 3, total: 9 },
  sectionHref: 'c4.xhtml',
  sectionLabel: 'Chapter 4',
  index: 3,
};

describe('reading position for the library', () => {
  it('has no page numbers for an EPUB, because they depend on the screen', () => {
    const at = toPosition(
      { location: 'epubcfi(/6/8)' },
      progress,
      { start: 30, end: 50 },
      false,
      12,
    );
    expect(at).toEqual({
      place: 'epubcfi(/6/8)',
      fraction: 0.4,
      page: null,
      pages: null,
      href: 'c4.xhtml',
      label: 'Chapter 4',
      chapter_fraction: 0.6,
      seconds: 12,
      ended: [],
    });
  });

  it('has page numbers for a PDF, and is complete on the last page', () => {
    const last = { ...progress, index: 8, section: { current: 8, total: 9 }, fraction: 0.97 };
    const at = toPosition({ location: 'x' }, last, { start: 6, end: 9 }, true, 0);
    expect([at.page, at.pages, at.fraction, at.chapter_fraction]).toEqual([9, 9, 1, 1]);
  });

  it('counts a chapter as read only when its end is on the screen', () => {
    expect(chapterFraction({ current: 10, next: 20 }, 10, 20)).toBe(1);
    expect(chapterFraction({ current: 10, next: 15 }, 10, 20)).toBe(0.5);
    expect(chapterFraction({ current: 10 }, undefined, 20)).toBe(0);
    expect(chapterFraction({ current: 10 }, 20, 20)).toBe(0);
  });

  it('does not count a break as reading time', () => {
    expect(secondsSince('b', 1_000)).toBe(0);
    expect(secondsSince('b', 31_000)).toBe(30);
    expect(secondsSince('b', 9_000_000)).toBe(180);
    expect(secondsSince('b', 8_000_000)).toBe(0);
  });
});

describe('a file as a book of the reader', () => {
  it('is read in place and keeps what the reader knew', () => {
    const opened = {
      path: 'E:\\Books\\alpha.epub',
      key: 'k1',
      format: 'epub',
      row: row(),
      cover: null,
    };
    const book = toReaderBook(opened, undefined, 5);
    expect(book).toMatchObject({
      hash: 'k1',
      format: 'EPUB',
      filePath: 'E:\\Books\\alpha.epub',
      createdAt: 5,
      deletedAt: null,
    });
    const again = toReaderBook(opened, { ...book, primaryLanguage: 'bn', deletedAt: 3 }, 9);
    expect(again).toMatchObject({
      createdAt: 5,
      updatedAt: 9,
      primaryLanguage: 'bn',
      deletedAt: null,
    });
  });

  it('opens a Word file as the copy that the engine made', () => {
    const path = 'E:\\App\\converted\\k2-1.epub';
    const opened = { path, key: 'k2', format: 'epub', row: row({ format: 'docx' }), cover: null };
    expect(toReaderBook(opened, undefined, 5)).toMatchObject({ format: 'EPUB', filePath: path });
  });

  it('uses the names and page numbers of the reader', () => {
    expect(['azw3', 'cbz', 'md'].map(readerFormat)).toEqual(['AZW3', 'CBZ', 'MD']);
    expect(chapterTarget('pdf', '12')).toBe('epubcfi(/6/24)');
    expect(chapterTarget('djvu', '3')).toBe('epubcfi(/6/6)');
    expect(chapterTarget('epub', 'c1.xhtml#a')).toBe('c1.xhtml#a');
  });
});

describe('chapters finished between two saves', () => {
  const look = (chapter: number, fraction: number, opened = false) => ({
    href: `c${chapter}.xhtml`,
    label: `Chapter ${chapter}`,
    page: null,
    fraction,
    opened,
  });
  const names = (list: { label: string }[]) => list.map((end) => end.label);

  it('counts the last page of a chapter that I read through', () => {
    expect(names(finishedBetween(look(1, 0.6), look(1, 1)))).toEqual(['Chapter 1']);
    expect(names(finishedBetween(look(1, 1), look(2, 1)))).toEqual(['Chapter 2']);
    expect(names(finishedBetween(look(1, 1, true), look(2, 0.5)))).toEqual(['Chapter 1']);
  });

  it('does not count a jump, or a chapter that I have only begun', () => {
    expect(finishedBetween(undefined, look(1, 1))).toEqual([]);
    expect(finishedBetween(look(1, 0.4), look(8, 1))).toEqual([]);
    expect(finishedBetween(look(1, 1), look(2, 0.5))).toEqual([]);
  });
});
