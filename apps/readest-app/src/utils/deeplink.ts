export type AnnotationDeepLink = {
  bookHash: string;
  noteId: string;
  cfi?: string;
};

/** Splits a `myshelf://` address into its parts, or returns null for any other address. */
const parseAppUrl = (url: string): { segments: string[]; searchParams: URLSearchParams } | null => {
  let parsed: URL;
  try {
    parsed = new URL(url);
  } catch {
    return null;
  }
  if (parsed.protocol !== 'myshelf:') return null;
  // The first path segment ends up in `host`, not in the path.
  const segments = [parsed.host, ...parsed.pathname.split('/')].filter(Boolean);
  return { segments, searchParams: parsed.searchParams };
};

/** The link that opens a book at a highlight. */
export const buildAnnotationAppUrl = ({ bookHash, noteId, cfi }: AnnotationDeepLink): string => {
  const base = `myshelf://book/${bookHash}/annotation/${noteId}`;
  return cfi ? `${base}?cfi=${encodeURIComponent(cfi)}` : base;
};

/**
 * Parse an incoming myshelf:// annotation URL.
 * Accepts the new hierarchical form (book/{hash}/annotation/{id}) and the
 * legacy flat form (annotation/{hash}/{id}) emitted by older Readwise syncs.
 * Returns null if the URL doesn't match.
 */
export const parseAnnotationDeepLink = (url: string): AnnotationDeepLink | null => {
  const parsed = parseAppUrl(url);
  if (!parsed) return null;
  const { segments, searchParams } = parsed;

  const cfiParam = searchParams.get('cfi');
  const cfi = cfiParam ? cfiParam : undefined;

  // Hierarchical: book/{hash}/annotation/{id}
  if (segments.length === 4 && segments[0] === 'book' && segments[2] === 'annotation') {
    return { bookHash: segments[1]!, noteId: segments[3]!, cfi };
  }

  // Legacy flat: annotation/{hash}/{id}
  if (segments.length === 3 && segments[0] === 'annotation') {
    return { bookHash: segments[1]!, noteId: segments[2]!, cfi };
  }

  return null;
};

/**
 * Parse an incoming myshelf:// book-open URL.
 * Matches only the bare form `book/{hash}` (the widget tap target); the
 * 4-segment annotation form `book/{hash}/annotation/{id}` is handled by
 * parseAnnotationDeepLink and must NOT match here.
 */
export const parseBookDeepLink = (
  url: string,
): { bookHash: string; autoplay?: boolean; cfi?: string } | null => {
  const parsed = parseAppUrl(url);
  if (!parsed) return null;
  const { segments, searchParams } = parsed;

  if (segments.length === 2 && segments[0] === 'book' && segments[1]) {
    // `?autoplay=tts` is appended by the Android Auto cold-resume launch to ask
    // the reader to start read-aloud once the book is open. Only surface the
    // flag when set so the common shape stays `{ bookHash }`.
    if (searchParams.get('autoplay') === 'tts') {
      return { bookHash: segments[1], autoplay: true };
    }
    // `?cfi=` opens the book there (an Anki card's link to its sentence, #7849).
    const cfi = searchParams.get('cfi');
    return cfi ? { bookHash: segments[1], cfi } : { bookHash: segments[1] };
  }
  return null;
};

/** The app link that opens a book, at `cfi` when given (see `parseBookDeepLink`). */
export const buildBookAppLink = (bookHash: string, cfi?: string): string =>
  `myshelf://book/${encodeURIComponent(bookHash)}${cfi ? `?cfi=${encodeURIComponent(cfi)}` : ''}`;

/**
 * Parse an incoming `myshelf://widget-group/{groupBy}/{groupId}` deep link (a
 * "browse groups" tile tap), where `groupId` is the group's Library id.
 */
export const parseWidgetGroupDeepLink = (
  url: string,
): { groupBy: string; groupId: string } | null => {
  const parsed = parseAppUrl(url);
  if (!parsed) return null;
  const { segments } = parsed;
  if (segments.length === 3 && segments[0] === 'widget-group' && segments[1] && segments[2]) {
    try {
      return { groupBy: segments[1], groupId: decodeURIComponent(segments[2]) };
    } catch {
      // Malformed percent-encoding: reject the link like any other bad input.
      return null;
    }
  }
  return null;
};

/**
 * Parse an incoming `myshelf://widget-edit-shelf/{shelfId}` deep link (the
 * configure dialog's "Edit bookshelf" button), where `shelfId` is the
 * currently-selected shelf's id.
 */
export const parseWidgetEditShelfDeepLink = (url: string): { shelfId: string } | null => {
  const parsed = parseAppUrl(url);
  if (!parsed) return null;
  const { segments } = parsed;
  if (segments.length === 2 && segments[0] === 'widget-edit-shelf' && segments[1]) {
    try {
      return { shelfId: decodeURIComponent(segments[1]) };
    } catch {
      // Malformed percent-encoding: reject the link like any other bad input.
      return null;
    }
  }
  return null;
};
