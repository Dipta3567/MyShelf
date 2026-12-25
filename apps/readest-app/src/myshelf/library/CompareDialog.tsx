import clsx from 'clsx';
import React, { useMemo, useState } from 'react';
import { TableVirtuoso } from 'react-virtuoso';
import Dialog from '@/components/Dialog';
import { useTranslation } from '@/hooks/useTranslation';
import type { CompareLine, Comparison, CopyColumn, Row } from './api';
import type { useFileActions } from './fileActions';
import {
  factsText,
  formatCount,
  formatDate,
  formatSize,
  healthText,
  labelOf,
  progressText,
  QUALITIES,
  stateText,
} from './labels';
import { Badge, Cover, RowBadges, TextButton } from './parts';
import { useLibraryScreen } from './store';
import { useAnswer } from './useAnswer';

type Actions = ReturnType<typeof useFileActions>;

/** More columns than this do not fit side by side, so I choose which ones. */
export const MOST_COLUMNS = 8;

/** All files of one book, each with its own row. From here I choose what to compare. */
export const VersionsDialog: React.FC<{ work: number; actions: Actions; onClose: () => void }> = ({
  work,
  actions,
  onClose,
}) => {
  const _ = useTranslation();
  const setOpen = useLibraryScreen((s) => s.setOpen);
  const { data: rows, error } = useAnswer<Row[]>('versions', { work });
  const [chosen, setChosen] = useState<Set<number> | null>(null);
  const marked = chosen ?? new Set((rows ?? []).slice(0, MOST_COLUMNS).map((r) => r.file));
  return (
    <Dialog
      isOpen
      title={_('Copies of this book')}
      onClose={onClose}
      boxClassName='sm:max-w-[760px] sm:h-[80vh]'
      contentClassName='px-5! pb-6'
    >
      {!rows ? (
        <p className='py-6 text-sm'>{error || _('Loading…')}</p>
      ) : (
        <>
          <p className='text-base-content/70 text-sm'>
            {_('Every file is kept. Choose the files to compare.')}
          </p>
          <ul className='eink-bordered border-base-300 divide-base-200 my-3 divide-y rounded-lg border'>
            {rows.map((row) => (
              <li key={row.file} className='flex items-center gap-3 p-2.5' data-file={row.file}>
                <input
                  type='checkbox'
                  aria-label={_('Compare {{name}}', { name: row.name })}
                  className='checkbox checkbox-sm'
                  checked={marked.has(row.file)}
                  disabled={!marked.has(row.file) && marked.size >= MOST_COLUMNS}
                  onChange={() => {
                    const next = new Set(marked);
                    if (!next.delete(row.file)) next.add(row.file);
                    setChosen(next);
                  }}
                />
                <div className='h-16 w-11 shrink-0 overflow-hidden rounded'>
                  <Cover row={row} />
                </div>
                <div className='min-w-0 flex-1 text-sm'>
                  <button
                    type='button'
                    className='block max-w-full truncate font-medium hover:underline'
                    onClick={() => setOpen({ what: 'details', file: row.file })}
                  >
                    {row.title}
                  </button>
                  <div className='text-base-content/70 truncate text-xs'>
                    {[progressText(_, row), factsText(_, row)].filter(Boolean).join(' · ')}
                  </div>
                  <div
                    className='text-base-content/60 truncate text-xs'
                    title={`${row.folder}/${row.name}`}
                  >
                    {row.folder}/{row.name}
                  </div>
                  <div className='mt-1 flex flex-wrap gap-1'>
                    <RowBadges row={{ ...row, copies: 1 }} />
                  </div>
                </div>
                <TextButton
                  disabled={row.state !== 'present' && row.identical < 2}
                  onClick={() => void actions.read([row.file])}
                >
                  {_('Read')}
                </TextButton>
              </li>
            ))}
          </ul>
          <div className='flex justify-end'>
            <TextButton
              tone='main'
              disabled={marked.size < 2}
              onClick={() => setOpen({ what: 'compare', files: [...marked] })}
            >
              {_('Compare {{count}} files', { count: marked.size })}
            </TextButton>
          </div>
        </>
      )}
    </Dialog>
  );
};

/** A line of facts. `best` marks the highest value, but only when the files differ. */
interface FactLine {
  name: string;
  cell: (copy: CopyColumn) => React.ReactNode;
  best?: (copy: CopyColumn) => number;
}

type Item =
  | { what: 'fact'; line: FactLine }
  | { what: 'buttons' }
  | { what: 'chapter'; line: CompareLine };

const TABLE_PARTS = {
  Table: (props: React.TableHTMLAttributes<HTMLTableElement>) => (
    <table {...props} className='w-full border-collapse' />
  ),
};
const LINE = 'border-base-200 border-t';

export const CompareDialog: React.FC<{
  files: number[];
  actions: Actions;
  onClose: () => void;
}> = ({ files, actions, onClose }) => {
  const _ = useTranslation();
  const setOpen = useLibraryScreen((s) => s.setOpen);
  const { data, error } = useAnswer<Comparison>('compare', { files });
  const [only, setOnly] = useState(false);
  const lines = useMemo(
    () =>
      (data?.lines ?? []).filter(
        (line) => !only || line.cells.some((cell) => !cell || cell.note !== ''),
      ),
    [data, only],
  );
  if (!data) {
    return (
      <Dialog isOpen title={_('Compare copies')} onClose={onClose} boxClassName='sm:max-w-[960px]'>
        <p className='p-6 text-sm'>{error || _('Loading…')}</p>
      </Dialog>
    );
  }
  const { copies, verdict } = data;
  const first = copies[0];
  const facts: FactLine[] = [
    { name: _('Chapters'), cell: (c) => c.chapters || _('None found'), best: (c) => c.chapters },
    {
      name: _('First and last chapter'),
      cell: (c) => (c.first === null ? '–' : `${c.first} – ${c.last}`),
    },
    {
      name: _('Missing chapters'),
      cell: (c) => c.missing || (c.first === null ? '–' : _('None')),
    },
    {
      name: _('Pages'),
      cell: (c) =>
        c.pages ?? (c.estimated_pages ? _('about {{count}}', { count: c.estimated_pages }) : '–'),
      best: (c) => c.pages ?? c.estimated_pages,
    },
    {
      name: _('Words'),
      cell: (c) => (c.words ? formatCount(c.words) : '–'),
      best: (c) => c.words,
    },
    {
      name: _('Pictures'),
      cell: (c) =>
        c.images
          ? `${c.images}${c.image_width ? ` (${c.image_width} × ${c.image_height})` : ''}`
          : _('None'),
      best: (c) => c.images,
    },
    {
      name: _('Audio and video'),
      cell: (c) =>
        [c.has_audio && _('Audio'), c.has_video && _('Video')].filter(Boolean).join(', ') ||
        _('None'),
    },
    { name: _('Format'), cell: (c) => c.format.toUpperCase() },
    { name: _('Size'), cell: (c) => formatSize(c.size) },
    { name: _('Language'), cell: (c) => c.language || '–' },
    { name: _('Author'), cell: (c) => c.author || '–' },
    { name: _('Publisher'), cell: (c) => c.publisher || '–' },
    { name: _('File changed'), cell: (c) => formatDate(c.modified) },
    { name: _('My progress'), cell: (c) => progressText(_, c) || '–' },
    {
      name: _('Condition'),
      cell: (c) => [stateText(_, c), healthText(_, c)].filter(Boolean).join(', ') || _('Good'),
    },
    {
      name: _('File'),
      cell: (c) => (
        <span className='break-all text-xs'>
          {c.folder}/{c.name}
        </span>
      ),
    },
  ];
  const isBest = (line: FactLine, copy: CopyColumn) => {
    if (!line.best) return false;
    const values = copies.map(line.best);
    const top = Math.max(...values);
    return top > 0 && line.best(copy) === top && values.some((v) => v < top);
  };
  const COLUMN = 'min-w-[170px] max-w-[260px] px-3 py-2 align-top text-start text-sm font-normal';
  const NAME =
    'bg-base-100 sticky start-0 z-10 w-[150px] min-w-[150px] px-3 py-2 text-start text-sm';

  const head = (
    <tr className='bg-base-100'>
      <th scope='col' className={NAME}>
        {_('File')}
      </th>
      {copies.map((copy) => (
        <th key={copy.file} scope='col' className={COLUMN} data-file={copy.file}>
          <span className='flex items-start gap-2'>
            <span className='h-14 w-10 shrink-0 overflow-hidden rounded'>
              <Cover row={copy} />
            </span>
            <span className='min-w-0'>
              <span className='line-clamp-2 font-semibold' title={copy.title}>
                {copy.title}
              </span>
              <span className='mt-0.5 flex flex-wrap gap-1'>
                {verdict.best === copy.file && <Badge strong>{_('Most complete')}</Badge>}
                {copy.main && <Badge>{_('Main copy')}</Badge>}
                {copy.identical > 1 && <Badge>{_('Identical')}</Badge>}
                {copy.quality && <Badge>{_(labelOf(QUALITIES, copy.quality))}</Badge>}
              </span>
            </span>
          </span>
        </th>
      ))}
    </tr>
  );
  const factCells = (line: FactLine) => (
    <>
      <th scope='row' className={clsx(NAME, LINE, 'text-base-content/70 font-normal')}>
        {line.name}
      </th>
      {copies.map((copy) => (
        <td key={copy.file} className={clsx(COLUMN, LINE, isBest(line, copy) && 'font-semibold')}>
          {line.cell(copy)}
          {isBest(line, copy) && <span title={_('Highest')}> ▲</span>}
        </td>
      ))}
    </>
  );
  const buttonCells = (
    <>
      <th scope='row' className={clsx(NAME, LINE, 'text-base-content/70 font-normal')}>
        {_('Actions')}
      </th>
      {copies.map((copy) => (
        <td key={copy.file} className={clsx(COLUMN, LINE)}>
          <span className='flex flex-col items-stretch gap-1.5'>
            <TextButton
              tone='main'
              disabled={copy.state !== 'present' && copy.identical < 2}
              onClick={() => void actions.read([copy.file])}
            >
              {_('Read')}
            </TextButton>
            {!copy.main && copy.content !== null && (
              <TextButton
                onClick={() => void actions.run('choose_main', { content: copy.content })}
              >
                {_('Make this the main copy')}
              </TextButton>
            )}
            <select
              aria-label={_('Translation')}
              value={copy.quality}
              onChange={(event) => void actions.setQuality([copy.file], event.target.value)}
              className='select select-sm eink-bordered border-base-300 bg-base-100 h-9 rounded-lg border'
            >
              {QUALITIES.map(([key, name]) => (
                <option key={key} value={key}>
                  {_(name)}
                </option>
              ))}
            </select>
            {copies
              .filter(
                (from) =>
                  from.fraction > 0 && from.content !== copy.content && copy.content !== null,
              )
              .slice(0, 3)
              .map((from) => (
                <TextButton
                  key={from.file}
                  onClick={() =>
                    actions.ask({
                      title: _('Take over my progress?'),
                      text: _(
                        'My place in “{{from}}” is found by chapter and set in “{{to}}”. The progress that “{{to}}” has now is replaced.',
                        { from: from.name, to: copy.name },
                      ),
                      action: _('Take over progress'),
                      run: async () => {
                        await actions.run('copy_progress', {
                          from: from.content,
                          to: copy.content,
                          overwrite: true,
                        });
                      },
                    })
                  }
                >
                  <span className='truncate'>
                    {_('Take progress from {{name}}', { name: from.name })}
                  </span>
                </TextButton>
              ))}
            <TextButton onClick={() => setOpen({ what: 'details', file: copy.file })}>
              {_('About this book')}
            </TextButton>
            <TextButton
              disabled={copy.state !== 'present'}
              onClick={() => actions.askDelete([copy.file], copy)}
            >
              {_('Delete file…')}
            </TextButton>
          </span>
        </td>
      ))}
    </>
  );
  const chapterCells = (line: CompareLine) => (
    <>
      <th scope='row' className={clsx(NAME, LINE, 'font-normal')} title={line.title}>
        <span className='line-clamp-2'>
          {line.title || _('Chapter {{number}}', { number: line.number ?? '' })}
        </span>
      </th>
      {line.cells.map((cell, column) => {
        const copy = copies[column]!;
        return (
          <td key={copy.file} className={clsx(COLUMN, LINE)}>
            {cell ? (
              <span className='flex flex-wrap items-center gap-x-2'>
                <span className='tabular-nums'>
                  {cell.words ? _('{{count}} words', { count: cell.words }) : '✓'}
                </span>
                {cell.note === 'shorter' && <Badge>{_('Shorter')}</Badge>}
                {cell.note === 'cut' && <Badge strong>{_('Cut off?')}</Badge>}
              </span>
            ) : (
              <Badge strong>{_('Missing')}</Badge>
            )}
          </td>
        );
      })}
    </>
  );
  // Facts, buttons and chapters in one table, because a book can have thousands of chapters.
  const items: Item[] = [
    ...(only ? [] : facts.map((line): Item => ({ what: 'fact', line }))),
    { what: 'buttons' },
    ...lines.map((line): Item => ({ what: 'chapter', line })),
  ];
  const openable = copies.filter((c) => c.state === 'present');
  return (
    <Dialog
      isOpen
      title={_('Compare copies')}
      onClose={onClose}
      onBack={
        first?.work != null ? () => setOpen({ what: 'versions', work: first.work! }) : undefined
      }
      boxClassName='sm:max-w-[min(1200px,94vw)] sm:h-[92vh]'
      contentClassName='flex! flex-col px-0! pb-0!'
    >
      <div className='shrink-0 px-5 pb-3'>
        <p className='text-[0.95rem] font-medium' data-testid='verdict'>
          {verdict.sentence}
        </p>
        {verdict.extras.map((extra) => (
          <p key={extra} className='text-base-content/70 text-sm'>
            {extra}
          </p>
        ))}
        <div className='mt-2 flex flex-wrap items-center gap-3'>
          {openable.length >= 2 && (
            <TextButton
              onClick={() => void actions.read(openable.slice(0, 2).map((copy) => copy.file))}
            >
              {_('Read two copies side by side')}
            </TextButton>
          )}
          <label className='flex items-center gap-2 text-sm'>
            <input
              type='checkbox'
              className='checkbox checkbox-sm'
              checked={only}
              onChange={(event) => setOnly(event.target.checked)}
            />
            {_('Only chapters that differ')}
          </label>
        </div>
      </div>
      <TableVirtuoso
        className='border-base-300 min-h-0 flex-1 border-t'
        data={items}
        components={TABLE_PARTS}
        fixedHeaderContent={() => head}
        itemContent={(_index, item) =>
          item.what === 'fact'
            ? factCells(item.line)
            : item.what === 'buttons'
              ? buttonCells
              : chapterCells(item.line)
        }
      />
    </Dialog>
  );
};
