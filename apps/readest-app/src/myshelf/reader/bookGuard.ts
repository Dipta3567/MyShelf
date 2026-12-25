import { sanitizePage } from '@/services/transformers/sanitizer';
import { disarm, isTooMuch } from './pageText';
import { tidyCss } from './remoteCss';

/**
 * Prepares the files of a book for the reader package (foliate-js). The package itself stays as it
 * is, so it can still be updated.
 *
 * 1. EPUB: addresses in style rules are written plainly first.
 * 2. EPUB: every file gets the type that a browser would give it.
 * 3. MOBI, AZW, AZW3, FB2: their pages are cleaned like those of an EPUB.
 */

/** What the guard needs to know of a book of the reader package. */
interface OpenBook {
  sections?: unknown[] | null;
  resources?: { manifest?: ManifestItem[] };
  destroy?: () => void;
}
type LoadText = (name: string) => Promise<string | null> | null;
interface ManifestItem {
  href: string;
  mediaType?: string | null;
}

const PAGES = ['application/xhtml+xml', 'text/html', 'image/svg+xml'];
const ENDINGS: Record<string, string> = {
  css: 'text/css',
  xhtml: 'application/xhtml+xml',
  html: 'text/html',
  htm: 'text/html',
  svg: 'image/svg+xml',
};

/**
 * The kind of a file as a browser would write it. A browser takes a file without a (correct) type
 * as a style sheet. So a name that says nothing becomes "some bytes", which it never does.
 */
export const honestType = (type: string | null | undefined, name = ''): string => {
  const plain = (type ?? '').split(';')[0]!.trim().toLowerCase();
  if (/^[a-z\d][\w.+-]*\/[a-z\d][\w.+-]*$/.test(plain) && !plain.includes('unknown')) return plain;
  const ending = /\.([a-z]+)$/i.exec(name)?.[1]?.toLowerCase() ?? '';
  return ENDINGS[ending] ?? 'application/octet-stream';
};

const LONG_GAP = /\s{30}/;
/** A usual style sheet has some hundred addresses. The patterns go over the rest for each one. */
const isHard = (css: string) =>
  LONG_GAP.test(css) ||
  (css.length > 1000 &&
    (isTooMuch(css) || (css.match(/url\(|@import/gi)?.length ?? 0) * css.length > 50_000_000));

const calmSrcset = (value: string) => {
  const plain = value.trim().replace(/\s+/g, ' ');
  return plain.length > 20_000 ? '' : plain;
};

/** Changes a page only if it would hurt, so that all places in normal books stay the same. */
export const calmPage = (text: string, type: string): string => {
  // Names of attributes and elements cannot be hidden, only their content.
  if (!/style|srcset|<\?|<!--[\s\S]{1000}/i.test(text)) return text;
  const xml = type !== 'text/html';
  let doc = new DOMParser().parseFromString(text, type as DOMParserSupportedType);
  let isPage = xml;
  // The reader package reads a broken page as HTML too.
  if (xml && (doc.querySelector('parsererror') || !doc.documentElement?.namespaceURI)) {
    doc = new DOMParser().parseFromString(text, 'text/html');
    isPage = false;
  }
  let changed = false;
  const change = (old: string, calm: string, write: (calm: string) => void) => {
    if (calm === old) return;
    write(calm);
    changed = true;
  };
  for (const node of [...doc.childNodes])
    if (node instanceof ProcessingInstruction && LONG_GAP.test(node.data)) {
      node.remove();
      changed = true;
    }
  const comments = document.createNodeIterator(doc, NodeFilter.SHOW_COMMENT);
  for (let node = comments.nextNode(); node; node = comments.nextNode())
    if (node.nodeValue!.length > 1000) {
      node.nodeValue = '';
      changed = true;
    }
  for (const element of doc.querySelectorAll('style')) {
    const css = element.textContent ?? '';
    if (isHard(css)) change(css, tidyCss(css), (calm) => (element.textContent = calm));
  }
  for (const element of doc.querySelectorAll('[style]')) {
    const css = element.getAttribute('style')!;
    if (isHard(css)) change(css, tidyCss(css), (calm) => element.setAttribute('style', calm));
  }
  for (const element of doc.querySelectorAll('[srcset]')) {
    const set = element.getAttribute('srcset')!;
    if (LONG_GAP.test(set) || set.length > 20_000)
      change(set, calmSrcset(set), (calm) => element.setAttribute('srcset', calm));
  }
  if (!changed) return text;
  return isPage ? new XMLSerializer().serializeToString(doc) : doc.documentElement.outerHTML;
};

/** For an EPUB: give `loadText` to the reader package, then call `watch` with the opened book. */
export const guardEpub = (original: LoadText) => {
  const types = new Map<string, string>();
  // Only pages on their way to the screen. The list of chapters reads all pages at once.
  let showing = 0;
  const calm = (name: string, raw: string | null) => {
    if (!raw || types.get(name) === 'application/octet-stream') return raw;
    const text = disarm(raw);
    if (!showing) return text;
    const type = types.get(name);
    if (type === 'text/css') return tidyCss(text);
    return type && PAGES.includes(type) ? calmPage(text, type) : text;
  };
  return {
    loadText: async (name: string) => calm(name, await original(name)),
    watch: (book: OpenBook) => {
      for (const item of book.resources?.manifest ?? []) {
        item.mediaType = honestType(item.mediaType, item.href);
        types.set(item.href, item.mediaType);
      }
      const whileShowing =
        <A extends unknown[], R>(load: (...args: A) => Promise<R> | R) =>
        async (...args: A) => {
          showing++;
          try {
            return await load(...args);
          } finally {
            showing--;
          }
        };
      for (const section of (book.sections ?? []) as LoadedSection[]) {
        section.load = whileShowing(section.load);
        if (section.loadContent) section.loadContent = whileShowing(section.loadContent);
        if (section.loadHref) section.loadHref = whileShowing(section.loadHref);
      }
    },
  };
};

interface LoadedSection {
  load: () => Promise<string | null> | string | null;
  loadContent?: () => Promise<string | undefined>;
  loadHref?: (href: string) => Promise<string>;
}

/** For MOBI, AZW, AZW3 and FB2: every page is cleaned like the pages of an EPUB. */
export const guardPages = <B extends OpenBook>(book: B): B => {
  const cleaned = new Map<string, Promise<string>>();
  const clean = async (url: string) => {
    const page = await (await fetch(url)).blob();
    let text = '';
    try {
      text = sanitizePage(await page.text());
    } catch (error) {
      console.error('This page could not be cleaned, so it stays empty', error);
    }
    return URL.createObjectURL(new Blob([text], { type: honestType(page.type, '.html') }));
  };
  for (const section of (book.sections ?? []) as LoadedSection[]) {
    const load = section.load.bind(section);
    section.load = async () => {
      const url = await load();
      if (!url) return url;
      const known = cleaned.get(url) ?? clean(url);
      cleaned.set(url, known);
      return known;
    };
  }
  const destroy = book.destroy?.bind(book);
  book.destroy = () => {
    for (const page of cleaned.values()) page.then(URL.revokeObjectURL, () => undefined);
    cleaned.clear();
    destroy?.();
  };
  return book;
};

/**
 * The reader package looks for page breaks and links in a MOBI with patterns. They only take long
 * if thousands of tags are opened and never closed, which no real book does.
 */
export const refuseEndlessTags = () => {
  let length = 0;
  let tags = 0;
  return <T extends ArrayBuffer | Uint8Array>(part: T): T => {
    for (const letter of part instanceof Uint8Array ? part : new Uint8Array(part)) {
      if (letter === 0x3e) length = tags = 0;
      else {
        length++;
        // "<", and "=" for the many attributes of one tag
        if (letter === 0x3c || (letter === 0x3d && tags > 0)) tags++;
        if (tags > 1000 && length > 100_000) throw new Error('This book is damaged');
      }
    }
    return part;
  };
};

/** A normal FB2 has no web pages or names for text inside. With them, it could hide any style. */
export const refuseHiddenStyles = async (file: Blob) => {
  const text = new TextDecoder('latin1').decode(await file.arrayBuffer()).replaceAll('\0', '');
  if (!/<!ENTITY|1999\/xhtml|2000\/svg/i.test(text)) return;
  const count = (letter: string) => text.split(letter).length - 1;
  if (count('{') > 200 || count('(') > 2000 || count('&') > 2000)
    throw new Error('This book is damaged');
};

/** The cover of an FB2 must be one of its own pictures. The package would ask any address. */
export const hasOwnCover = async (file: Blob): Promise<boolean> => {
  const text = new TextDecoder('latin1').decode(await file.arrayBuffer()).replaceAll('\0', '');
  if (/<!(?:DOCTYPE|ENTITY)/i.test(text)) return false;
  const start = /<(?:[\w.-]+:)?coverpage[\s>]/g;
  for (let found = start.exec(text); found; found = start.exec(text)) {
    const end = text.indexOf('coverpage>', start.lastIndex);
    const cover = text.slice(start.lastIndex, end < 0 ? undefined : end);
    for (const [, first] of cover.matchAll(/href\s*=\s*["']?(.)/g)) if (first !== '#') return false;
  }
  return true;
};
