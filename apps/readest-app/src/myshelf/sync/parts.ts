import type { DeviceData } from './exchange';

/** What a sync can carry. Fonts are large and settings belong to a device, so both start switched off. */
export const PARTS = [
  'progress',
  'notes',
  'library',
  'statistics',
  'words',
  'fonts',
  'settings',
] as const;
export type Part = (typeof PARTS)[number];
export type Direction = 'both' | 'send' | 'receive';
export interface SyncChoice {
  parts: Part[];
  direction: Direction;
}

const KEY = 'myshelf.sync';
const FIRST: SyncChoice = {
  parts: ['progress', 'notes', 'library', 'statistics', 'words'],
  direction: 'both',
};

export const getSyncChoice = (): SyncChoice => {
  try {
    const saved = JSON.parse(localStorage.getItem(KEY) ?? 'null') as Partial<SyncChoice> | null;
    if (!saved || !Array.isArray(saved.parts)) return FIRST;
    return {
      parts: PARTS.filter((part) => saved.parts!.includes(part)),
      direction:
        saved.direction === 'send' || saved.direction === 'receive' ? saved.direction : 'both',
    };
  } catch (error) {
    console.warn('The choice for the sync could not be read:', error);
    return FIRST;
  }
};

export const setSyncChoice = (choice: SyncChoice) =>
  localStorage.setItem(KEY, JSON.stringify(choice));

/** Nobody can say whose settings are the right ones, so only a device that just receives takes them. */
export const outgoing = ({ parts, direction }: SyncChoice): Part[] =>
  direction === 'receive' ? [] : parts;
export const incoming = ({ parts, direction }: SyncChoice): Part[] => {
  if (direction === 'send') return [];
  return direction === 'receive' ? parts : parts.filter((part) => part !== 'settings');
};

type Loose = Record<string, unknown>;
interface LibraryPart {
  books?: Record<string, Loose & { facts?: Loose }>;
  sessions?: unknown[];
  shelves?: unknown[];
}

const limitBook = (
  book: Loose & { facts?: Loose },
  has: (part: Part) => boolean,
): Loose | undefined => {
  const facts = Object.fromEntries(
    Object.entries(book.facts ?? {}).filter(([name]) =>
      has(name === 'status' ? 'progress' : 'library'),
    ),
  );
  const { place, finished, read, ...rest } = book;
  const progress = has('progress') ? { place, finished, read } : {};
  return has('progress') || Object.keys(facts).length ? { ...rest, ...progress, facts } : undefined;
};

/** Takes out everything that was not chosen. Used for what leaves and for what arrives. */
export const limitData = (data: DeviceData, parts: Part[]): DeviceData => {
  const has = (part: Part) => parts.includes(part);
  const library = data.library as LibraryPart;
  const books = Object.entries(library.books ?? {}).flatMap(([key, book]) => {
    const limited = limitBook(book, has);
    return limited ? [[key, limited] as const] : [];
  });
  const configs = data.configs
    .map((config) => ({
      ...config,
      config: has('progress') ? config.config : {},
      booknotes: has('notes') ? config.booknotes : [],
    }))
    .filter((config) => has('progress') || config.booknotes.length > 0);
  const kept = new Set(configs.map((config) => config.bookHash));
  return {
    ...data,
    library: {
      ...library,
      books: Object.fromEntries(books),
      sessions: has('statistics') ? library.sessions : [],
      shelves: has('library') ? library.shelves : [],
    },
    configs,
    books: data.books.filter((book) => kept.has(book.hash)),
    vocabulary: has('words') ? data.vocabulary : '[]',
    statistics: has('statistics') ? data.statistics : undefined,
    fonts: has('fonts') ? data.fonts : undefined,
    settings: has('settings') ? data.settings : undefined,
  };
};
