import clsx from 'clsx';
import React, { useCallback, useLayoutEffect, useRef, useState } from 'react';
import { MdCheckCircle, MdMoreVert, MdRadioButtonUnchecked, MdStar } from 'react-icons/md';
import { Virtuoso } from 'react-virtuoso';
import { useTranslation } from '@/hooks/useTranslation';
import type { Row } from './api';
import { factsText, formatDate, formatSize, progressText, seriesText } from './labels';
import { Cover, ProgressLine, RowBadges } from './parts';
import { useLibraryScreen, type CoverSize } from './store';
import type { usePages } from './usePages';
import { usePlace } from './usePlace';

export type Pages<T> = ReturnType<typeof usePages<T>>;

interface BookListProps {
  pages: Pages<Row>;
  onOpen: (row: Row) => void;
  onMenu: (row: Row, at: { x: number; y: number }) => void;
  scrollKey: string;
  footer?: React.ReactNode;
}

/** The smallest width of a cover, and the space between two (gap-x-4) in pixels. */
const COVER_WIDTH: Record<CoverSize, number> = { s: 92, m: 132, l: 188 };
const SPACE = 16;

/** A long press or a right click opens the menu, a click opens the book. */
const usePress = (row: Row | undefined, props: BookListProps) => {
  const selecting = useLibraryScreen((s) => s.selected !== null);
  const toggle = useLibraryScreen((s) => s.toggle);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const long = useRef(false);
  const stop = () => {
    if (timer.current) clearTimeout(timer.current);
    timer.current = null;
  };
  if (!row) return {};
  return {
    role: 'button',
    tabIndex: 0,
    onClick: (event: React.MouseEvent) => {
      if (long.current) {
        long.current = false;
        return;
      }
      if (selecting || event.ctrlKey || event.metaKey) toggle(row.file);
      else props.onOpen(row);
    },
    onKeyDown: (event: React.KeyboardEvent) => {
      if (event.target !== event.currentTarget) return;
      if (event.key === 'Enter' || event.key === ' ') {
        event.preventDefault();
        if (selecting) toggle(row.file);
        else props.onOpen(row);
      }
    },
    onContextMenu: (event: React.MouseEvent) => {
      event.preventDefault();
      stop();
      if (!long.current) props.onMenu(row, { x: event.clientX, y: event.clientY });
    },
    onTouchStart: () => {
      long.current = false;
      timer.current = setTimeout(() => {
        long.current = true;
        toggle(row.file);
      }, 500);
    },
    onTouchMove: stop,
    onTouchEnd: stop,
    onTouchCancel: stop,
  } as const;
};

const Tick: React.FC<{ file: number; className?: string }> = ({ file, className }) => {
  const selecting = useLibraryScreen((s) => s.selected !== null);
  const on = useLibraryScreen((s) => s.selected?.has(file) ?? false);
  if (!selecting) return null;
  const Icon = on ? MdCheckCircle : MdRadioButtonUnchecked;
  return (
    <Icon
      aria-hidden='true'
      size={22}
      className={clsx('bg-base-100 rounded-full', !on && 'text-base-content/50', className)}
    />
  );
};

const MenuButton: React.FC<{ row: Row; onMenu: BookListProps['onMenu']; className?: string }> = ({
  row,
  onMenu,
  className,
}) => {
  const _ = useTranslation();
  return (
    <button
      type='button'
      aria-label={_('More about {{title}}', { title: row.title })}
      className={clsx(
        'touch-target hover:bg-base-300 flex h-8 w-8 shrink-0 items-center justify-center rounded-full transition-colors duration-150',
        className,
      )}
      onClick={(event) => {
        event.stopPropagation();
        const box = event.currentTarget.getBoundingClientRect();
        onMenu(row, { x: box.left, y: box.bottom });
      }}
    >
      <MdMoreVert size={20} />
    </button>
  );
};

const Card: React.FC<{ row: Row | undefined; list: BookListProps }> = ({ row, list }) => {
  const _ = useTranslation();
  const press = usePress(row, list);
  const on = useLibraryScreen((s) => (row ? (s.selected?.has(row.file) ?? false) : false));
  const look = useLibraryScreen((s) => s.look);
  if (!row) return <div className='bg-base-300/40 aspect-[28/41] rounded-lg' />;
  const progress = progressText(_, row);
  const only = look.includes('only');
  const pages = look.includes('pages') ? (row.pages ?? row.estimated_pages) : 0;
  return (
    <div
      {...press}
      aria-pressed={on || undefined}
      aria-label={row.title}
      title={only ? [row.title, row.author].filter(Boolean).join('\n') : undefined}
      data-file={row.file}
      className='focus-visible:ring-base-content/25 group flex cursor-pointer flex-col gap-1.5 rounded-lg focus-visible:outline-hidden focus-visible:ring-2'
    >
      <div
        className={clsx(
          'eink-bordered relative aspect-[28/41] overflow-hidden rounded-lg shadow-xs',
          on && 'ring-base-content ring-2',
        )}
      >
        <Cover row={row} />
        <Tick file={row.file} className='absolute start-2 top-2' />
        {row.favourite && (
          <MdStar
            aria-label={_('Favourite')}
            className='bg-base-100/90 absolute end-1.5 top-1.5 rounded-full p-0.5'
            size={20}
          />
        )}
        {pages > 0 && (
          <span className='bg-base-100/90 absolute bottom-2 end-1.5 rounded px-1 text-xs tabular-nums'>
            {row.pages ? pages : `~${pages}`}
          </span>
        )}
        {row.fraction > 0 && (
          <ProgressLine
            value={row.fraction}
            className='absolute! inset-x-0 bottom-0 rounded-none'
          />
        )}
      </div>
      {!only && (
        <div className='flex items-start gap-1'>
          <div className='min-w-0 flex-1'>
            <div className='line-clamp-2 text-sm font-medium leading-snug' title={row.title}>
              {row.title}
            </div>
            <div className='text-base-content/70 truncate text-xs' title={row.author}>
              {row.author}
            </div>
            <div className='text-base-content/70 line-clamp-2 text-xs'>
              {progress || factsText(_, row)}
            </div>
          </div>
          <MenuButton row={row} onMenu={list.onMenu} className='-me-1' />
        </div>
      )}
      {!only && (
        <div className='flex flex-wrap gap-1'>
          <RowBadges row={row} />
        </div>
      )}
    </div>
  );
};

const Line: React.FC<{ row: Row | undefined; list: BookListProps }> = ({ row, list }) => {
  const _ = useTranslation();
  const press = usePress(row, list);
  const on = useLibraryScreen((s) => (row ? (s.selected?.has(row.file) ?? false) : false));
  if (!row) return <div className='h-[92px]' />;
  const progress = progressText(_, row);
  return (
    <div
      {...press}
      aria-pressed={on || undefined}
      aria-label={row.title}
      data-file={row.file}
      className={clsx(
        'border-base-200 hover:bg-base-200/60 focus-visible:ring-base-content/25 flex cursor-pointer items-center gap-3 border-b px-3 py-2.5 transition-colors duration-150 focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-inset',
        on && 'bg-base-200',
      )}
    >
      <Tick file={row.file} />
      <div className='eink-bordered h-[72px] w-[50px] shrink-0 overflow-hidden rounded-md'>
        <Cover row={row} />
      </div>
      <div className='min-w-0 flex-1'>
        <div className='flex items-baseline gap-2'>
          <span className='truncate text-[0.95rem] font-medium' title={row.title}>
            {row.title}
          </span>
          {row.favourite && <MdStar aria-label={_('Favourite')} size={15} className='shrink-0' />}
        </div>
        <div className='text-base-content/70 truncate text-xs'>
          {[row.author, seriesText(row)].filter(Boolean).join(' · ')}
        </div>
        <div className='text-base-content/70 truncate text-xs'>
          {[progress, factsText(_, row)].filter(Boolean).join(' · ')}
        </div>
        <div className='mt-1 flex flex-wrap items-center gap-1'>
          <RowBadges row={row} />
          <span
            className='text-base-content/55 min-w-0 truncate text-[0.7rem]'
            title={`${row.folder}/${row.name}`}
          >
            {row.name}
          </span>
        </div>
      </div>
      <MenuButton row={row} onMenu={list.onMenu} />
    </div>
  );
};

const TABLE =
  'grid grid-cols-[minmax(180px,3fr)_minmax(100px,1.4fr)_64px_72px_72px_84px_110px_40px] gap-3';

const TableLine: React.FC<{ row: Row | undefined; list: BookListProps }> = ({ row, list }) => {
  const press = usePress(row, list);
  const on = useLibraryScreen((s) => (row ? (s.selected?.has(row.file) ?? false) : false));
  if (!row) return <div className='h-10' />;
  return (
    <div
      {...press}
      aria-pressed={on || undefined}
      aria-label={row.title}
      data-file={row.file}
      className={clsx(
        TABLE,
        'border-base-200 hover:bg-base-200/60 focus-visible:ring-base-content/25 min-h-10 cursor-pointer items-center border-b px-3 text-sm focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-inset',
        on && 'bg-base-200',
        row.state !== 'present' && 'text-base-content/50',
      )}
    >
      <span className='flex min-w-0 items-center gap-2'>
        <Tick file={row.file} className='shrink-0' />
        <span className='truncate' title={`${row.title}\n${row.folder}/${row.name}`}>
          {row.title}
        </span>
        <RowBadges row={row} format={false} />
      </span>
      <span className='truncate' title={row.author}>
        {row.author}
      </span>
      <span>{row.format.toUpperCase()}</span>
      <span className='text-end tabular-nums'>{row.chapters || '–'}</span>
      <span className='text-end tabular-nums'>
        {row.pages ?? (row.estimated_pages ? `~${row.estimated_pages}` : '–')}
      </span>
      <span className='text-end tabular-nums'>{formatSize(row.size)}</span>
      <span className='tabular-nums'>{formatDate(row.added)}</span>
      <MenuButton row={row} onMenu={list.onMenu} />
    </div>
  );
};

const TableHead: React.FC = () => {
  const _ = useTranslation();
  const sort = useLibraryScreen((s) => s.view.sort[0] ?? '');
  const setView = useLibraryScreen((s) => s.setView);
  const column = (label: string, key: string, end = false) => {
    const active = sort.replace('-', '') === key;
    return (
      <button
        type='button'
        className={clsx('hover:text-base-content truncate', end ? 'text-end' : 'text-start')}
        aria-sort={active ? (sort.startsWith('-') ? 'descending' : 'ascending') : undefined}
        onClick={() => setView({ sort: [active && !sort.startsWith('-') ? `-${key}` : key] })}
      >
        {label}
        {active && (sort.startsWith('-') ? ' ↓' : ' ↑')}
      </button>
    );
  };
  return (
    <div
      className={clsx(
        TABLE,
        'border-base-300 text-base-content/70 h-9 shrink-0 items-center border-b px-3 text-xs font-medium',
      )}
    >
      {column(_('Title'), 'title')}
      {column(_('Author'), 'author')}
      {column(_('Format'), 'format')}
      {column(_('Chapters'), 'chapters', true)}
      {column(_('Pages'), 'pages', true)}
      {column(_('Size'), 'size', true)}
      {column(_('Added'), 'added')}
      <span />
    </div>
  );
};

const TopSpace = () => <div className='h-4' />;

/**
 * Covers side by side. Each line is as high as its highest card, because badges can need a second
 * line. (VirtuosoGrid takes the first card as the measure for all. With different heights its list
 * jumped back while I scrolled down on the phone.)
 */
const CoverList: React.FC<BookListProps & { width: number }> = ({ width, ...props }) => {
  const { pages, scrollKey, footer } = props;
  const cover = useLibraryScreen((s) => s.cover);
  const columns = Math.max(1, Math.floor((width - SPACE) / (COVER_WIDTH[cover] + SPACE)));
  const { start, scrollerRef } = usePlace(scrollKey, pages.total, columns);
  const Footer = useCallback(() => <>{footer}</>, [footer]);
  return (
    <Virtuoso
      key={`${scrollKey}-${cover}-${columns}`}
      className='bookshelf h-full'
      totalCount={Math.ceil(pages.total / columns)}
      initialTopMostItemIndex={start}
      scrollerRef={scrollerRef}
      increaseViewportBy={400}
      components={{ Header: TopSpace, Footer }}
      rangeChanged={({ startIndex, endIndex }) =>
        pages.ensure(startIndex * columns, Math.min(pages.total, (endIndex + 1) * columns) - 1)
      }
      computeItemKey={(line) => pages.get(line * columns)?.file ?? `wait-${line}`}
      itemContent={(line) => {
        const first = line * columns;
        const count = Math.min(columns, pages.total - first);
        return (
          <div
            className='grid gap-x-4 px-4 pb-5'
            style={{ gridTemplateColumns: `repeat(${columns}, minmax(0, 1fr))` }}
          >
            {Array.from({ length: Math.max(0, count) }, (_, i) => (
              <Card
                key={pages.get(first + i)?.file ?? `wait-${first + i}`}
                row={pages.get(first + i)}
                list={props}
              />
            ))}
          </div>
        );
      }}
    />
  );
};

/** Asks how much space there is before the first covers are drawn. */
const Covers: React.FC<BookListProps> = (props) => {
  const box = useRef<HTMLDivElement>(null);
  const [width, setWidth] = useState(0);
  useLayoutEffect(() => {
    const element = box.current;
    if (!element) return;
    const measure = () => setWidth(element.clientWidth);
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(element);
    return () => observer.disconnect();
  }, []);
  return (
    <div ref={box} className='h-full'>
      {width > 0 && <CoverList {...props} width={width} />}
    </div>
  );
};

/** The files of the current view. Only the visible ones exist on the page. */
export const BookList: React.FC<BookListProps> = (props) => {
  const layout = useLibraryScreen((s) => s.layout);
  return layout === 'grid' ? <Covers {...props} /> : <LineList {...props} layout={layout} />;
};

const LineList: React.FC<BookListProps & { layout: 'list' | 'table' }> = ({ layout, ...props }) => {
  const { pages, scrollKey, footer } = props;
  const { ensure } = pages;
  const seen = useCallback(
    (range: { startIndex: number; endIndex: number }) => {
      ensure(range.startIndex, range.endIndex);
    },
    [ensure],
  );
  const { start, scrollerRef } = usePlace(scrollKey, pages.total);
  const Footer = useCallback(() => <>{footer}</>, [footer]);
  const Item = layout === 'table' ? TableLine : Line;
  const list = (
    <Virtuoso
      key={`${scrollKey}-${layout}`}
      className='bookshelf min-h-0 flex-1'
      totalCount={pages.total}
      initialTopMostItemIndex={start}
      scrollerRef={scrollerRef}
      increaseViewportBy={400}
      components={{ Footer }}
      rangeChanged={seen}
      computeItemKey={(index) => pages.get(index)?.file ?? `wait-${index}`}
      itemContent={(index) => <Item row={pages.get(index)} list={props} />}
    />
  );
  return layout === 'table' ? (
    <div className='flex h-full overflow-x-auto'>
      <div className='flex h-full min-w-[820px] flex-1 flex-col'>
        <TableHead />
        {list}
      </div>
    </div>
  ) : (
    <div className='flex h-full flex-col'>{list}</div>
  );
};
