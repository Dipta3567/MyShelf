import type { BookConfig, BookProgress } from '@/types/book';
import type { BookDoc, TOCItem } from '@/libs/document';
import { isTauriAppPlatform } from '@/services/environment';
import { getChapterEndLocation } from '@/utils/progress';
import { useBookDataStore } from '@/store/bookDataStore';
import { getBookProgress, useReaderProgressStore } from '@/store/readerProgressStore';
import { ask } from './library/api';
import { pdfExtras } from './pdf/openPdf';

/**
 * Tells the library where I am in a book, so that the list can show progress
 * and the chapters I have read. The reader's own file (config.json) stays the
 * place where position and notes are kept.
 */
export interface Position {
  place: string;
  fraction: number;
  page: number | null;
  pages: number | null;
  href: string;
  label: string;
  chapter_fraction: number;
  seconds: number;
  /** Chapters whose last page I came to by reading, since the last report. */
  ended: ChapterEnd[];
}

/** A chapter, in the words that the library needs to find it. */
export interface ChapterEnd {
  href: string;
  label: string;
  page: number | null;
}

/** Nobody needs longer than this for a page. The rest was a break. */
const LONGEST_PAGE_SECONDS = 180;

const lastReport = new Map<string, number>();

/** Seconds of reading since the last report about this book. */
export const secondsSince = (book: string, now: number): number => {
  const last = lastReport.get(book);
  lastReport.set(book, now);
  if (last === undefined) return 0;
  return Math.round(Math.min(Math.max(0, now - last) / 1000, LONGEST_PAGE_SECONDS));
};

/**
 * How much of the current chapter is behind me. 1 = its last page is on the
 * screen. Places are counted in the book's own steps, not in screen pages.
 */
export const chapterFraction = (
  seen: { current: number; next?: number },
  start: number | undefined,
  end: number | undefined,
): number => {
  if (start === undefined || end === undefined || end <= start) return 0;
  const to = seen.next ?? seen.current + 1;
  if (to >= end) return 1;
  return Math.min(1, Math.max(0, (to - start) / (end - start)));
};

export const toPosition = (
  config: Pick<BookConfig, 'location'>,
  progress: Pick<
    BookProgress,
    'fraction' | 'pageinfo' | 'sectionHref' | 'sectionLabel' | 'section' | 'index'
  >,
  chapter: { start?: number; end?: number },
  fixedLayout: boolean,
  seconds: number,
  ended: ChapterEnd[] = [],
): Position => {
  // In a PDF every page is a section. An EPUB has no fixed pages.
  const place = fixedLayout ? progress.section : progress.pageinfo;
  const atEnd = place?.total > 0 && place.current + 1 >= place.total;
  return {
    place: config.location ?? '',
    fraction: atEnd ? 1 : Math.min(1, Math.max(0, progress.fraction || 0)),
    page: fixedLayout ? progress.index + 1 : null,
    pages: fixedLayout ? place.total : null,
    href: progress.sectionHref ?? '',
    label: progress.sectionLabel ?? '',
    chapter_fraction: chapterFraction(
      fixedLayout ? { current: progress.index } : progress.pageinfo,
      chapter.start,
      chapter.end,
    ),
    seconds,
    ended,
  };
};

const findTocItem = (toc: TOCItem[], href: string): TOCItem | undefined => {
  for (const item of toc) {
    const found = item.href === href ? item : findTocItem(item.subitems ?? [], href);
    if (found) return found;
  }
  return undefined;
};

/** Where the current chapter starts and ends. */
const chapterLimits = (
  progress: BookProgress,
  bookDoc: BookDoc | null,
  fixedLayout: boolean,
): { start?: number; end?: number } => {
  const toc = bookDoc?.toc ?? [];
  const section = bookDoc?.sections?.[progress.index]?.location;
  const item = findTocItem(toc, progress.sectionHref);
  if (fixedLayout) {
    // Pages of the next chapter in the same list tell where this one ends.
    const starts = flattenToc(toc)
      .map((entry) => entry.index)
      .filter((index) => index > progress.index);
    return {
      start: item?.index,
      end: starts.length ? Math.min(...starts) : progress.section.total,
    };
  }
  return {
    start: item?.location?.current ?? section?.current,
    end: getChapterEndLocation(progress, toc) ?? section?.next,
  };
};

const flattenToc = (toc: TOCItem[]): TOCItem[] =>
  toc.flatMap((item) => [item, ...flattenToc(item.subitems ?? [])]);

/** One look at the book: the chapter on the screen, and how much of it I have seen. */
export interface Look extends ChapterEnd {
  fraction: number;
  /** The first page after opening the book. */
  opened?: boolean;
}

/**
 * The place is saved a moment after the last page turn, so several short chapters can lie
 * between two reports. This keeps the ones that I finished on the way. A jump to the last page
 * of another chapter does not count as reading it.
 */
export const finishedBetween = (before: Look | undefined, now: Look): ChapterEnd[] => {
  if (!before) return [];
  const end = ({ href, label, page }: Look): ChapterEnd => ({ href, label, page });
  const sameChapter = before.href === now.href && before.label === now.label;
  const list: ChapterEnd[] = [];
  // I opened the book on the last page of a chapter, and read on from there.
  if (before.opened && !sameChapter && before.fraction >= 0.999) list.push(end(before));
  // A chapter with one page: I must have come from the end of the one before.
  if (now.fraction >= 0.999 && (sameChapter || before.fraction >= 0.999)) list.push(end(now));
  return list;
};

const looks = new Map<string, Look>();
const ends = new Map<string, ChapterEnd[]>();

useReaderProgressStore.subscribe(({ progresses }, { progresses: old }) => {
  for (const [bookKey, progress] of Object.entries(progresses)) {
    if (!progress || progress === old[bookKey]) continue;
    const data = useBookDataStore.getState().getBookData(bookKey);
    if (!data?.book) continue;
    const fixed = data.isFixedLayout;
    const limits = chapterLimits(progress, data.bookDoc, fixed);
    const place = fixed ? { current: progress.index } : progress.pageinfo;
    const page = pdfExtras(data.bookDoc)?.filePage(progress.index) ?? progress.index;
    const look = {
      href: progress.sectionHref ?? '',
      label: progress.sectionLabel ?? '',
      page: fixed ? page + 1 : null,
      fraction: chapterFraction(place, limits.start, limits.end),
    };
    const before = looks.get(bookKey);
    const samePage = before && before.fraction === look.fraction && before.href === look.href;
    const finished = finishedBetween(before, look);
    if (finished.length) ends.set(bookKey, [...(ends.get(bookKey) ?? []), ...finished]);
    looks.set(bookKey, { ...look, opened: !before || (before.opened && samePage) });
  }
  for (const bookKey of looks.keys()) {
    if (!(bookKey in progresses)) looks.delete(bookKey);
  }
});

export const reportPosition = async (bookKey: string, config: BookConfig): Promise<void> => {
  if (!isTauriAppPlatform()) return;
  const progress = getBookProgress(bookKey);
  const data = useBookDataStore.getState().getBookData(bookKey);
  if (!progress || !data?.book) return;
  const hash = data.book.hash;
  const position = toPosition(
    config,
    progress,
    chapterLimits(progress, data.bookDoc, data.isFixedLayout),
    data.isFixedLayout,
    secondsSince(hash, Date.now()),
    ends.get(bookKey) ?? [],
  );
  ends.delete(bookKey);
  // With double pages split, the reader counts halves. The library counts pages of the file.
  const pdf = pdfExtras(data.bookDoc);
  if (pdf && position.pages) {
    position.page = pdf.filePage(progress.index) + 1;
    position.pages = pdf.filePage(position.pages - 1) + 1;
  }
  try {
    await ask('save_progress', { book_key: hash, position });
  } catch (error) {
    // The reader has already saved the place in its own file.
    console.warn('The library could not note the progress:', error);
  }
};
