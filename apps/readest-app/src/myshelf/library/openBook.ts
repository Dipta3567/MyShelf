import type { useRouter } from 'next/navigation';
import type { Book, BookFormat } from '@/types/book';
import type { AppService } from '@/types/system';
import type { EnvConfigType } from '@/services/environment';
import { useLibraryStore } from '@/store/libraryStore';
import { useSettingsStore } from '@/store/settingsStore';
import { EXTS } from '@/libs/document';
import { getCoverFilename } from '@/utils/book';
import { navigateToReader, showReaderWindow } from '@/utils/nav';
import { ask, type Opened } from './api';
import { useLibraryScreen } from './store';

/** ".azw3" and the like as the reader's own name of the format. */
export const readerFormat = (format: string): BookFormat => {
  const names = Object.entries(EXTS) as [BookFormat, string][];
  return names.find(([, ext]) => ext === format)?.[0] ?? (format.toUpperCase() as BookFormat);
};

/** Chapters of these start at a page number. */
export const isPaged = (format: string): boolean => format === 'pdf' || format === 'djvu';

/** Where a chapter starts, in the reader's own words: a file in the EPUB, or the address of a page. */
export const chapterTarget = (format: string, place: string): string =>
  isPaged(format) ? `epubcfi(/6/${Math.max(1, Number(place)) * 2})` : place;

/**
 * Readest's reader looks books up in its own small list (library.json). Only
 * books that were opened are in there, as "read in place": the reader keeps my
 * position and notes for them, and never touches the file itself.
 */
export const toReaderBook = (opened: Opened, before: Book | undefined, now: number): Book => {
  const { row } = opened;
  return {
    createdAt: now,
    ...before,
    hash: opened.key,
    format: readerFormat(opened.format),
    title: row.title,
    author: row.author,
    filePath: opened.path,
    updatedAt: now,
    deletedAt: null,
  };
};

const addToReader = async (
  envConfig: EnvConfigType,
  appService: AppService,
  opened: Opened,
): Promise<Book> => {
  const store = useLibraryStore.getState();
  if (!store.libraryLoaded) store.setLibrary(await appService.loadLibraryBooks());
  const book = toReaderBook(
    opened,
    useLibraryStore.getState().getBookByHash(opened.key),
    Date.now(),
  );
  const cover = getCoverFilename(book);
  if (opened.cover && !(await appService.exists(cover, 'Books'))) {
    try {
      await appService.createDir(book.hash, 'Books', true);
      await appService.copyFile(opened.cover, 'None', cover, 'Books');
    } catch (error) {
      // The book can be read without its cover.
      console.warn('The cover could not be copied for the reader:', error);
    }
  }
  book.coverImageUrl = await appService.generateCoverImageUrl(book);
  await useLibraryStore.getState().updateBooks(envConfig, [book]);
  return book;
};

/** Opens files of the library in the reader. Several files open side by side. */
export const openFiles = async (
  router: ReturnType<typeof useRouter>,
  envConfig: EnvConfigType,
  files: number[],
  place?: string,
  /** Words near `place` to show, with the words before them. */
  find?: [before: string, found: string],
): Promise<void> => {
  const appService = await envConfig.getAppService();
  const keys: string[] = [];
  let target = place;
  for (const file of files) {
    const opened = await ask<Opened>('open', { file });
    // A ZIP is no book. It shows what is inside.
    if (opened.format === 'zip') {
      useLibraryScreen.getState().setOpen({ what: 'inside', file });
      return;
    }
    const book = await addToReader(envConfig, appService, opened);
    keys.push(book.hash);
    target ??= await placeFromOtherCopy(appService, book, opened);
  }
  const words = find ? `&highlight=search&find=${encodeURIComponent(JSON.stringify(find))}` : '';
  const query =
    target && files.length === 1 ? `cfi=${encodeURIComponent(target)}${words}` : undefined;
  if (appService.hasWindow && useSettingsStore.getState().settings.openBookInNewWindow) {
    await showReaderWindow(appService, keys, query);
  } else {
    navigateToReader(router, keys, query);
  }
};

/** Files for the window "Send to a nearby device". The files are only read. A ZIP is no book. */
export const booksToSend = async (files: number[]): Promise<{ books: Book[]; left: number }> => {
  const books: Book[] = [];
  for (const file of files) {
    const opened = await ask<Opened>('open', { file });
    if (opened.format !== 'zip') books.push(toReaderBook(opened, undefined, Date.now()));
  }
  return { books, left: files.length - books.length };
};

/**
 * Progress that I copied from another version of the book has a chapter, but no
 * exact place, because the reader's address of a place fits only one file.
 */
const placeFromOtherCopy = async (
  appService: AppService,
  book: Book,
  opened: Opened,
): Promise<string | undefined> => {
  const { row } = opened;
  if (row.chapter === null || row.fraction <= 0) return undefined;
  const config = await appService.loadBookConfig(book, useSettingsStore.getState().settings);
  if (config.location) return undefined;
  const { chapters } = await ask<{ chapters?: { place: string }[] }>('details', { file: row.file });
  const place = chapters?.[row.chapter]?.place;
  return place ? chapterTarget(row.format, place) : undefined;
};

/** A path that Windows or Android gave to the app. Null when it is not in the library. */
export const findPath = (path: string): Promise<number | null> =>
  ask<number | null>('find_path', { path });

/**
 * The drive letter of a portable drive can change, and the permission to read a
 * file ends with the app. So the reader asks for the path each time it opens a book.
 */
export const refreshPath = async (book: Book): Promise<void> => {
  if (!book.filePath) return;
  try {
    const opened = await ask<Opened | null>('open_key', { book_key: book.hash });
    if (opened) book.filePath = opened.path;
  } catch (error) {
    // The reader shows its own message if the file cannot be opened.
    console.warn('The library does not have this file now:', error);
  }
};
