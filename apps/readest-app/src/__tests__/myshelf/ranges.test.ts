import { describe, expect, it } from 'vitest';
import { readLimits, savedLimits } from '@/myshelf/library/ranges';

describe('own ranges for groups', () => {
  it('accepts only numbers that go up', () => {
    expect(readLimits(' 10, 50;200 ')).toEqual([10, 50, 200]);
    expect(readLimits('0.5 2')).toEqual([0.5, 2]);
    for (const bad of ['', '10, 10', '50, 10', '0, 5', '-1, 5', 'ten', '1, Infinity']) {
      expect(readLimits(bad), bad).toBeNull();
    }
  });

  it('falls back to the standard when the setting is damaged', () => {
    const standard = [1, 2];
    expect(savedLimits('[5,9]', standard)).toEqual([5, 9]);
    expect(savedLimits(null, standard)).toBe(standard);
    expect(savedLimits('[9,5]', standard)).toBe(standard);
    expect(savedLimits('{', standard)).toBe(standard);
  });
});
