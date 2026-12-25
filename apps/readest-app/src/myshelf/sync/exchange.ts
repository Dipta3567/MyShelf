import type { Book, BookConfig } from '@/types/book';
import type { CustomFont } from '@/styles/fonts';
import type { PageStatEvent, StatBook } from '@/types/statistics';
import type { AppService } from '@/types/system';
import type { SystemSettings } from '@/types/settings';
import type { EnvConfigType } from '@/services/environment';
import { isTauriAppPlatform } from '@/services/environment';
import { mergeBookConfig } from '@/services/sync/file/merge';
import { buildRemotePayload, type RemoteBookConfig } from '@/services/sync/file/wire';
import { mergeEntries } from '@/services/vocabulary/entry';
import {
  parseVocabularyFile,
  readVocabularyFile,
  serializeVocabulary,
  writeVocabularyFile,
} from '@/services/vocabulary/persistence';
import { StatisticsDb } from '@/services/statistics/statisticsDb';
import { useCustomFontStore } from '@/store/customFontStore';
import { useLibraryStore } from '@/store/libraryStore';
import { useSettingsStore } from '@/store/settingsStore';
import { useVocabularyStore } from '@/store/vocabularyStore';
import { ask, type Opened } from '../library/api';
import { toReaderBook } from '../library/openBook';
import { limitData, type Part } from './parts';

/** The library's part of a backup file (crates/myshelf-core/src/exchange.rs). */
export const LIBRARY_BACKUP_FILENAME = 'myshelf.json';

export interface ImportReport {
  books: number;
  changed: number;
  waiting: number;
  shelves: number;
}

export const exportLibrary = async (): Promise<string | null> =>
  isTauriAppPlatform() ? JSON.stringify(await ask('export')) : null;

export const importLibrary = (text: string): Promise<ImportReport> =>
  ask<ImportReport>('import', { data: JSON.parse(text) });

/** What one device tells the other in a Wi-Fi sync. No files, and no paths. */
export interface DeviceData {
  kind: 'myshelf-sync';
  version: 1;
  library: unknown;
  /** Place, bookmarks, highlights and notes of every book that was opened. */
  configs: RemoteBookConfig[];
  books: Pick<Book, 'hash' | 'format' | 'title' | 'author'>[];
  vocabulary: string;
  /** Each page read, with its time. The dashboard of the reader adds them up. */
  statistics?: { books: StatBook[]; events: PageStatEvent[] };
  fonts?: { name: string; data: string }[];
  /** Page settings for all books. */
  settings?: Record<string, unknown>;
}

/** The two devices exchange one message, and it has to fit into memory. */
const FONT_BYTES = 40 << 20;
/** Own CSS and text replacements change what a book says, so they stay on their device. */
const PRIVATE_SETTINGS = ['userStylesheet', 'userUIStylesheet', 'proofreadRules'];

export interface SyncReport extends ImportReport {
  /** Books with new places, bookmarks, highlights or notes. */
  notes: number;
  words: number;
  fonts: number;
  settings: boolean;
  jumps: Jump[];
}

type Place = Pick<BookConfig, 'progress' | 'location' | 'xpointer'>;

/** The later place wins. When it is far behind the other one, I may choose the other one. */
export interface Jump {
  book: Book;
  now: number;
  further: number;
  place: Place;
  /** The library's facts about the further place. */
  library: unknown;
}

/** From here on a step back is more than leafing through a few pages. */
const FAR_BEHIND = 0.05;

const partOf = ({ progress }: Place): number =>
  progress && progress[1] > 0 ? progress[0] / progress[1] : 0;

/** The place that lost although it is much further in the book. */
export const lostPlace = (merged: Place, places: Place[]): Place | undefined =>
  places.find((place) => !!place.location && partOf(place) - partOf(merged) >= FAR_BEHIND);

const toText = (bytes: ArrayBuffer): Promise<string> =>
  new Promise((good, bad) => {
    const reader = new FileReader();
    reader.onload = () => good(String(reader.result).split(',')[1] ?? '');
    reader.onerror = () => bad(reader.error);
    reader.readAsDataURL(new Blob([bytes]));
  });
const toBytes = (text: string) => Uint8Array.from(atob(text), (letter) => letter.charCodeAt(0));

const gatherFonts = async (appService: AppService): Promise<DeviceData['fonts']> => {
  const fonts: NonNullable<DeviceData['fonts']> = [];
  let size = 0;
  for (const font of useCustomFontStore.getState().getAvailableFonts()) {
    const file = await appService.openFile(font.path, 'Fonts');
    size += file.size;
    if (size > FONT_BYTES) throw new Error('Your fonts are too large for a sync (40 MB)');
    const name = font.path.split(/[\\/]/).pop()!;
    fonts.push({ name, data: await toText(await file.arrayBuffer()) });
  }
  return fonts;
};

/** Adds the fonts that this device does not have yet. */
const takeFonts = async (
  envConfig: EnvConfigType,
  fonts: NonNullable<DeviceData['fonts']>,
): Promise<number> => {
  const appService = await envConfig.getAppService();
  const store = useCustomFontStore.getState();
  await store.loadCustomFonts(envConfig);
  let added = 0;
  for (const { name, data } of fonts) {
    const info = await appService.importFont(new File([toBytes(data)], name));
    if (!info) continue;
    const { path, ...details } = info;
    const known = info.contentId ? store.findByContentId(info.contentId) : undefined;
    if (known && !known.deletedAt) {
      await appService.deleteFont({ ...details, id: path, path } as CustomFont);
      continue;
    }
    store.addFont(path, details);
    added++;
  }
  if (added) await store.saveCustomFonts(envConfig);
  return added;
};

/** Only settings that this device knows too, and only with the same kind of value. */
export const mergeSettings = <T extends object>(mine: T, theirs: Record<string, unknown>): T => {
  const merged = { ...mine } as Record<string, unknown>;
  for (const [name, value] of Object.entries(mine)) {
    const other = theirs[name];
    if (PRIVATE_SETTINGS.includes(name) || other === undefined || other === null) continue;
    if (typeof other === typeof value && Array.isArray(other) === Array.isArray(value))
      merged[name] = other;
  }
  return merged as T;
};

const isWorthTelling = (config: BookConfig) => !!config.location || !!config.booknotes?.length;

export const gather = async (
  appService: AppService,
  settings: SystemSettings,
  parts: Part[],
): Promise<DeviceData> => {
  const configs: RemoteBookConfig[] = [];
  const books: DeviceData['books'] = [];
  for (const book of await appService.loadLibraryBooks()) {
    if (book.deletedAt) continue;
    const config = await appService.loadBookConfig(book, settings);
    if (!isWorthTelling(config)) continue;
    configs.push(buildRemotePayload(book, config, ''));
    const { hash, format, title, author } = book;
    books.push({ hash, format, title, author });
  }
  await useVocabularyStore.getState().flush();
  const shown = Object.entries(settings.globalViewSettings).filter(
    ([name]) => !PRIVATE_SETTINGS.includes(name),
  );
  const data: DeviceData = {
    kind: 'myshelf-sync',
    version: 1,
    library: await ask('export'),
    configs,
    books,
    vocabulary: serializeVocabulary(await readVocabularyFile(appService)),
    statistics: parts.includes('statistics')
      ? await (await StatisticsDb.open(appService)).getEventsForPush(0)
      : undefined,
    fonts: parts.includes('fonts') ? await gatherFonts(appService) : undefined,
    settings: Object.fromEntries(shown),
  };
  return limitData(data, parts);
};

/** The data comes from another device. A book's key becomes a folder name, so it is checked. */
export const readDeviceData = (text: string): DeviceData => {
  const data = JSON.parse(text) as Partial<DeviceData> | null;
  if (data?.kind !== 'myshelf-sync') throw new Error('This is not from MyShelf');
  if (data.version !== 1) throw new Error('The other device has another version of MyShelf');
  const goodKey = (key: unknown) => typeof key === 'string' && /^[a-zA-Z0-9]{8,64}$/.test(key);
  const goodStatistics = ({ books, events }: NonNullable<DeviceData['statistics']>) =>
    Array.isArray(books) &&
    books.every((book) => goodKey(book?.bookMd5)) &&
    Array.isArray(events) &&
    events.every(
      (event) =>
        goodKey(event?.bookMd5) &&
        [event.page, event.startTime, event.duration, event.totalPages].every(Number.isFinite),
    );
  const goodConfig = (item: RemoteBookConfig) =>
    goodKey(item?.bookHash) &&
    typeof item.config === 'object' &&
    item.config !== null &&
    Array.isArray(item.booknotes) &&
    item.booknotes.every((note) => typeof note?.id === 'string' && typeof note.cfi === 'string');
  if (
    !Array.isArray(data.configs) ||
    !data.configs.every(goodConfig) ||
    !Array.isArray(data.books) ||
    !data.books.every((book) => goodKey(book?.hash) && typeof book.title === 'string') ||
    typeof data.vocabulary !== 'string' ||
    (data.statistics !== undefined && !goodStatistics(data.statistics)) ||
    (data.fonts !== undefined &&
      !(
        Array.isArray(data.fonts) &&
        data.fonts.every(
          (font) =>
            typeof font?.data === 'string' && /^[^\\/:*?"<>|]+\.(ttf|otf|woff2?)$/i.test(font.name),
        )
      )) ||
    (data.settings !== undefined && (typeof data.settings !== 'object' || !data.settings)) ||
    !data.library
  ) {
    throw new Error('The data of the other device is damaged');
  }
  return data as DeviceData;
};

/** Settings of the page belong to each device. Only these fields are taken over. */
const FIELDS = ['progress', 'location', 'xpointer', 'updatedAt'] as const;

export const mergeConfig = (mine: BookConfig, theirs: RemoteBookConfig): BookConfig => {
  const config = Object.fromEntries(
    FIELDS.filter((field) => field in theirs.config).map((field) => [field, theirs.config[field]]),
  );
  return mergeBookConfig(mine, { ...theirs, config }).config;
};

const same = (a: BookConfig, b: BookConfig) =>
  FIELDS.every((field) => JSON.stringify(a[field]) === JSON.stringify(b[field])) &&
  JSON.stringify(a.booknotes ?? []) === JSON.stringify(b.booknotes ?? []);

/** Adds everything newer from the other device to mine. Nothing of mine is lost. */
export const takeIn = async (
  envConfig: EnvConfigType,
  settings: SystemSettings,
  given: DeviceData,
  parts: Part[],
): Promise<SyncReport> => {
  if (!parts.length) {
    const nothing = { books: 0, changed: 0, waiting: 0, shelves: 0 };
    return { ...nothing, notes: 0, words: 0, fonts: 0, settings: false, jumps: [] };
  }
  const data = limitData(given, parts);
  const appService = await envConfig.getAppService();
  const before = await ask<LibraryFacts>('export');
  const jumps: Jump[] = [];
  // First the library: it refuses data from a device with a wrong clock.
  const report = await ask<ImportReport>('import', { data: data.library });

  const known = new Map((await appService.loadLibraryBooks()).map((book) => [book.hash, book]));
  const added: Book[] = [];
  let notes = 0;
  for (const theirs of data.configs) {
    const told = data.books.find((book) => book.hash === theirs.bookHash);
    let book = known.get(theirs.bookHash);
    if (!book || book.deletedAt) {
      const here = await ask<Opened | null>('open_key', { book_key: theirs.bookHash });
      book = here
        ? toReaderBook(here, book, Date.now())
        : ({ ...told, hash: theirs.bookHash } as Book);
      if (here) added.push(book);
    }
    const mine = await appService.loadBookConfig(book, settings);
    const merged = mergeConfig(mine, theirs);
    const further = lostPlace(merged, [mine, theirs.config]);
    if (further) {
      const facts = further === mine ? before : (data.library as LibraryFacts);
      const place = facts.books?.[book.hash]?.place;
      const times = [before, data.library as LibraryFacts].map(
        (side) => side.books?.[book.hash]?.place?.[1] ?? 0,
      );
      jumps.push({
        book,
        now: partOf(merged),
        further: partOf(further),
        place: further,
        library: place && {
          ...before,
          books: { [book.hash]: { place: [place[0], Math.max(...times)] } },
          sessions: [],
          shelves: [],
        },
      });
    }
    if (same(mine, merged)) continue;
    await appService.createDir(book.hash, 'Books', true);
    await appService.saveBookConfig(book, merged, settings);
    notes++;
  }
  if (added.length) await useLibraryStore.getState().updateBooks(envConfig, added);

  const words = new Map((await readVocabularyFile(appService)).map((word) => [word.id, word]));
  const wordsBefore = JSON.stringify([...words.values()]);
  const count = words.size;
  for (const word of parseVocabularyFile(data.vocabulary)) {
    const mine = words.get(word.id);
    words.set(word.id, mine ? mergeEntries(mine, word) : word);
  }
  if (JSON.stringify([...words.values()]) !== wordsBefore) {
    await writeVocabularyFile(appService, [...words.values()]);
    if (useVocabularyStore.getState().loaded) {
      useVocabularyStore.setState({ loaded: false });
      await useVocabularyStore.getState().load(appService);
    }
  }
  if (data.statistics) {
    // Time of the same page is counted once, however often the devices meet.
    const statistics = await StatisticsDb.open(appService);
    await statistics.applyRemoteEvents(data.statistics.books, data.statistics.events);
  }
  const fonts = data.fonts?.length ? await takeFonts(envConfig, data.fonts) : 0;
  if (data.settings) {
    const latest = useSettingsStore.getState().settings;
    const globalViewSettings = mergeSettings(latest.globalViewSettings, data.settings);
    const next = { ...latest, globalViewSettings };
    useSettingsStore.getState().setSettings(next);
    await useSettingsStore.getState().saveSettings(envConfig, next);
  }
  return { ...report, notes, words: words.size - count, fonts, settings: !!data.settings, jumps };
};

interface LibraryFacts {
  books?: Record<string, { place?: [unknown, number] | null }>;
}

/** Goes to the further place after all. It is the newest one now, so the next sync passes it on. */
export const goFurther = async (
  appService: AppService,
  settings: SystemSettings,
  { book, place, library }: Jump,
): Promise<void> => {
  const config = await appService.loadBookConfig(book, settings);
  const known = (library as LibraryFacts | undefined)?.books?.[book.hash]?.place;
  // Later than both old places, also when the clock of the other device is a little ahead.
  const time = Math.max(Date.now(), (config.updatedAt ?? 0) + 1, (known?.[1] ?? 0) + 1);
  const { progress, location, xpointer } = place;
  await appService.saveBookConfig(
    book,
    { ...config, progress, location, xpointer, updatedAt: time },
    settings,
  );
  if (!known) return;
  await ask('import', {
    data: {
      ...(library as LibraryFacts),
      made: time,
      books: { [book.hash]: { place: [known[0], time] } },
    },
  });
};
