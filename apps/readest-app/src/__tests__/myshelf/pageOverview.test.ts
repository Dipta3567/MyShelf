import { describe, expect, it } from 'vitest';
import { cellsFor, clampFraction, copyLook, scaleFor } from '@/myshelf/reader/pageOverview';

describe('page overview', () => {
  it('fits the window and keeps the shape of a page', () => {
    expect([360, 800, 1600].map(cellsFor)).toEqual([4, 6, 8]);
    expect(scaleFor(200, { width: 800, height: 1000 })).toEqual({ scale: 0.25, height: 250 });
    expect(scaleFor(200, { width: 0, height: 0 }).scale).toBe(0);
  });

  it('stays inside the book', () => {
    expect([-1, 0.5, 2, Number.NaN].map(clampFraction)).toEqual([0, 0.5, 0.9999, 0]);
  });

  it('copies margins and columns, but shows pages even when I scroll', () => {
    const from = document.createElement('div');
    const to = document.createElement('div');
    from.setAttribute('margin-top', '44px');
    from.setAttribute('flow', 'scrolled');
    from.setAttribute('style', 'color: red');
    copyLook(from, to);
    expect(to.getAttributeNames()).toEqual(['margin-top']);
  });
});
