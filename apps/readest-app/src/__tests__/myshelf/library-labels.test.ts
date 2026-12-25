import { row } from './row';
import { describe, expect, it } from 'vitest';
import { EMPTY_VIEW } from '@/myshelf/library/api';
import { FIELDS, freshRule } from '@/myshelf/library/FiltersDialog';
import {
  factsText,
  formatSize,
  groupLabel,
  progressText,
  sameView,
  stateText,
} from '@/myshelf/library/labels';
import { readSaved } from '@/myshelf/library/store';

const _ = (text: string, values: Record<string, unknown> = {}) =>
  text.replace(/\{\{(\w+)\}\}/g, (_all, name: string) => String(values[name]));

describe('names of groups', () => {
  const label = (grouping: string, key: string, text = '') =>
    groupLabel(_, grouping, { key, label: text });

  it('writes size ranges that touch, and chapter ranges that do not overlap', () => {
    expect(label('size', '1')).toBe('Up to 1 MB');
    expect(label('size', '2')).toBe('1 MB – 5 MB');
    expect(label('size', '6')).toBe('More than 500 MB');
    expect(label('chapters', '0')).toBe('No chapters found');
    expect(label('chapters', '2')).toBe('11 – 50 chapters');
  });

  it('names books without an author, a status or a drive', () => {
    expect(label('author', '')).toBe('Unknown author');
    expect(label('status', '')).toBe('No status');
    expect(label('location', 'away')).toBe('Drive not connected');
    expect(label('format', 'pdf')).toBe('PDF');
  });

  it('keeps a language name that is not a code', () => {
    expect(label('language', 'English (US)')).toBe('English (US)');
  });
});

describe('text of a file', () => {
  it('shows real pages, and says "about" for estimated ones', () => {
    expect(factsText(_, row({ pages: 12, chapters: 3 }))).toBe('3 chapters · 12 pages · 1.5 KB');
    expect(factsText(_, row({ estimated_pages: 80 }))).toBe('about 80 pages · 1.5 KB');
  });

  it('counts read chapters and rounds down, so 99.9 % is not "finished"', () => {
    expect(progressText(_, row({ chapters: 20, read: 5, fraction: 0.999 }))).toBe(
      '5 of 20 chapters read · 99%',
    );
    expect(progressText(_, row())).toBe('');
    expect(progressText(_, row({ status: 'finished', fraction: 1 }))).toBe('Finished');
  });

  it('says why a file cannot be opened', () => {
    expect(stateText(_, row({ state: 'away' }))).toBe('Drive not connected');
    expect(stateText(_, row())).toBe('');
  });

  it('writes sizes for people', () => {
    expect([0, 1023, 1024, 5 * 1024 ** 2, 300 * 1024 ** 3].map(formatSize)).toEqual([
      '0 B',
      '1023 B',
      '1.0 KB',
      '5.0 MB',
      '300 GB',
    ]);
  });
});

describe('the saved view', () => {
  it('survives damaged and old settings', () => {
    expect(readSaved(null)).toEqual({});
    expect(readSaved('{broken')).toEqual({});
    expect(readSaved('[1]')).toEqual({});
    const saved = readSaved(
      JSON.stringify({
        view: { groups: 'author', tab: 'pdf', gone: 1 },
        layout: 'cube',
        cover: 'l',
      }),
    );
    expect(saved.view).toEqual({ ...EMPTY_VIEW, tab: 'pdf' });
    expect(saved.layout).toBeUndefined();
    expect(saved.cover).toBe('l');
  });

  it('marks a shelf as chosen whatever group is open', () => {
    expect(sameView({ ...EMPTY_VIEW, path: ['x'] }, EMPTY_VIEW)).toBe(true);
    expect(sameView({ ...EMPTY_VIEW, tab: 'pdf' }, EMPTY_VIEW)).toBe(false);
  });
});

describe('filters', () => {
  it('start with a value that the library accepts', () => {
    for (const [field] of FIELDS) {
      const rule = freshRule(field);
      expect(rule.field).toBe(field);
      expect(rule.value).not.toBeNull();
    }
    expect(freshRule('size')).toEqual({ field: 'size', op: 'more', value: 1 });
    expect(freshRule('added')).toEqual({ field: 'added', op: 'within', value: 7 });
    expect(freshRule('favourite')).toEqual({ field: 'favourite', op: 'is', value: 1 });
  });
});
