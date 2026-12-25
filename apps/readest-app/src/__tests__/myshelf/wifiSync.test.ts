import { describe, expect, it } from 'vitest';
import type { RemoteBookConfig } from '@/services/sync/file/wire';
import type { BookConfig, BookNote } from '@/types/book';
import {
  type DeviceData,
  lostPlace,
  mergeConfig,
  mergeSettings,
  readDeviceData,
} from '@/myshelf/sync/exchange';
import { readSyncLink, toSyncLink } from '@/myshelf/sync/link';
import { incoming, limitData, outgoing, type Part } from '@/myshelf/sync/parts';

const note = (id: string, updatedAt: number, text: string, deletedAt: number | null = null) =>
  ({ id, type: 'annotation', cfi: 'epubcfi(/6/4)', note: text, updatedAt, deletedAt }) as BookNote;
const remote = (config: Partial<BookConfig>, booknotes: BookNote[] = []) =>
  ({ schemaVersion: 1, bookHash: 'abcdef0123456789', config, booknotes }) as RemoteBookConfig;

describe('the link in the QR code', () => {
  it('comes back as it was', () => {
    const link = {
      addresses: ['192.168.0.7:50123', '10.0.0.2:50123'],
      code: 'ABCDE-12345-FGHJK-6789M',
    };
    expect(readSyncLink(toSyncLink(link))).toEqual(link);
  });

  it.each([
    'https://example.com/?at=1.2.3.4:5&code=X',
    'myshelf://book/abc',
    'myshelf://sync?at=evil.example.com:80&code=X',
    'myshelf://sync?at=192.168.0.7:80',
    '',
  ])('%s is not a sync link', (text) => {
    expect(readSyncLink(text)).toBeNull();
  });
});

describe('notes and places of two devices', () => {
  it('keeps the notes of both, the later text, and what was deleted later', () => {
    const mine = {
      updatedAt: 100,
      location: 'mine',
      booknotes: [note('a', 10, 'old'), note('b', 50, 'only here'), note('c', 20, 'gone')],
    } as BookConfig;
    const merged = mergeConfig(
      mine,
      remote({ updatedAt: 200, location: 'theirs' }, [
        note('a', 30, 'new'),
        note('c', 40, 'gone', 40),
        note('d', 5, 'only there'),
      ]),
    );
    expect(merged.location).toBe('theirs');
    const notes = Object.fromEntries(merged.booknotes!.map((n) => [n.id, n]));
    expect(Object.keys(notes).sort()).toEqual(['a', 'b', 'c', 'd']);
    expect(notes['a']!.note).toBe('new');
    expect(notes['c']!.deletedAt).toBe(40);
  });

  it('keeps my place when I read later, and never takes page settings', () => {
    const mine = {
      updatedAt: 300,
      location: 'mine',
      viewSettings: { zoomLevel: 90 },
    } as BookConfig;
    const theirs = remote({
      updatedAt: 200,
      location: 'theirs',
      viewSettings: { userStylesheet: 'bad' },
    } as Partial<BookConfig>);
    const merged = mergeConfig(mine, theirs);
    expect(merged.location).toBe('mine');
    expect(merged.viewSettings).toEqual({ zoomLevel: 90 });
    const later = mergeConfig({ ...mine, updatedAt: 1 }, theirs);
    expect(later.location).toBe('theirs');
    expect(later.viewSettings).toEqual({ zoomLevel: 90 });
  });
});

describe('when the newest place is far behind', () => {
  const place = (page: number, location = `p${page}`) =>
    ({ progress: [page, 100] as [number, number], location }) as BookConfig;

  it('finds the further place on either device', () => {
    expect(lostPlace(place(10), [place(10), place(60)])?.location).toBe('p60');
    expect(lostPlace(place(10), [place(60), place(10)])?.location).toBe('p60');
  });

  it('does not ask for a few pages, a step forward, or a book without a place', () => {
    expect(lostPlace(place(58), [place(58), place(60)])).toBeUndefined();
    expect(lostPlace(place(60), [place(60), place(10)])).toBeUndefined();
    expect(lostPlace(place(10), [place(10), { progress: [60, 100] }])).toBeUndefined();
    expect(lostPlace({}, [{}, {}])).toBeUndefined();
  });
});

describe('data from another device', () => {
  const good = {
    kind: 'myshelf-sync',
    version: 1,
    library: {},
    configs: [remote({}, [note('a', 1, 'x')])],
    books: [{ hash: 'abcdef0123456789', format: 'EPUB', title: 'T', author: '' }],
    vocabulary: '[]',
  };

  it('is accepted when it is whole', () => {
    expect(readDeviceData(JSON.stringify(good)).configs).toHaveLength(1);
  });

  it.each([
    ['a key that leaves the folder', { configs: [{ ...good.configs[0], bookHash: '../../evil' }] }],
    ['a book key that leaves the folder', { books: [{ ...good.books[0], hash: '..' }] }],
    ['notes that are no list', { configs: [{ ...good.configs[0], booknotes: 5 }] }],
    ['a note without a place', { configs: [{ ...good.configs[0], booknotes: [{ id: 'x' }] }] }],
    ['no library', { library: null }],
  ])('is refused with %s', (_name, change) => {
    expect(() => readDeviceData(JSON.stringify({ ...good, ...change }))).toThrow('damaged');
  });

  it('is refused when it is something else', () => {
    expect(() => readDeviceData('{"a":1}')).toThrow('not from MyShelf');
    expect(() => readDeviceData('null')).toThrow('not from MyShelf');
    expect(() => readDeviceData(JSON.stringify({ ...good, version: 2 }))).toThrow('version');
  });
});

describe('what is synced', () => {
  const data = {
    kind: 'myshelf-sync',
    version: 1,
    library: {
      kind: 'myshelf-exchange',
      books: {
        k1: {
          title: 'T',
          place: [{}, 1],
          read: { 1: [true, false, 1] },
          facts: { status: ['read', 1], rating: [8, 1] },
        },
        k2: { title: 'U', facts: { rating: [2, 1] } },
      },
      sessions: [{ day: 'x' }],
      shelves: [{ uid: 's' }],
    },
    configs: [
      remote({ location: 'here', updatedAt: 5 }, [note('a', 1, 'x')]),
      { ...remote({ location: 'there' }), bookHash: 'fedcba9876543210' },
    ],
    books: [
      { hash: 'abcdef0123456789', format: 'EPUB', title: 'T', author: '' },
      { hash: 'fedcba9876543210', format: 'EPUB', title: 'U', author: '' },
    ],
    vocabulary: '[{"id":"w"}]',
    statistics: { books: [], events: [] },
    fonts: [{ name: 'a.ttf', data: '' }],
    settings: { zoomLevel: 90 },
  } as unknown as DeviceData;

  it('only notes: no place, status, rating, words or times', () => {
    const only = limitData(data, ['notes']);
    expect(only.configs).toHaveLength(1);
    expect(only.configs[0]!.config).toEqual({});
    expect(only.configs[0]!.booknotes).toHaveLength(1);
    expect(only.books.map((book) => book.title)).toEqual(['T']);
    expect(only.library).toMatchObject({ books: {}, sessions: [], shelves: [] });
    expect([only.vocabulary, only.statistics, only.fonts, only.settings]).toEqual([
      '[]',
      undefined,
      undefined,
      undefined,
    ]);
  });

  it('keeps ratings and progress apart', () => {
    const facts = (parts: Part[]) =>
      (limitData(data, parts).library as { books: Record<string, unknown> }).books;
    expect(facts(['library'])).toEqual({
      k1: { title: 'T', facts: { rating: [8, 1] } },
      k2: { title: 'U', facts: { rating: [2, 1] } },
    });
    expect(facts(['progress'])['k1']).toMatchObject({ facts: { status: ['read', 1] } });
    expect(JSON.stringify(facts(['progress']))).not.toContain('rating');
  });

  it('follows the direction, and takes settings only when it just receives', () => {
    const parts: Part[] = ['notes', 'settings'];
    expect(outgoing({ parts, direction: 'receive' })).toEqual([]);
    expect(incoming({ parts, direction: 'send' })).toEqual([]);
    expect(outgoing({ parts, direction: 'both' })).toEqual(parts);
    expect(incoming({ parts, direction: 'both' })).toEqual(['notes']);
    expect(incoming({ parts, direction: 'receive' })).toEqual(parts);
  });

  it('never takes code or unknown settings', () => {
    const mine = { zoomLevel: 100, userStylesheet: '', animated: true };
    const theirs = { zoomLevel: 90, userStylesheet: 'bad', animated: 'yes', other: 1 };
    expect(mergeSettings(mine, theirs)).toEqual({ ...mine, zoomLevel: 90 });
  });

  it.each([
    ['a font outside its folder', { fonts: [{ name: '../a.ttf', data: '' }] }],
    ['a font that is a program', { fonts: [{ name: 'a.exe', data: '' }] }],
    [
      'times that are no numbers',
      { statistics: { books: [], events: [{ bookMd5: 'abcdef0123456789', page: 'x' }] } },
    ],
  ])('refuses %s', (_name, change) => {
    expect(() => readDeviceData(JSON.stringify({ ...data, ...change }))).toThrow('damaged');
    expect(readDeviceData(JSON.stringify(data)).fonts).toHaveLength(1);
  });
});
