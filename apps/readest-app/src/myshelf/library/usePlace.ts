import { useCallback, useEffect, useRef, useState } from 'react';

/** The first visible entry of a list, and how many pixels of its line are already scrolled away. */
interface Place {
  index: number;
  offset: number;
}

const STORE = 'myshelf-places';
const MOST = 50;

const load = (): Map<string, Place> => {
  try {
    const saved = JSON.parse(sessionStorage.getItem(STORE) ?? '[]') as [string, Place][];
    return new Map(saved.filter(([, p]) => p?.index >= 0 && Number.isFinite(p.offset)));
  } catch (error) {
    console.warn('The places in the lists could not be read:', error);
    return new Map();
  }
};
let places: Map<string, Place> | null = null;

const remember = (key: string, place: Place) => {
  places ??= load();
  // The oldest one goes first, so the one just used moves to the end.
  places.delete(key);
  places.set(key, place);
  for (const old of places.keys()) {
    if (places.size <= MOST) break;
    places.delete(old);
  }
};
const save = () => {
  if (places) sessionStorage.setItem(STORE, JSON.stringify([...places]));
};

/**
 * Brings a long list back to where I left it: after reading a book on the phone (where the reader
 * takes the place of the library), and after looking into a group. The list component's own
 * reports are no help: they begin with 0 while the list is built, and count hidden entries.
 *
 * `perLine`: how many entries (covers) are side by side. The place stays the same book when that
 * changes, for example when the phone is turned. The list itself only counts lines.
 */
export const usePlace = (key: string, total: number, perLine = 1) => {
  const [first, setFirst] = useState({ key: '', perLine: 1, place: { index: 0, offset: 0 } });
  let start = first;
  if (first.key !== key || first.perLine !== perLine) {
    places ??= load();
    const place = places.get(key) ?? { index: 0, offset: 0 };
    start = {
      key,
      perLine,
      place: place.index < total ? place : { index: Math.max(0, total - 1), offset: 0 },
    };
    setFirst(start);
  }

  const current = useRef(start);
  current.current = start;
  const stop = useRef<(() => void) | null>(null);
  const scrollerRef = useCallback((element: HTMLElement | Window | null) => {
    stop.current?.();
    stop.current = null;
    if (!(element instanceof HTMLElement)) return;
    let frame = 0;
    let timer: ReturnType<typeof setTimeout> | undefined;
    // The component does not count margins, so it stops a few pixels beside the place.
    const { place: from, perLine: beside } = current.current;
    let aim = from.index > 0 ? { ...from, line: Math.floor(from.index / beside) } : null;
    const look = () => {
      frame = 0;
      const top = element.getBoundingClientRect().top;
      if (aim) {
        const entry = element.querySelector(`[data-index="${aim.line}"]`);
        if (!entry) return;
        const missing = aim.offset - (top - entry.getBoundingClientRect().top);
        aim = null;
        if (Math.abs(missing) >= 1) {
          element.scrollTop += missing;
          return;
        }
      }
      for (const entry of element.querySelectorAll<HTMLElement>('[data-index]')) {
        const place = entry.getBoundingClientRect();
        if (place.height === 0 || place.bottom <= top + 1) continue;
        remember(current.current.key, {
          index: Number(entry.dataset['index']) * current.current.perLine,
          offset: Math.round(top - place.top),
        });
        clearTimeout(timer);
        timer = setTimeout(save, 200);
        return;
      }
    };
    const onScroll = () => {
      frame ||= requestAnimationFrame(look);
    };
    element.addEventListener('scroll', onScroll, { passive: true });
    stop.current = () => {
      element.removeEventListener('scroll', onScroll);
      cancelAnimationFrame(frame);
      clearTimeout(timer);
      save();
    };
  }, []);
  useEffect(() => () => stop.current?.(), []);

  const { offset } = start.place;
  const index = Math.floor(start.place.index / perLine);
  // Only the plain 0 shows the entries at once. For any other start the list hides them until it has
  // jumped there (about 0.2 seconds), and a click in that time does nothing.
  const atTop = index === 0 && offset <= 0;
  return { scrollerRef, start: atTop ? 0 : { index, offset, align: 'start' as const } };
};
