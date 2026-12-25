import { EXTS } from '@/libs/document';
import type { Book } from '@/types/book';
import type { SystemSettings } from '@/types/settings';

/**
 * A backup is a file like any other, so it is checked before anything is restored: the names in it,
 * and the settings that belong to this device.
 */
export class HarmfulBackupError extends Error {
  constructor(what: string) {
    super(`This backup was refused, nothing was restored: ${what}`);
    this.name = 'HarmfulBackupError';
  }
}

/** The name of one folder. An empty one would mean the folder of all books. */
const FOLDER = /^[\w-]{1,200}$/;
export const isFolderName = (name: unknown): name is string =>
  typeof name === 'string' && FOLDER.test(name);

/** The folder of a book. Capital letters are refused: Windows takes `ABC` and `abc` for the same. */
const BOOK_FOLDER = /^[a-z0-9_-]{1,200}$/;

/** Facts and settings are texts. Even those of 10,000 books are far smaller. */
const LARGEST_TEXT = 512 * 1024 * 1024;
/** Books are hardly packed in a backup. What grows more than this was made to fill the disk. */
const ENOUGH = 64 * 1024 * 1024;
const LARGEST_GROWTH = 200;

export const checkBackupEntries = (
  entries: { filename: string; uncompressedSize?: number; compressedSize?: number }[],
): void => {
  const seen = new Set<string>();
  for (const { filename, uncompressedSize = 0, compressedSize } of entries) {
    const parts = filename.split('/');
    // Windows leaves out dots and spaces at the end of a name, so such a name is another one.
    if (/[\\:\0-\u001f]/.test(filename) || parts.some((part) => !part || /[. ]$/.test(part)))
      throw new HarmfulBackupError('it contains a file that leads to another folder');
    if (parts.length > 1 && !BOOK_FOLDER.test(parts[0]!))
      throw new HarmfulBackupError('it contains a folder that does not belong to a book');
    // My notes are merged by the exact name. Under a similar name they would be replaced.
    const file = parts.at(-1)!;
    if (
      file !== 'config.json' &&
      /^config(\.json|~\d.*)$/i.test(file.normalize('NFKC').replace(/\u017f/g, 's'))
    )
      throw new HarmfulBackupError('it contains notes under a wrong name');
    const name = filename.normalize('NFC').toLowerCase();
    if (seen.has(name)) throw new HarmfulBackupError('it contains the same file twice');
    seen.add(name);
    if (/\.json$/i.test(filename) && uncompressedSize > LARGEST_TEXT)
      throw new HarmfulBackupError('it contains far too much text');
    if (
      compressedSize !== undefined &&
      uncompressedSize > ENOUGH &&
      uncompressedSize > compressedSize * LARGEST_GROWTH
    )
      throw new HarmfulBackupError('it contains a file that unpacks to something giant');
  }
};

/** The books, without the addresses where their files are: those are known only to this device. */
export const checkBackupBooks = (books: unknown): Book[] => {
  if (!Array.isArray(books)) throw new HarmfulBackupError('its list of books is damaged');
  return (books as Partial<Book>[]).map((book) => {
    if (
      typeof book?.hash !== 'string' ||
      !BOOK_FOLDER.test(book.hash) ||
      typeof book.title !== 'string' ||
      !(book.format! in EXTS)
    )
      throw new HarmfulBackupError('its list of books is damaged');
    const own = { ...book };
    for (const name of ['filePath', 'altFilePaths', 'url', 'coverImageUrl'] as const)
      delete own[name];
    return own as Book;
  });
};

type Values = Record<string, unknown>;
const isValues = (value: unknown): value is Values =>
  typeof value === 'object' && value !== null && !Array.isArray(value);

/** Services with an account. A password must never go to an address that only the backup knows. */
const SERVICES = [
  ...['kosync', 'bookorbit', 'grimmory', 'webdav', 's3'],
  ...['readwise', 'hardcover', 'pagebound', 'notion'],
];
const SECRETS = [
  ...['username', 'userkey', 'password', 'apiKey', 'accessKeyId', 'secretAccessKey'],
  ...['customHeaders', 'accessToken', 'refreshToken', 'apiToken', 'oauth'],
];
const hasSecret = (service: Values) =>
  SECRETS.some((name) => {
    const value = service[name];
    return !!value && (typeof value !== 'object' || Object.keys(value).length > 0);
  });
const addressOf = (service: Values) =>
  String(service['serverUrl'] || service['endpoint'] || service['url'] || service['baseUrl'] || '');
/** Lists of servers. */
const LISTS = ['opdsCatalogs', 'absServers', 'customTranslators', 'customTTSServices'];
/** What changes how the app looks and what a book says. The Wi-Fi sync leaves it out, too. */
const OWN_RULES = ['userStylesheet', 'userUIStylesheet', 'proofreadRules'] as const;

/** Takes out what belongs to this device. `ownPaths` is the list that is used when making a backup. */
export const cleanBackupSettings = (
  backup: unknown,
  current: SystemSettings,
  ownPaths: readonly string[],
): Partial<SystemSettings> => {
  if (!isValues(backup)) throw new HarmfulBackupError('its settings are damaged');
  const clean = structuredClone(backup);
  for (const path of ownPaths) {
    const parts = path.split('.');
    let place: unknown = clean;
    for (const part of parts.slice(0, -1)) place = (place as Values | null)?.[part];
    if (typeof place === 'object' && place !== null) delete (place as Values)[parts.at(-1)!];
  }
  for (const service of SERVICES) {
    const own = (current as unknown as Values)[service];
    if (isValues(own) && hasSecret(own)) delete clean[service];
  }
  // The folder of a dictionary, a font or a picture is removed together with it.
  const list = clean['customDictionaries'];
  if (Array.isArray(list))
    clean['customDictionaries'] = list.filter((item: unknown) =>
      isFolderName((item as Values | null)?.['bundleDir']),
    );
  for (const name of ['customFonts', 'customTextures']) {
    const items = clean[name];
    if (Array.isArray(items))
      clean[name] = items.filter(
        (item: unknown) =>
          isValues(item) && (item['bundleDir'] === undefined || isFolderName(item['bundleDir'])),
      );
  }
  return clean as Partial<SystemSettings>;
};

/** Something in a backup that is useful if it is mine, and dangerous if a stranger wrote it. */
export interface Doubt {
  kind: 'server' | 'rules';
  name: string;
}

/**
 * Finds servers, accounts and own rules that this device does not have yet. `safe` is the same
 * without them. They are only taken over after I said that the backup is my own.
 */
export const doubtsAbout = (
  clean: Partial<SystemSettings>,
  current: SystemSettings,
): { doubts: Doubt[]; safe: Partial<SystemSettings> } => {
  const doubts: Doubt[] = [];
  const safe = structuredClone(clean) as Values;
  const own = current as unknown as Values;
  for (const name of SERVICES) {
    const [theirs, mine] = [safe[name], isValues(own[name]) ? own[name] : {}];
    if (theirs === undefined) continue;
    const address = isValues(theirs) ? addressOf(theirs) : '';
    if (
      !isValues(theirs) ||
      hasSecret(theirs) ||
      (address && address !== addressOf(mine)) ||
      (theirs['enabled'] && !mine['enabled'])
    ) {
      doubts.push({ kind: 'server', name: address || name });
      delete safe[name];
    }
  }
  for (const name of LISTS) {
    const theirs = safe[name];
    if (!Array.isArray(theirs)) {
      delete safe[name];
      continue;
    }
    const known = new Set(
      (Array.isArray(own[name]) ? own[name] : []).filter(isValues).map(addressOf),
    );
    const unknown = theirs.filter(
      (item) => !isValues(item) || hasSecret(item) || !known.has(addressOf(item)),
    );
    for (const item of unknown)
      doubts.push({ kind: 'server', name: (isValues(item) && addressOf(item)) || name });
    if (unknown.length) delete safe[name];
  }
  const look = safe['globalViewSettings'];
  if (isValues(look)) {
    const mine = isValues(own['globalViewSettings']) ? own['globalViewSettings'] : {};
    for (const name of OWN_RULES) {
      const theirs = look[name];
      if (theirs === undefined) continue;
      const isEmpty = !theirs || (Array.isArray(theirs) && !theirs.length);
      if (isEmpty || JSON.stringify(theirs) === JSON.stringify(mine[name])) continue;
      doubts.push({ kind: 'rules', name });
      delete look[name];
    }
  }
  return { doubts, safe: safe as Partial<SystemSettings> };
};

/** Notes of a book that I have already: the backup adds notes, but no rules of its own. */
export const keepOwnRules = <T extends { viewSettings?: object }>(merged: T, mine: T): T => {
  if (!isValues(merged.viewSettings)) return merged;
  const look: Values = { ...merged.viewSettings };
  const own = (mine.viewSettings ?? {}) as Values;
  for (const name of OWN_RULES) {
    if (own[name] === undefined) delete look[name];
    else look[name] = own[name];
  }
  return { ...merged, viewSettings: look };
};
