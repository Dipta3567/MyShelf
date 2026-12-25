import clsx from 'clsx';
import React, { useEffect, useRef, useState } from 'react';
import { flushSync } from 'react-dom';
import { MdChevronLeft, MdChevronRight } from 'react-icons/md';
import { create } from 'zustand';
import Dialog from '@/components/Dialog';
import { useTranslation } from '@/hooks/useTranslation';
import { useCustomFontStore } from '@/store/customFontStore';
import { useReaderStore } from '@/store/readerStore';
import type { FoliateView } from '@/types/view';
import { getStyles } from '@/utils/style';
import { TextButton } from '../library/parts';
import { cellsFor, clampFraction, copyLook, fractionOf, scaleFor } from './pageOverview';

const useOverview = create<{ bookKey: string | null }>(() => ({ bookKey: null }));
export const openPageOverview = (bookKey: string) => useOverview.setState({ bookKey });

type Place = { cfi: string; fraction: number; chapter: string; current: boolean };

/**
 * Real pages of the book, drawn small. A book without fixed pages has no
 * pictures of them, and its pages change with the font, so a few live views
 * show what is really there.
 */
const Overview: React.FC<{ bookKey: string; onClose: () => void }> = ({ bookKey, onClose }) => {
  const _ = useTranslation();
  const main = useReaderStore((s) => s.getView)(bookKey);
  const getViewSettings = useReaderStore((s) => s.getViewSettings);
  const holders = useRef<(HTMLDivElement | null)[]>([]);
  const views = useRef<FoliateView[]>([]);
  const turn = useRef(0);
  const [count] = useState(() => cellsFor(window.innerWidth));
  const [page] = useState(() => ({
    width: main?.clientWidth || 600,
    height: main?.clientHeight || 800,
  }));
  const [cell, setCell] = useState(0);
  const [places, setPlaces] = useState<(Place | null)[]>([]);
  const [start, setStart] = useState(() => (main ? clampFraction(fractionOf(main)) : 0));
  const [problem, setProblem] = useState('');
  const { scale, height } = scaleFor(cell, page);
  const here = main?.lastLocation?.cfi ?? '';

  /** The first view goes to a place, each other one to the page after its neighbour. */
  const show = async (target: string | { fraction: number }) => {
    const mine = ++turn.current;
    // The reader's page engine measures itself on the screen. A page that is already drawn small
    // would get the text of a tiny page, so each one is shrunk only after it has its place.
    flushSync(() => setPlaces([]));
    let place = target;
    for (const [i, view] of views.current.entries()) {
      if (typeof place === 'string') await view.goTo(place);
      else await view.goToFraction(place.fraction);
      const before = view.lastLocation?.cfi;
      if (i > 0) await view.next();
      if (mine !== turn.current) return;
      const cfi = view.lastLocation?.cfi;
      // The book ends before the last small page.
      if (!cfi || (i > 0 && cfi === before)) return;
      place = cfi;
      const fraction = fractionOf(view);
      if (i === 0) setStart(clampFraction(fraction));
      const chapter = view.lastLocation?.tocItem?.label?.trim() ?? '';
      setPlaces((all) => [...all, { cfi, fraction, chapter, current: cfi === here }]);
    }
  };

  useEffect(() => {
    const first = holders.current[0];
    if (first) setCell(first.clientWidth);
  }, []);

  useEffect(() => {
    if (!main) return;
    let closed = false;
    const mine: FoliateView[] = [];
    const settings = getViewSettings(bookKey)!;
    const styles = getStyles(settings, undefined, useCustomFontStore.getState().getLoadedFonts());
    const open = async () => {
      for (const holder of holders.current) {
        if (closed || !holder) return;
        const view = document.createElement('foliate-view') as FoliateView;
        view.style.cssText = 'display:block;width:100%;height:100%';
        holder.append(view);
        mine.push(view);
        await view.open(main.book);
        copyLook(main.renderer as unknown as Element, view.renderer as unknown as Element);
        view.renderer.setStyles?.(styles);
      }
      if (closed) return;
      views.current = mine;
      await show(here || { fraction: start });
    };
    open().catch((error) => {
      console.error('The page overview could not be shown:', error);
      if (!closed) setProblem(_('The small pages could not be shown.'));
    });
    return () => {
      closed = true;
      turn.current++;
      views.current = [];
      for (const view of mine) {
        view.close();
        view.remove();
      }
    };
    // The views stay as long as the window is open.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [main, bookKey]);

  const last = places.at(-1);
  const forward = () => last && void show(last.cfi);
  const back = () => {
    const first = places[0];
    const wide = last && first ? last.fraction - first.fraction : 0;
    void show({ fraction: clampFraction((first?.fraction ?? start) - (wide || 0.02)) });
  };
  if (!main) return null;
  return (
    <>
      {problem && <p role='alert'>{problem}</p>}
      <ol className='grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-4'>
        {Array.from({ length: count }, (_unused, i) => {
          const place = places[i];
          const number = place && `${(place.fraction * 100).toFixed(1)}%`;
          return (
            <li key={i} className='min-w-0'>
              <button
                type='button'
                disabled={!place}
                aria-label={place ? [number, place.chapter].filter(Boolean).join(' · ') : undefined}
                aria-current={place?.current ? 'page' : undefined}
                className={clsx(
                  'eink-bordered relative block w-full overflow-hidden rounded-md border',
                  place?.current ? 'border-base-content border-2' : 'border-base-300',
                )}
                style={{ height: height || undefined }}
                onClick={() => {
                  onClose();
                  main.goTo(place!.cfi);
                }}
              >
                <div
                  ref={(element) => {
                    holders.current[i] = element;
                  }}
                  inert
                  aria-hidden='true'
                  className={clsx(
                    'pointer-events-none origin-top-left',
                    cell ? 'absolute left-0 top-0' : 'w-full',
                    !place && 'opacity-0',
                  )}
                  style={
                    cell
                      ? {
                          width: page.width,
                          height: page.height,
                          transform: place ? `scale(${scale})` : undefined,
                        }
                      : undefined
                  }
                />
              </button>
              <p
                aria-hidden='true'
                className='text-base-content/70 mt-1 truncate text-xs'
                dir='auto'
              >
                {place ? [number, place.chapter].filter(Boolean).join(' · ') : '\u00a0'}
              </p>
            </li>
          );
        })}
      </ol>
      <div className='mt-3 flex items-center gap-3'>
        <TextButton aria-label={_('Earlier pages')} disabled={!places.length} onClick={back}>
          <MdChevronLeft size={20} className='rtl:rotate-180' />
        </TextButton>
        <input
          type='range'
          min={0}
          max={1000}
          value={Math.round(start * 1000)}
          aria-label={_('Place in the book')}
          className='range range-xs min-w-0 flex-1'
          onChange={(event) => setStart(clampFraction(Number(event.target.value) / 1000))}
          onPointerUp={() => void show({ fraction: start })}
          onKeyUp={() => void show({ fraction: start })}
        />
        <TextButton
          aria-label={_('Later pages')}
          disabled={places.length < count}
          onClick={forward}
        >
          <MdChevronRight size={20} className='rtl:rotate-180' />
        </TextButton>
      </div>
    </>
  );
};

export const PageOverviewDialog: React.FC = () => {
  const _ = useTranslation();
  const bookKey = useOverview((s) => s.bookKey);
  if (!bookKey) return null;
  const close = () => useOverview.setState({ bookKey: null });
  return (
    <Dialog
      isOpen
      title={_('Page overview')}
      onClose={close}
      boxClassName='sm:max-w-[1000px] sm:h-fit! sm:max-h-[94vh]'
      contentClassName='px-5! pb-5'
    >
      <Overview key={bookKey} bookKey={bookKey} onClose={close} />
    </Dialog>
  );
};
