import { cleanup, render } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';

/** Some books have a second line of badges ("Identical", "3 copies"), so their card is higher. */
const uneven = vi.hoisted(() => ({ on: false }));
vi.mock('@/hooks/useTranslation', () => ({ useTranslation: () => (text: string) => text }));
vi.mock('@/myshelf/library/parts', () => ({
  Cover: () => <div style={{ height: 150 }} />,
  Covers: () => <div />,
  Badge: () => <span />,
  ProgressLine: () => null,
  RowBadges: ({ row }: { row: { file: number } }) =>
    uneven.on ? <div style={{ height: [18, 18, 18, 42, 18, 66, 18][row.file % 7] }} /> : null,
}));

import type { Group } from '@/myshelf/library/api';
import { BookList, type Pages } from '@/myshelf/library/BookList';
import { GroupList } from '@/myshelf/library/GroupList';
import { type Layout, useLibraryScreen } from '@/myshelf/library/store';
import type { Row } from '@/myshelf/library/api';
import { row } from './row';

await import('@/styles/globals.css');

const TOTAL = 3000;
const pagesOf = <T,>(make: (index: number) => T): Pages<T> => ({
  key: '',
  files: TOTAL,
  error: '',
  drawn: 1,
  total: TOTAL,
  ready: true,
  get: make,
  ensure: () => {},
});
const books = pagesOf<Row>((i) => row({ file: i, title: `Book ${i}` }));
const groups = pagesOf<Group>((i) => ({
  key: `g${i}`,
  label: `Group ${i}`,
  files: 2,
  books: 2,
  epub: 1,
  pdf: 1,
  size: 1000,
  covers: [],
  note: '',
  score: null,
}));

const rest = (ms = 500) => new Promise((r) => setTimeout(r, ms));
const box = { height: 600, width: 420, overflow: 'hidden' };
/** The first entry that is really visible, and how far its top is from the top of the list. */
const top = (selector: string) => {
  const frame = document.querySelector('.bookshelf')!.getBoundingClientRect();
  const all = [...document.querySelectorAll<HTMLElement>(selector)];
  const first = all.find((e) => e.getBoundingClientRect().bottom > frame.top + 1)!;
  return {
    id: first.dataset['file'] ?? first.dataset['group'],
    at: first.getBoundingClientRect().top - frame.top,
  };
};
const scroller = () => {
  const all = [document.querySelector('.bookshelf')!, ...document.querySelectorAll('.bookshelf *')];
  return all.find(
    (e) => e.scrollHeight > e.clientHeight * 3 && /auto|scroll/.test(getComputedStyle(e).overflowY),
  )!;
};

const showBooks = (scrollKey = 'all', pages = books, style = box) =>
  render(
    <div style={style}>
      <BookList pages={pages} onOpen={() => {}} onMenu={() => {}} scrollKey={scrollKey} />
    </div>,
  );
const showGroups = (scrollKey = 'authors', pages = groups, style = box) =>
  render(
    <div style={style}>
      <GroupList
        pages={pages}
        grouping='author'
        ranges={{} as never}
        scrollKey={scrollKey}
        onOpen={() => {}}
        onMenu={() => {}}
      />
    </div>,
  );

afterEach(cleanup);

/**
 * Milliseconds until the entries can be seen and clicked for good. The list hides them while it
 * jumps, but not in the very first frame, so the last hidden moment counts.
 */
const untilSeen = async (selector: string) => {
  const begin = performance.now();
  let hidden = 0;
  while (performance.now() - begin < 2500) {
    const entry = document.querySelector(selector);
    if (!entry?.checkVisibility({ visibilityProperty: true })) hidden = performance.now() - begin;
    await new Promise(requestAnimationFrame);
  }
  return Math.round(hidden);
};

describe('coming back to a long list', () => {
  const comeBack = async (show: () => { unmount: () => void }, selector: string) => {
    let shown = show();
    await rest();
    scroller().scrollTop = 9000;
    await rest();
    const before = top(selector);
    expect(Number(before.id!.replace('g', ''))).toBeGreaterThan(20);
    // Three times: a small mistake each time would add up.
    for (let i = 0; i < 3; i++) {
      shown.unmount();
      await rest(50);
      shown = show();
      await rest();
      expect(top(selector).id).toBe(before.id);
    }
    expect(Math.abs(top(selector).at - before.at)).toBeLessThan(4);
    // Afterwards the list still notices where I scroll.
    scroller().scrollTop = 3000;
    await rest();
    const later = top(selector);
    expect(later.id).not.toBe(before.id);
    shown.unmount();
    show();
    await rest();
    expect(top(selector).id).toBe(later.id);
  };

  it.each<Layout>(['grid', 'list', 'table'])('books as %s', async (layout) => {
    useLibraryScreen.setState({ layout, cover: 'm' });
    await comeBack(() => showBooks(), '[data-file]');
  });
  it('groups', async () => comeBack(() => showGroups(), '[data-group]'));

  const cases = [
    { name: 'grid', layout: 'grid', show: showBooks, selector: '[data-file]' },
    { name: 'list', layout: 'list', show: showBooks, selector: '[data-file]' },
    { name: 'table', layout: 'table', show: showBooks, selector: '[data-file]' },
    { name: 'groups', layout: 'grid', show: showGroups, selector: '[data-group]' },
  ] as const;
  it.each(cases)('is never invisible for long: $name', async ({ name, layout, show, selector }) => {
    useLibraryScreen.setState({ layout, cover: 'm' });
    const key = `seen-${name}`;
    const times: Record<string, number> = {};
    let shown = show(key);
    times['at the top'] = await untilSeen(selector);
    await rest();
    scroller().scrollTop = 1500;
    await rest();
    shown.unmount();
    shown = show(key);
    times['further down'] = await untilSeen(selector);
    await rest();
    shown.unmount();
    // Now everything fits on the screen: fewer entries, for example after a filter.
    const few = { ...(name === 'groups' ? groups : books), total: 3 };
    show(key, few as never);
    times['nothing to scroll'] = await untilSeen(selector);
    // A jump takes about 220 ms. Without one the entries must be there at once.
    const limit = (when: string) => (when === 'at the top' ? 100 : 600);
    const slow = Object.entries(times).filter(([when, time]) => time >= limit(when));
    expect(slow, JSON.stringify(times)).toEqual([]);
  }, 20000);
});

describe('scrolling through cards of different heights', () => {
  it.each([360, 420, 900])('never jumps back, %i pixels wide', async (width) => {
    uneven.on = true;
    try {
      useLibraryScreen.setState({ layout: 'grid', cover: 'm' });
      const few = { ...books, total: 60 };
      showBooks(`uneven-${width}`, few as never, { ...box, width });
      await rest();
      const seen: number[] = [];
      for (let i = 0; i < 360; i++) {
        scroller().scrollTop += 40;
        await new Promise(requestAnimationFrame);
        seen.push(Number(top('[data-file]').id));
      }
      const back = seen.filter((file, i) => i > 0 && file < seen[i - 1]!);
      expect(back, seen.join(' ')).toEqual([]);
      // The last book can be reached, and it stays on the screen.
      await rest();
      const frame = document.querySelector('.bookshelf')!.getBoundingClientRect();
      const last = document.querySelector('[data-file="59"]')!.getBoundingClientRect();
      expect(last.top).toBeLessThan(frame.bottom);
    } finally {
      uneven.on = false;
    }
  }, 20000);

  // Light mode once gave everything a very short transition. Then the space above the lines came
  // one moment after the lines, and the last line could not be reached.
  it.each<Layout>(['grid', 'list'])('reaches the last book in Light mode: %s', async (layout) => {
    document.documentElement.dataset['light'] = 'true';
    try {
      useLibraryScreen.setState({ layout, cover: 'm' });
      showBooks(`light-${layout}`, { ...books, total: 19 } as never, { ...box, height: 400 });
      await rest();
      const list = document.querySelector<HTMLElement>('[data-testid=virtuoso-item-list]')!;
      const late: string[] = [];
      scroller().addEventListener('scroll', () => {
        const [asked, shown] = [list.style.paddingTop, getComputedStyle(list).paddingTop];
        if (Math.abs(parseFloat(asked) - parseFloat(shown)) > 1)
          late.push(`${asked}, not ${shown}`);
      });
      for (const place of [300, 900, 1300, 1e6, 1e6]) {
        scroller().scrollTop = place;
        await rest(300);
      }
      expect(late).toEqual([]);
      const frame = document.querySelector('.bookshelf')!.getBoundingClientRect();
      const last = document.querySelector('[data-file="18"]')!.getBoundingClientRect();
      expect(last.bottom).toBeLessThanOrEqual(frame.bottom + 1);
    } finally {
      delete document.documentElement.dataset['light'];
    }
  });

  it('shows the same book after the window became wider', async () => {
    useLibraryScreen.setState({ layout: 'grid', cover: 'm' });
    const shown = showBooks('wider');
    await rest();
    scroller().scrollTop = 9000;
    await rest();
    const before = Number(top('[data-file]').id);
    shown.rerender(
      <div style={{ ...box, width: 900 }}>
        <BookList pages={books} onOpen={() => {}} onMenu={() => {}} scrollKey='wider' />
      </div>,
    );
    await rest(800);
    const after = Number(top('[data-file]').id);
    expect(Math.abs(after - before)).toBeLessThan(6);
  });
});
