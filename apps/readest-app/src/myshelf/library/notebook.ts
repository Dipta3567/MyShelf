import type { Book, BookNote } from '@/types/book';
import type { AppService } from '@/types/system';
import type { SystemSettings } from '@/types/settings';
import { ask, type Row } from './api';

export type NoteKind = 'highlight' | 'note' | 'bookmark' | 'review';

export interface NoteItem {
  id: string;
  kind: NoteKind;
  /** The words in the book. */
  quote: string;
  /** What I wrote. */
  note: string;
  color: string;
  place: string;
  page: number | null;
  changed: number;
}
export interface NotedBook {
  key: string;
  title: string;
  author: string;
  /** Null when the library does not have the file any more. The notes stay. */
  row: Row | null;
  items: NoteItem[];
}

export const toItem = (note: BookNote): NoteItem => ({
  id: note.id,
  kind:
    note.type === 'bookmark'
      ? 'bookmark'
      : note.note || note.type !== 'annotation'
        ? 'note'
        : 'highlight',
  quote: note.text ?? '',
  note: note.note ?? '',
  color: note.color ?? '',
  place: note.cfi,
  page: note.page ?? null,
  changed: note.updatedAt || note.createdAt || 0,
});

/** Everything that I wrote or marked, in all books that I ever opened, and my reviews. */
export const loadNotebook = async (
  appService: AppService,
  settings: SystemSettings,
): Promise<NotedBook[]> => {
  const found = new Map<string, NotedBook>();
  const books: Book[] = (await appService.loadLibraryBooks()).filter((book) => !book.deletedAt);
  for (const book of books) {
    const config = await appService.loadBookConfig(book, settings);
    const items = (config.booknotes ?? []).filter((note) => !note.deletedAt).map(toItem);
    if (!items.length) continue;
    const { hash: key, title, author } = book;
    found.set(key, { key, title, author, row: null, items });
  }
  const rows = await ask<{ row: Row; review: string }[]>('notebook', { keys: [...found.keys()] });
  for (const { row, review } of rows) {
    const key = row.book_key ?? `file-${row.file}`;
    const book = found.get(key) ?? { key, title: '', author: '', row, items: [] };
    // The library knows the title that I may have corrected.
    Object.assign(book, { title: row.title, author: row.author, row });
    if (review) {
      const nothing = { quote: '', color: '', place: '', page: null, changed: 0 };
      book.items.unshift({ ...nothing, id: `review-${key}`, kind: 'review', note: review });
    }
    found.set(key, book);
  }
  return [...found.values()].sort((a, b) => a.title.localeCompare(b.title));
};

const plain = (text: string) => text.normalize('NFC').toLocaleLowerCase();

/** Every word has to be in the note, its quote, the title or the author. */
export const filterNotebook = (
  books: NotedBook[],
  search: string,
  kinds: ReadonlySet<NoteKind>,
): NotedBook[] => {
  const words = plain(search).split(/\s+/).filter(Boolean);
  return books
    .map((book) => ({
      ...book,
      items: book.items.filter((item) => {
        if (kinds.size && !kinds.has(item.kind)) return false;
        const text = plain(`${item.quote} ${item.note} ${book.title} ${book.author}`);
        return words.every((word) => text.includes(word));
      }),
    }))
    .filter((book) => book.items.length);
};

/** Signs with a meaning in Markdown would change how the text looks. */
const safe = (text: string) => text.replace(/([\\`*_[\]<>#])/g, '\\$1');
const quoted = (text: string) =>
  text
    .split(/\r?\n/)
    .map((line) => `> ${safe(line)}`)
    .join('\n');

export const toMarkdown = (books: NotedBook[], words: Record<NoteKind | 'page', string>): string =>
  books
    .map((book) => {
      const parts = book.items.map((item) => {
        const page = item.page ? `, ${words.page} ${item.page}` : '';
        const lines = [`**${words[item.kind]}${page}**`];
        if (item.quote) lines.push(quoted(item.quote));
        if (item.note) lines.push(safe(item.note));
        return lines.join('\n\n');
      });
      const author = book.author ? `*${safe(book.author)}*\n\n` : '';
      return `# ${safe(book.title)}\n\n${author}${parts.join('\n\n---\n\n')}\n`;
    })
    .join('\n');
