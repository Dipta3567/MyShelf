import clsx from 'clsx';
import React from 'react';
import { MdChevronRight } from 'react-icons/md';
import { Virtuoso } from 'react-virtuoso';
import { useTranslation } from '@/hooks/useTranslation';
import { coverUrl, type Group, type Row } from './api';
import { GroupRow } from './GroupRow';
import type { Pages } from './BookList';
import { formatSize, groupLabel, type Ranges } from './labels';
import { Badge } from './parts';
import { useLibraryScreen } from './store';
import { usePlace } from './usePlace';

const Covers: React.FC<{ contents: Group['covers'] }> = ({ contents }) => {
  const folder = useLibraryScreen((s) => (s.look.includes('hide') ? undefined : s.status?.folder));
  return (
    <div aria-hidden='true' className='flex h-12 w-[92px] shrink-0 items-center'>
      {folder &&
        contents.map(([content, own], i) => (
          <img
            key={content}
            src={coverUrl(folder, content, true, own)}
            alt=''
            loading='lazy'
            draggable={false}
            style={{ marginInlineStart: i ? -14 : 0, zIndex: contents.length - i }}
            className='bg-base-300 ring-base-100 eink-bordered relative h-12 w-[33px] shrink-0 rounded object-cover ring-1'
          />
        ))}
    </div>
  );
};

const GroupLine: React.FC<{ group: Group | undefined; grouping: string; ranges: Ranges }> = ({
  group,
  grouping,
  ranges,
}) => {
  const _ = useTranslation();
  const openGroup = useLibraryScreen((s) => s.openGroup);
  if (!group) return <div className='h-[73px]' />;
  const label = groupLabel(_, grouping, group, ranges);
  const copies = grouping === 'book' || grouping === 'name' || grouping === 'similar';
  const facts = [
    _('{{count}} files', { count: group.files }),
    !copies && group.books !== group.files && _('{{count}} books', { count: group.books }),
    group.epub > 0 && grouping !== 'format' && `${group.epub} EPUB`,
    group.pdf > 0 && grouping !== 'format' && `${group.pdf} PDF`,
    formatSize(group.size),
  ].filter(Boolean);
  return (
    <button
      type='button'
      data-group={group.key}
      onClick={() => openGroup(group.key, label)}
      className='border-base-200 hover:bg-base-200/60 focus-visible:ring-base-content/25 flex min-h-[73px] w-full items-center gap-4 border-b px-4 py-2.5 text-start transition-colors duration-150 focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-inset'
    >
      <Covers contents={group.covers} />
      <span className='min-w-0 flex-1'>
        <span className='line-clamp-2 text-[0.95rem] font-medium' title={label}>
          {label}
        </span>
        <span className='text-base-content/70 block truncate text-xs'>{facts.join(' · ')}</span>
      </span>
      {grouping === 'name' && group.note === 'different' && (
        <Badge title={_('The library is not sure that these are the same book')}>
          {_('Different books?')}
        </Badge>
      )}
      {grouping === 'series' && group.note && (
        <Badge>{_('Missing volumes: {{list}}', { list: group.note })}</Badge>
      )}
      {grouping === 'parts' && group.note && (
        <Badge>{_('Missing chapters: {{list}}', { list: group.note })}</Badge>
      )}
      {group.score !== null && (
        <Badge>
          {_('At least {{percent}}% alike', { percent: Math.round(group.score * 100) })}
        </Badge>
      )}
      <MdChevronRight
        aria-hidden='true'
        size={22}
        className={clsx('text-base-content/40 shrink-0 rtl:rotate-180')}
      />
    </button>
  );
};

export const GroupList: React.FC<{
  pages: Pages<Group>;
  grouping: string;
  ranges: Ranges;
  scrollKey: string;
  onOpen: (row: Row) => void;
  onMenu: (row: Row, at: { x: number; y: number }) => void;
}> = ({ pages, grouping, ranges, scrollKey, onOpen, onMenu }) => {
  const _ = useTranslation();
  // Rows of covers show books, so only the last level can have them.
  const rows = useLibraryScreen(
    (s) => s.look.includes('rows') && s.view.path.length === s.view.groups.length - 1,
  );
  const openGroup = useLibraryScreen((s) => s.openGroup);
  const { start, scrollerRef } = usePlace(scrollKey, pages.total);
  return (
    <Virtuoso
      key={scrollKey}
      className='bookshelf h-full'
      totalCount={pages.total}
      initialTopMostItemIndex={start}
      scrollerRef={scrollerRef}
      increaseViewportBy={400}
      rangeChanged={(range) => pages.ensure(range.startIndex, range.endIndex)}
      computeItemKey={(index) => pages.get(index)?.key ?? `wait-${index}`}
      itemContent={(index) => {
        const group = pages.get(index);
        const line = <GroupLine group={group} grouping={grouping} ranges={ranges} />;
        if (!rows) return line;
        return (
          <section>
            {line}
            <div className='h-[180px] pt-2'>
              {group && (
                <GroupRow
                  group={group}
                  onOpen={onOpen}
                  onMenu={onMenu}
                  allLabel={_('Show all {{count}}', { count: group.files })}
                  onAll={() => openGroup(group.key, groupLabel(_, grouping, group, ranges))}
                />
              )}
            </div>
          </section>
        );
      }}
    />
  );
};
