import clsx from 'clsx';
import React from 'react';
import { MdChevronRight, MdClose, MdFilterList, MdHome } from 'react-icons/md';
import { stubTranslation as stub } from '@/utils/misc';
import { useTranslation } from '@/hooks/useTranslation';
import { EMPTY_VIEW, type Shelf, type Tab } from './api';
import { formatCount, GROUPINGS, labelOf, sameView, SORTS } from './labels';
import { useLibraryScreen } from './store';
import { useAnswer } from './useAnswer';

const PILL =
  'eink-bordered h-8 shrink-0 rounded-full px-3 text-sm transition-colors duration-150 focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-base-content/25';

const Pill: React.FC<
  React.ButtonHTMLAttributes<HTMLButtonElement> & { on?: boolean; quiet?: boolean }
> = ({ on, quiet, className, ...rest }) => (
  <button
    type='button'
    {...rest}
    className={clsx(
      PILL,
      on
        ? 'bg-base-content text-base-100 font-medium'
        : quiet
          ? 'hover:bg-base-300/70 text-base-content/80'
          : 'bg-base-300/60 hover:bg-base-300',
      className,
    )}
  />
);

/** A native list looks right on Windows and Android, and works with a keyboard. */
const Pick: React.FC<{
  label: string;
  value: string;
  list: [string, string][];
  onPick: (value: string) => void;
  first?: string;
}> = ({ label, value, list, onPick, first }) => {
  const _ = useTranslation();
  return (
    <label className='eink-bordered bg-base-300/60 hover:bg-base-300 relative flex h-8 shrink-0 items-center rounded-full ps-3 text-sm transition-colors duration-150'>
      <span className='text-base-content/70 pe-1'>{label}</span>
      <select
        value={value}
        onChange={(event) => onPick(event.target.value)}
        className='h-8 max-w-44 cursor-pointer truncate rounded-full bg-transparent pe-2 font-medium focus:outline-hidden focus-visible:ring-2 focus-visible:ring-base-content/25'
      >
        {first !== undefined && <option value=''>{first}</option>}
        {list.map(([key, name]) => (
          <option key={key} value={key} className='bg-base-100 text-base-content'>
            {_(name)}
          </option>
        ))}
      </select>
    </label>
  );
};

const GROUP_SORTS: [string, string][] = [
  ['count', stub('Most files')],
  ['size', stub('Largest')],
  ['added', stub('Newest')],
];

export const Toolbar: React.FC = () => {
  const _ = useTranslation();
  const {
    view,
    labels,
    tabs,
    screen,
    setView,
    setTab,
    setScreen,
    setOpen,
    showShelf,
    openGroup,
    backTo,
  } = useLibraryScreen();
  const { data: shelves } = useAnswer<Shelf[]>('shelves');
  const shown = (shelves ?? []).filter((shelf) => !shelf.hidden);
  const tab = (key: Tab, label: string, count: number | undefined) => (
    <Pill
      role='tab'
      aria-selected={screen === 'books' && view.tab === key}
      on={screen === 'books' && view.tab === key}
      onClick={() => setTab(key)}
    >
      {label}
      {count !== undefined && (
        <span className='ms-1.5 text-xs tabular-nums opacity-70'>{formatCount(count)}</span>
      )}
    </Pill>
  );
  const levels = view.groups.length;
  const atGroups = view.path.length < levels;
  const { data: columns } = useAnswer<[string, number][]>('names', { kind: 'column' });
  const own = new Set((columns ?? []).map(([name]) => name.split(': ')[0]!));
  // A chosen column stays in the list, even when no book has it any more.
  for (const group of view.groups) if (group.startsWith('column:')) own.add(group.slice(7));
  const groupings: [string, string][] = [
    ...GROUPINGS,
    ...[...own].map((name): [string, string] => [`column:${name}`, name]),
  ];
  return (
    <div className='flex flex-col gap-2 px-4 pb-2'>
      <div role='tablist' aria-label={_('Library')} className='flex gap-1.5 overflow-x-auto py-0.5'>
        {tab('', _('All'), tabs?.all)}
        {tab('epub', 'EPUB', tabs?.epub)}
        {tab('pdf', 'PDF', tabs?.pdf)}
        {(tabs?.other ?? 0) > 0 && tab('other', _('Other'), tabs?.other)}
        <Pill
          role='tab'
          aria-selected={screen === 'changes'}
          on={screen === 'changes'}
          onClick={() => setScreen('changes')}
        >
          {_('Changes')}
          {(tabs?.unseen ?? 0) > 0 && (
            <span className='ms-1.5 text-xs tabular-nums opacity-70'>
              {formatCount(tabs!.unseen)}
            </span>
          )}
        </Pill>
        {shown.length > 0 && (
          <span aria-hidden='true' className='bg-base-300 my-1.5 w-px shrink-0' />
        )}
        {shown.map((shelf) => (
          <Pill
            key={shelf.id}
            quiet
            on={screen === 'books' && sameView(view, { ...EMPTY_VIEW, ...shelf.view })}
            onClick={() => showShelf(shelf.view)}
          >
            {shelf.name}
          </Pill>
        ))}
      </div>
      {screen === 'books' && (
        <div className='flex gap-1.5 overflow-x-auto py-0.5'>
          <Pick
            label={_('Group:')}
            value={view.groups[0] ?? ''}
            list={groupings}
            first={_('No groups')}
            onPick={(key) =>
              // Two levels: the second one stays when it still makes sense.
              setView({
                groups: key ? [key, ...view.groups.slice(1).filter((g) => g !== key)] : [],
              })
            }
          />
          {levels > 0 && (
            <Pick
              label={_('then:')}
              value={view.groups[1] ?? ''}
              list={groupings.filter(([key]) => key !== view.groups[0])}
              first={_('Files')}
              onPick={(key) => setView({ groups: [view.groups[0]!, ...(key ? [key] : [])] })}
            />
          )}
          {atGroups ? (
            <Pick
              label={_('Order:')}
              value={view.group_sort}
              list={GROUP_SORTS}
              first={_('Name')}
              onPick={(group_sort) => setView({ group_sort })}
            />
          ) : (
            <Pick
              label={_('Order:')}
              value={view.sort[0] ?? 'title'}
              list={
                SORTS.some(([key]) => key === view.sort[0])
                  ? SORTS
                  : [...SORTS, [view.sort[0] ?? 'title', _('Column')]]
              }
              onPick={(key) => setView({ sort: [key] })}
            />
          )}
          {view.groups.includes('similar') && (
            <label className='text-base-content/80 flex h-8 shrink-0 items-center gap-2 text-sm'>
              {_('Strict: {{percent}}%', { percent: Math.round(view.strict * 100) })}
              <input
                type='range'
                min={70}
                max={100}
                step={1}
                value={Math.round(view.strict * 100)}
                onChange={(event) => setView({ strict: Number(event.target.value) / 100 })}
                className='range range-xs w-28'
              />
            </label>
          )}
          <Pill on={view.rules.length > 0} onClick={() => setOpen({ what: 'filters' })}>
            <span className='flex items-center gap-1'>
              <MdFilterList size={17} aria-hidden='true' />
              {view.rules.length > 0
                ? _('{{count}} filters', { count: view.rules.length })
                : _('Filters')}
            </span>
          </Pill>
          {view.rules.length > 0 && (
            <button
              type='button'
              aria-label={_('Take all filters away')}
              title={_('Take all filters away')}
              className='touch-target hover:bg-base-300 flex h-8 w-8 shrink-0 items-center justify-center rounded-full'
              onClick={() => setView({ rules: [] })}
            >
              <MdClose size={17} />
            </button>
          )}
          <Pill onClick={() => setOpen({ what: 'shelves' })}>{_('Shelves…')}</Pill>
          <Pill onClick={() => setOpen({ what: 'text' })}>{_('Search inside books…')}</Pill>
        </div>
      )}
      {screen === 'books' && view.path.length > 0 && (
        <nav aria-label={_('You are here')} className='flex min-w-0 items-center text-sm'>
          <button
            type='button'
            className='hover:bg-base-300 flex shrink-0 items-center gap-1 rounded-md px-1.5 py-1'
            onClick={() => backTo(0)}
          >
            <MdHome size={16} aria-hidden='true' />
            {_(labelOf(groupings, view.groups[0] ?? ''))}
          </button>
          {view.path.map((key, level) => (
            <React.Fragment key={level}>
              <MdChevronRight aria-hidden='true' className='shrink-0 rtl:rotate-180' size={18} />
              {level === view.path.length - 1 ? (
                <span className='truncate px-1.5 py-1 font-medium' aria-current='page'>
                  {labels[level] || key || _('None')}
                </span>
              ) : (
                <button
                  type='button'
                  className='hover:bg-base-300 truncate rounded-md px-1.5 py-1'
                  onClick={() => {
                    backTo(level);
                    openGroup(key, labels[level] ?? key);
                  }}
                >
                  {labels[level] || key || _('None')}
                </button>
              )}
            </React.Fragment>
          ))}
        </nav>
      )}
    </div>
  );
};
