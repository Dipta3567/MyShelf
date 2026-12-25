import type { TranslationFunc } from '@/hooks/useTranslation';
import { stubTranslation as _ } from '@/utils/misc';
import type { Group, Row, View } from './api';

/** Groupings in the order of the menu. The keys are those of GROUPINGS in query.rs. */
export const GROUPINGS: [key: string, label: string][] = [
  ['format', _('Format')],
  ['author', _('Author')],
  ['book', _('Copies of the same book')],
  ['name', _('Same name')],
  ['similar', _('Similar name and cover')],
  ['size', _('File size')],
  ['chapters', _('Number of chapters')],
  ['pages', _('Number of pages')],
  ['parts', _('Books split into parts')],
  ['series', _('Series')],
  ['folder', _('Folder')],
  ['location', _('Drive')],
  ['status', _('Reading status')],
  ['mine', _('My groups')],
  ['collection', _('Collection')],
  ['tag', _('Tag')],
  ['subject', _('Subject')],
  ['language', _('Language')],
  ['publisher', _('Publisher')],
  ['added', _('Month added')],
  ['media', _('Audio and video')],
  ['rating', _('My rating')],
  ['quality', _('My translation mark')],
];

export const SORTS: [key: string, label: string][] = [
  ['title', _('Title')],
  ['author', _('Author')],
  ['series', _('Series and volume')],
  ['-opened', _('Last read')],
  ['-added', _('Date added')],
  ['-modified', _('Date changed')],
  ['-size', _('Largest file')],
  ['size', _('Smallest file')],
  ['-chapters', _('Most chapters')],
  ['chapters', _('Fewest chapters')],
  ['-pages', _('Most pages')],
  ['-words', _('Most words')],
  ['left', _('Shortest time left')],
  ['-progress', _('Reading progress')],
  ['-rating', _('My rating')],
  ['-published', _('Newest book')],
  ['format', _('Format')],
  ['file', _('File name')],
  ['-deleted', _('Date deleted')],
  ['mine', _('My own order')],
];

export const STATUSES: [key: string, label: string][] = [
  ['', _('No status')],
  ['want', _('Want to read')],
  ['reading', _('Reading')],
  ['finished', _('Finished')],
  ['hold', _('On hold')],
  ['dropped', _('Dropped')],
];

export const QUALITIES: [key: string, label: string][] = [
  ['', _('No mark')],
  ['good', _('Good translation')],
  ['bad', _('Bad translation')],
];

const HEALTH: Record<string, string> = {
  waiting: _('Not read yet'),
  damaged: _('Damaged'),
  protected: _('Copy-protected'),
  password: _('Needs a password'),
  unreadable: _('Cannot be read'),
};

export const labelOf = (list: [string, string][], key: string): string =>
  list.find(([k]) => k === key)?.[1] ?? key;

export type Ranges = Record<'size' | 'chapters' | 'pages', number[]>;
export const STANDARD_RANGES: Ranges = {
  size: [1, 5, 20, 100, 500],
  chapters: [10, 50, 200, 500, 1000],
  pages: [50, 200, 500, 1000],
};

export const formatSize = (bytes: number): string => {
  if (bytes < 1024) return `${bytes} B`;
  const units = ['KB', 'MB', 'GB', 'TB'];
  let value = bytes / 1024;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit += 1;
  }
  return `${value >= 100 ? Math.round(value) : value.toFixed(1)} ${units[unit]}`;
};

export const formatCount = (value: number): string => value.toLocaleString();

export const formatDate = (time: number | null): string =>
  time ? new Date(time).toLocaleDateString(undefined, { dateStyle: 'medium' }) : '';

export const formatTime = (time: number | null): string =>
  time ? new Date(time).toLocaleString(undefined, { dateStyle: 'medium', timeStyle: 'short' }) : '';

export const formatDuration = (_: TranslationFunc, seconds: number): string => {
  const minutes = Math.round(seconds / 60);
  if (minutes < 60) return _('{{count}} min', { count: minutes });
  return _('{{hours}} h {{minutes}} min', {
    hours: Math.floor(minutes / 60),
    minutes: minutes % 60,
  });
};

const rangeLabel = (_: TranslationFunc, name: keyof Ranges, key: number, limits: number[]) => {
  if (key === 0) return name === 'pages' ? _('Unknown pages') : _('No chapters found');
  const number = (n: number) =>
    name === 'size' ? (n >= 1024 ? `${n / 1024} GB` : `${n} MB`) : formatCount(n);
  const unit = name === 'chapters' ? _('chapters') : name === 'pages' ? _('pages') : '';
  const from = limits[key - 2];
  const to = limits[key - 1];
  // Sizes end below the limit, counts include it: 1–10, 11–50.
  const text =
    from === undefined
      ? _('Up to {{to}}', { to: number(to!) })
      : to === undefined
        ? _('More than {{from}}', { from: number(from) })
        : `${number(name === 'size' ? from : from + 1)} – ${number(to)}`;
  return unit ? `${text} ${unit}` : text;
};

const languageName = (code: string): string => {
  try {
    return new Intl.DisplayNames(undefined, { type: 'language' }).of(code) ?? code;
  } catch {
    // Some books write words like "English (US)" where a code belongs.
    return code;
  }
};

/** The name of a group on the screen. Most come from the library; the rest is made here. */
export const groupLabel = (
  _: TranslationFunc,
  grouping: string,
  group: Pick<Group, 'key' | 'label'>,
  ranges: Ranges = STANDARD_RANGES,
): string => {
  const { key, label } = group;
  switch (grouping) {
    case 'format':
      return key.toUpperCase();
    case 'size':
    case 'chapters':
    case 'pages':
      return rangeLabel(_, grouping, Number(key), ranges[grouping]);
    case 'location':
      return key === 'away'
        ? _('Drive not connected')
        : key === 'drive'
          ? _('On a portable drive')
          : _('On this device');
    case 'status':
      return _(labelOf(STATUSES, key));
    case 'quality':
      return _(labelOf(QUALITIES, key));
    case 'media':
      return key === 'video' ? _('With video') : key === 'audio' ? _('With audio') : _('Text only');
    case 'rating':
      return key === '0' ? _('Not rated') : `${Number(key) / 2} ★`;
    case 'language':
      return key ? languageName(key) : _('Unknown language');
    case 'added': {
      const [year, month] = key.split('-').map(Number);
      if (!year || !month) return key;
      return new Date(year, month - 1).toLocaleDateString(undefined, {
        year: 'numeric',
        month: 'long',
      });
    }
    default:
      if (label) return label;
      if (key) return key;
      return grouping === 'author' ? _('Unknown author') : _('None');
  }
};

/** "Chapter 340 of 1,200" when chapters are known, otherwise the percentage. */
export const progressText = (_: TranslationFunc, row: Row): string => {
  const percent = `${Math.floor(row.fraction * 100)}%`;
  if (row.status === 'finished') return _('Finished');
  if (row.fraction <= 0 && !row.chapter && !row.read) return '';
  if (row.chapters > 0 && row.read > 0) {
    return `${_('{{read}} of {{total}} chapters read', {
      read: formatCount(row.read),
      total: formatCount(row.chapters),
    })} · ${percent}`;
  }
  return percent;
};

/** "The Moon, 3". Empty when the title already says it. */
export const seriesText = (row: Pick<Row, 'title' | 'series' | 'volume'>): string => {
  if (!row.series || row.title.toLowerCase().startsWith(row.series.toLowerCase())) return '';
  return [row.series, row.volume].filter(Boolean).join(', ');
};

/** Chapters, pages and size in one line. */
export const factsText = (_: TranslationFunc, row: Row): string => {
  const parts: string[] = [];
  if (row.chapters > 0) parts.push(_('{{count}} chapters', { count: row.chapters }));
  if (row.pages) parts.push(_('{{count}} pages', { count: row.pages }));
  else if (row.estimated_pages > 0)
    parts.push(_('about {{count}} pages', { count: row.estimated_pages }));
  parts.push(formatSize(row.size));
  return parts.join(' · ');
};

/** Why a file cannot be opened at the moment. Empty when it can. */
export const stateText = (_: TranslationFunc, row: Row): string => {
  switch (row.state) {
    case 'deleted':
      return _('Deleted on {{date}}', { date: formatDate(row.deleted) });
    case 'away':
      return _('Drive not connected');
    case 'online':
      return _('Only online');
    default:
      return '';
  }
};

export const healthText = (_: TranslationFunc, row: Row): string =>
  row.health === 'ok' ? '' : _(HEALTH[row.health] ?? row.health);

export const sameView = (a: View, b: View): boolean =>
  JSON.stringify({ ...a, path: [] }) === JSON.stringify({ ...b, path: [] });
