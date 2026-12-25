import { convertFileSrc, invoke } from '@tauri-apps/api/core';

/**
 * The library's answers, as written by crates/myshelf-core (query.rs, compare.rs,
 * changes.rs, api.rs). Every file is one Row. `content` is the number shared by
 * files with exactly the same bytes, `work` the number shared by all copies of a book.
 */
export interface Rule {
  field: string;
  op: string;
  value: string | number | boolean | null;
}

export type Tab = '' | 'epub' | 'pdf' | 'other';

export interface View {
  tab: Tab;
  search: string;
  rules: Rule[];
  any: boolean;
  groups: string[];
  path: string[];
  sort: string[];
  stack: boolean;
  hide_deleted: boolean;
  show_hidden: boolean;
  strict: number;
  group_sort: string;
}

export const EMPTY_VIEW: View = {
  tab: '',
  search: '',
  rules: [],
  any: false,
  groups: [],
  path: [],
  sort: ['title'],
  stack: false,
  hide_deleted: false,
  show_hidden: false,
  strict: 0.9,
  group_sort: '',
};

export type FileState = 'present' | 'deleted' | 'away' | 'online';

export interface Row {
  file: number;
  content: number | null;
  work: number | null;
  title: string;
  guessed: boolean;
  author: string;
  series: string;
  volume: string | null;
  format: string;
  language: string;
  name: string;
  folder: string;
  size: number;
  added: number;
  pages: number | null;
  estimated_pages: number;
  words: number;
  chapters: number;
  first: number | null;
  last: number | null;
  images: number;
  scanned: boolean;
  media: boolean;
  state: FileState;
  deleted: number | null;
  removable: boolean;
  badge: string;
  health: string;
  problem: string;
  has_cover: boolean;
  /** When I chose my own picture for the cover. 0: never. */
  own_cover: number;
  fraction: number;
  chapter: number | null;
  read: number;
  status: string;
  opened: number | null;
  favourite: boolean;
  rating: number | null;
  quality: string;
  copies: number;
  identical: number;
  possible: number;
  hidden: boolean;
  book_key: string | null;
}

export interface Group {
  key: string;
  label: string;
  files: number;
  books: number;
  epub: number;
  pdf: number;
  size: number;
  /** Books with a cover: number, and when I chose my own picture (0: never). */
  covers: [content: number, own: number][];
  note: string;
  score: number | null;
}

export interface Page<T> {
  total: number;
  files: number;
  rows: T[];
}

export interface Tabs {
  all: number;
  epub: number;
  pdf: number;
  other: number;
  size: number;
  waiting: number;
  problems: number;
  deleted: number;
  unseen: number;
  possible: number;
}

export interface Status {
  status: { stage: string; done: number; total: number; paused: boolean; message: string };
  version: number;
  message: string | null;
  folder: string;
}

export interface Root {
  id: number;
  path: string;
  drive: string;
  removable: boolean;
  read_only: boolean;
  state: 'connected' | 'missing' | 'unsure';
  exclude: string[];
  scanned: number | null;
  files: number;
  size: number;
  waiting: number;
}

export interface Chapter {
  number: number | null;
  title: string;
  kind: string;
  words: number;
  place: string;
}

export interface Progress {
  place: string;
  fraction: number;
  page: number | null;
  pages: number | null;
  chapter: number | null;
  chapter_fraction: number;
  status: string;
  opened: number | null;
  changed: number;
  seconds: number;
  read: number[];
}

export interface Details {
  row: Row;
  more?: {
    publisher: string;
    identifier: string;
    description: string;
    published: string;
    detected: boolean;
    has_toc: boolean;
    image_width: number | null;
    image_height: number | null;
    has_audio: boolean;
    has_video: boolean;
    text_reliable: boolean;
    sha256: string | null;
    review: string;
    edits: Record<string, unknown>;
    characters: number;
  };
  tags?: [kind: string, name: string][];
  same?: Row[];
  possible?: {
    row: Row;
    level: string;
    score: number;
    reasons: string[];
    decision: string | null;
  }[];
  main?: boolean;
  chapters?: Chapter[];
  progress?: Progress | null;
}

export interface CopyColumn extends Row {
  modified: number;
  publisher: string;
  identifier: string;
  image_width: number | null;
  image_height: number | null;
  has_audio: boolean;
  has_video: boolean;
  has_toc: boolean;
  detected: boolean;
  text_reliable: boolean;
  sha256: string | null;
  missing: string;
  main: boolean;
}

export interface CompareLine {
  number: number | null;
  title: string;
  cells: ({ words: number; index: number; note: '' | 'shorter' | 'cut' } | null)[];
}

export interface Comparison {
  copies: CopyColumn[];
  lines: CompareLine[];
  verdict: { best: number | null; reason: string; sentence: string; extras: string[] };
  reasons: [
    a: number,
    b: number,
    level: string,
    score: number,
    why: string[],
    decision: string | null,
  ][];
}

export interface Change {
  id: number;
  at: number;
  kind: string;
  root: number | null;
  root_path: string;
  folder: string;
  count: number;
  path: string;
  old_path: string;
  title: string;
  file: number | null;
  content: number | null;
  details: unknown;
  unseen: boolean;
  cover: boolean;
  copy_of: [title: string, moreChapters: number] | null;
}

export interface Shelf {
  id: number;
  name: string;
  view: View;
  hidden: boolean;
}

export interface Opened {
  /** The file, or the copy that the engine made in a form that the reader knows. */
  path: string;
  /** The form of that file: a DOCX is opened as an EPUB. */
  format: string;
  key: string;
  row: Row;
  cover: string | null;
}

export interface ActionResult {
  done: number;
  problems: { file: number; problem: string }[];
}

export const LIBRARY_CHANGED = 'library-changed';

/** Asks the library, for example `ask<Tabs>('tabs')` or `ask('rate', { files, rating: 8 })`. */
export const ask = <T = unknown>(what: string, details: Record<string, unknown> = {}): Promise<T> =>
  invoke<T>('library', { ask: { do: what, ...details } });

export const errorText = (error: unknown): string =>
  error instanceof Error ? error.message : String(error);

/**
 * Address of a cover picture. `folder` is the library's folder from `Status`. `own`: when I chose
 * my own picture. It is part of the address, so a new picture appears at once.
 */
export const coverUrl = (folder: string, content: number, small = true, own = 0): string => {
  const shard = (content % 256).toString(16).padStart(2, '0');
  const separator = folder.includes('\\') ? '\\' : '/';
  const name = `${content}${own ? '-own' : ''}${small ? '-s' : ''}.jpg`;
  const url = convertFileSrc([folder, 'covers', shard, name].join(separator));
  return own ? `${url}?${own}` : url;
};
