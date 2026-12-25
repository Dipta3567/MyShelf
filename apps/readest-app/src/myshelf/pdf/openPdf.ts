import type { BookDoc } from '@/libs/document';
import {
  type Box,
  cutName,
  cutSides,
  half,
  isWide,
  MOST_MARGIN,
  type PageCut,
  printedArea,
  samplePages,
  type Shown,
  shownPages,
  union,
} from './layout';
import { askPdfPassword } from './password';

/*
 * Opens a PDF with the page cuts I chose, and asks for a password when the file has one.
 *
 * Readest's PDF code (packages/foliate-js/pdf.js) stays as it is. It gets its PDF.js library from
 * `globalThis.pdfjsLib`. This module puts a copy there whose `getDocument` gives slightly changed
 * pages: the same page, but with a smaller visible area ("view").
 */

type Viewport = { width: number; height: number };
interface PdfPage {
  view: Box;
  rotate: number;
  getViewport(options: { scale: number; rotation?: number }): Viewport;
  render(options: { canvasContext: CanvasRenderingContext2D; viewport: Viewport }): {
    promise: Promise<void>;
  };
  streamTextContent(options?: unknown): ReadableStream<TextPart>;
  getTextContent(options?: unknown): Promise<TextPart>;
}
interface TextItem {
  str?: string;
  width?: number;
  height?: number;
  transform?: number[];
}
interface TextPart {
  items: TextItem[];
}
interface PdfDocument {
  numPages: number;
  getPage(number: number): Promise<PdfPage>;
  getPageIndex(ref: unknown): Promise<number>;
  getPageLabels(): Promise<string[] | null>;
  getViewerPreferences(): Promise<unknown>;
}
interface LoadingTask {
  promise: Promise<PdfDocument>;
  onPassword: ((update: (password: string | Error) => void, reason: number) => void) | null;
  destroy(): Promise<void>;
}
interface PdfJs {
  getDocument(options: object): LoadingTask;
  PasswordResponses: { INCORRECT_PASSWORD: number };
}
type Holder = typeof globalThis & { pdfjsLib: PdfJs };

export interface PdfOptions extends PageCut {
  /** Only a reader window may ask. Importing in the background must not. */
  askPassword: boolean;
}

/** What MyShelf adds to an opened PDF. */
export interface PdfExtras {
  /** Name of the cut that is in use (see `cutName`). */
  cut: string;
  /** The page of the file (from 0) that is shown as this section. */
  filePage(section: number): number;
  /** The first section that shows this page of the file (both from 0). */
  sectionOf(filePage: number): number;
  /** The visible area of a section, for things that are laid over the page. */
  area(section: number): Promise<{ view: Box; rotate: number }>;
}

/** Passwords typed in this session, so that a new layout does not ask again. */
const passwords = new Map<string, string>();
const SAMPLE_WIDTH = 240;

interface Request {
  file: File;
  options: PdfOptions;
  opened: (extras: PdfExtras) => void;
}
let current: Request | null = null;
let queue: Promise<unknown> = Promise.resolve();

/** Takes private members into account: PDF.js methods must run on the original object. */
const withChanges = <T extends object>(original: T, changes: Partial<T>): T =>
  new Proxy(original, {
    get(target, key) {
      if (key in changes) return changes[key as keyof T];
      const value: unknown = Reflect.get(target, key, target);
      return typeof value === 'function' ? value.bind(target) : value;
    },
  });

/** Where the page is printed on, in PDF coordinates. An empty page gives null. */
const findPrint = async (page: PdfPage): Promise<Box | null> => {
  const [left, bottom, right, top] = page.view;
  const scale = SAMPLE_WIDTH / (right - left);
  const viewport = page.getViewport({ scale, rotation: 0 });
  const canvas = document.createElement('canvas');
  canvas.width = Math.ceil(viewport.width);
  canvas.height = Math.ceil(viewport.height);
  try {
    const context = canvas.getContext('2d', { willReadFrequently: true })!;
    await page.render({ canvasContext: context, viewport }).promise;
    const { data } = context.getImageData(0, 0, canvas.width, canvas.height);
    const area = printedArea(data, canvas.width, canvas.height);
    if (!area) return null;
    // Leave a little paper around the text: two pixels of the small picture.
    return [
      Math.max(left, left + (area[0] - 2) / scale),
      Math.max(bottom, top - (area[3] + 2) / scale),
      Math.min(right, left + (area[2] + 2) / scale),
      Math.min(top, top - (area[1] - 2) / scale),
    ];
  } finally {
    canvas.width = canvas.height = 0;
  }
};

const size = ([left, bottom, right, top]: Box) =>
  `${Math.round(right - left)}x${Math.round(top - bottom)}`;

/** Text outside the visible area becomes a space: it is not read aloud or found, but every
 *  element keeps its place, so that existing highlights stay where they are. */
const hideText = (part: TextPart, [left, bottom, right, top]: Box): TextPart => ({
  ...part,
  items: part.items.map((item) => {
    if (!item.str?.trim() || !item.transform) return item;
    const [x, y] = [item.transform[4]!, item.transform[5]!];
    const middle = x + (item.width ?? 0) / 2;
    const inside = middle >= left && middle <= right && y >= bottom && y <= top;
    return inside ? item : { ...item, str: ' ' };
  }),
});

const cutPages = async (pdf: PdfDocument, options: PdfOptions, opened: (e: PdfExtras) => void) => {
  const prints = new Map<number, Promise<Box | null>>();
  const print = (number: number, page: PdfPage) => {
    let found = prints.get(number);
    if (!found) prints.set(number, (found = findPrint(page)));
    return found;
  };

  // The margins that fit all sampled pages of the same size, so that text does not jump.
  const common = new Map<string, Box>();
  if (options.crop === 'auto') {
    for (const number of samplePages(pdf.numPages)) {
      const page = await pdf.getPage(number);
      const box = await print(number, page);
      if (!box) continue;
      const key = size(page.view);
      const known = common.get(key);
      common.set(key, known ? union(known, box) : box);
    }
  }

  let shown: Shown[] | null = null;
  if (options.split) {
    const wide: boolean[] = [];
    for (let number = 1; number <= pdf.numPages; number++) {
      const page = await pdf.getPage(number);
      wide.push(isWide(page.view, page.rotate));
    }
    const preferences = await pdf.getViewerPreferences().catch(() => null);
    const direction =
      preferences instanceof Map
        ? preferences.get('Direction')
        : (preferences as { Direction?: string } | null)?.Direction;
    shown = shownPages(wide, direction === 'R2L');
  }
  const at = (section: number): Shown => shown?.[section] ?? { page: section + 1, half: null };

  const viewOf = async (section: number, page: PdfPage): Promise<Box> => {
    const { page: number, half: which } = at(section);
    let box = page.view;
    if (options.crop === 'own') {
      const part = (percent: number) => Math.min(MOST_MARGIN, Math.max(0, percent)) / 100;
      const { top, right, bottom, left } = options.margins;
      box = cutSides(box, [part(top), part(right), part(bottom), part(left)], page.rotate);
    } else if (options.crop === 'auto') {
      const own = await print(number, page);
      const shared = common.get(size(box));
      // The common margins never cut something off that only this page has.
      if (own) box = shared ? union(shared, own) : own;
      else if (shared) box = shared;
    }
    return which === null ? box : half(box, which, page.rotate);
  };

  const pages = new Map<number, Promise<PdfPage>>();
  const load = async (section: number): Promise<PdfPage> => {
    const page = await pdf.getPage(at(section).page);
    const view = await viewOf(section, page);
    if (view === page.view) return page;
    const changed: PdfPage = withChanges(page, {
      view,
      // This method only uses public members, so it may see the new area.
      getViewport: (o) => page.getViewport.call(changed, o),
      streamTextContent: (o) =>
        page.streamTextContent(o).pipeThrough(
          new TransformStream<TextPart, TextPart>({
            transform: (part, out) => out.enqueue(hideText(part, view)),
          }),
        ),
      getTextContent: async (o) => hideText(await page.getTextContent(o), view),
    });
    return changed;
  };
  const getPage = (number: number) => {
    let page = pages.get(number - 1);
    if (!page) pages.set(number - 1, (page = load(number - 1)));
    return page;
  };
  const sectionOf = (filePage: number) =>
    shown
      ? Math.max(
          0,
          shown.findIndex((s) => s.page === filePage + 1),
        )
      : filePage;

  opened({
    cut: cutName(options),
    filePage: (section) => at(section).page - 1,
    sectionOf,
    area: async (section) => {
      const page = await getPage(section + 1);
      return { view: page.view, rotate: page.rotate };
    },
  });
  if (options.crop === 'off' && !shown) return pdf;
  return withChanges(pdf, {
    numPages: shown?.length ?? pdf.numPages,
    getPage,
    getPageIndex: async (ref) => sectionOf(await pdf.getPageIndex(ref)),
    getPageLabels: async () => {
      const labels = await pdf.getPageLabels();
      return shown ? shown.map((s) => labels?.[s.page - 1] ?? String(s.page)) : labels;
    },
  });
};

/** Puts my version of `getDocument` where Readest's PDF code looks for it. */
const install = async () => {
  await import('@pdfjs/pdf.min.mjs');
  const holder = globalThis as Holder;
  const original = holder.pdfjsLib;
  if (Object.hasOwn(original, 'isMyShelf')) return;
  const getDocument = (settings: object): LoadingTask => {
    const task = original.getDocument(settings);
    const request = current;
    current = null;
    if (!request) return task;
    const { file, options, opened } = request;
    const key = keyOf(file);
    let typed = '';
    if (options.askPassword) {
      let tried = false;
      task.onPassword = (update, reason) => {
        const wrong = reason === original.PasswordResponses.INCORRECT_PASSWORD;
        const known = tried ? undefined : passwords.get(key);
        tried = true;
        if (known !== undefined) return update(known);
        void askPdfPassword(file.name, wrong && typed !== '').then((password) => {
          typed = password ?? '';
          update(password ?? new Error('No password was given'));
        });
      };
    }
    const promise = task.promise.then((pdf) => {
      if (typed) passwords.set(key, typed);
      return cutPages(pdf, options, opened);
    });
    return withChanges(task, { promise });
  };
  holder.pdfjsLib = Object.create(original, {
    getDocument: { value: getDocument },
    isMyShelf: { value: true },
  }) as PdfJs;
};

/**
 * Both halves of a split page need an address (CFI) of their own that does not change when I
 * switch splitting on or off: the first half has the address of the page, the second half one
 * after the last page.
 */
const keepAddresses = async (book: BookDoc, extras: PdfExtras, pages: number) => {
  const CFI = await import('foliate-js/epubcfi.js');
  const seen = new Set<number>();
  const sections = book.sections ?? [];
  const byAddress = new Map<number, number>();
  sections.forEach((section, i) => {
    const page = extras.filePage(i);
    const address = seen.has(page) ? pages + page : page;
    seen.add(page);
    byAddress.set(address, i);
    section.cfi = CFI.fake.fromIndex(address);
  });
  Object.assign(book, {
    resolveCFI: (cfi: string) => {
      const parts = CFI.parse(cfi);
      const address = CFI.fake.toIndex((parts.parent ?? parts).shift());
      const index = byAddress.get(address) ?? byAddress.get(address % pages) ?? 0;
      return { index, anchor: (doc: Document) => CFI.toRange(doc, parts) };
    },
  });
};

export const openPdf = async (file: File, options?: PdfOptions): Promise<BookDoc> => {
  // Before the first PDF is opened: Readest's code looks for the library only once.
  await install();
  const { makePDF } = await import('foliate-js/pdf.js');
  // One at a time: `getDocument` must find the options of its own file.
  const turn = queue;
  let next = () => {};
  queue = new Promise<void>((resolve) => (next = resolve));
  await turn;
  let extras: PdfExtras | undefined;
  try {
    current = options ? { file, options, opened: (e) => (extras = e) } : null;
    const book = (await makePDF(file)) as unknown as BookDoc;
    if (extras) {
      const pages = 1 + Math.max(0, ...(book.sections ?? []).map((_s, i) => extras!.filePage(i)));
      await keepAddresses(book, extras, pages);
      Object.assign(book, { pdfExtras: extras, pdfPassword: passwords.get(keyOf(file)) });
    }
    return book;
  } finally {
    current = null;
    next();
  }
};

const keyOf = (file: File) => `${file.name}|${file.size}|${file.lastModified}`;

/** The password that opened this book, or an empty text. */
export const passwordOf = (book: BookDoc): string =>
  (book as { pdfPassword?: string }).pdfPassword ?? '';

export const pdfExtras = (book: BookDoc | null | undefined): PdfExtras | undefined =>
  (book as { pdfExtras?: PdfExtras } | null | undefined)?.pdfExtras;
