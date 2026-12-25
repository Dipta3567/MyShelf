import { useMemo } from 'react';
import { STANDARD_RANGES, type Ranges } from './labels';
import { savedLimits } from './ranges';
import { useAnswer } from './useAnswer';

/** The limits for the groups by size, chapters and pages. */
export const useRanges = (): Ranges => {
  const size = useAnswer<string | null>('setting', { key: 'ranges_size' }).data;
  const chapters = useAnswer<string | null>('setting', { key: 'ranges_chapters' }).data;
  const pages = useAnswer<string | null>('setting', { key: 'ranges_pages' }).data;
  return useMemo(
    () => ({
      size: savedLimits(size, STANDARD_RANGES.size),
      chapters: savedLimits(chapters, STANDARD_RANGES.chapters),
      pages: savedLimits(pages, STANDARD_RANGES.pages),
    }),
    [size, chapters, pages],
  );
};
