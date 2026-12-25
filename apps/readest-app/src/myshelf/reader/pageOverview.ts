import type { FoliateView } from '@/types/view';

/** How many pages are shown at once, from the width of the window. */
export const cellsFor = (width: number): number => (width < 640 ? 4 : width < 1100 ? 6 : 8);

/** One small page: the size of the real one, and how much smaller it is drawn. */
export const scaleFor = (cell: number, page: { width: number; height: number }) => {
  const scale = page.width > 0 ? cell / page.width : 0;
  return { scale, height: Math.round(page.height * scale) };
};

/** A step through the book for the slider: never before the start or after the last page. */
export const clampFraction = (fraction: number): number =>
  Number.isFinite(fraction) ? Math.min(0.9999, Math.max(0, fraction)) : 0;

/** The small pages get the same margins, columns and flow as the book on the screen. */
export const copyLook = (from: Element, to: Element): void => {
  for (const { name, value } of [...from.attributes]) {
    if (['id', 'class', 'style', 'exportparts', 'animated', 'autohide'].includes(name)) continue;
    to.setAttribute(name, value);
  }
  // Small pages are pages, also when I read by scrolling.
  to.removeAttribute('flow');
};

export const fractionOf = (view: FoliateView): number =>
  (view.lastLocation as { fraction?: number } | undefined)?.fraction ?? 0;
