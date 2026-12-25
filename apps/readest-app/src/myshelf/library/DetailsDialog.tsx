import clsx from 'clsx';
import React, { useMemo, useState } from 'react';
import { MdCheck, MdStar, MdStarBorder } from 'react-icons/md';
import { Virtuoso } from 'react-virtuoso';
import Dialog from '@/components/Dialog';
import { useTranslation } from '@/hooks/useTranslation';
import type { Chapter, Details, Row } from './api';
import { CoverForm } from './CoverForm';
import type { useFileActions } from './fileActions';
import {
  factsText,
  formatCount,
  formatDuration,
  formatSize,
  formatTime,
  healthText,
  progressText,
  QUALITIES,
  stateText,
  STATUSES,
} from './labels';
import { chapterTarget } from './openBook';
import { Badge, Cover, ProgressLine, RowBadges, TextButton } from './parts';
import { useLibraryScreen } from './store';
import { useAnswer } from './useAnswer';

type Actions = ReturnType<typeof useFileActions>;

const FIELD =
  'input input-sm eink-bordered border-base-300 bg-base-100 h-9 w-full rounded-lg border px-2.5 text-sm';

const Fact: React.FC<{ name: string; children: React.ReactNode }> = ({ name, children }) =>
  children ? (
    <div className='flex gap-3 py-1 text-sm'>
      <dt className='text-base-content/70 w-32 shrink-0'>{name}</dt>
      <dd className='min-w-0 flex-1 break-words'>{children}</dd>
    </div>
  ) : null;

const Heading: React.FC<{ children: React.ReactNode }> = ({ children }) => (
  <h3 className='mb-1.5 mt-6 text-[0.95rem] font-semibold'>{children}</h3>
);

/** Corrections stay in the library. The book file is never changed. */
const EditForm: React.FC<{ row: Row; actions: Actions; onDone: () => void }> = ({
  row,
  actions,
  onDone,
}) => {
  const _ = useTranslation();
  const [values, setValues] = useState({
    title: row.title,
    author: row.author,
    series: row.series,
    volume: row.volume ?? '',
    language: row.language,
  });
  const names = {
    title: _('Title'),
    author: _('Author'),
    series: _('Series'),
    volume: _('Volume'),
    language: _('Language'),
  };
  const keys = Object.keys(names) as (keyof typeof names)[];
  return (
    <form
      className='eink-bordered border-base-300 mt-3 flex flex-col gap-2 rounded-lg border p-3'
      onSubmit={(event) => {
        event.preventDefault();
        const before = { ...row, volume: row.volume ?? '' };
        const changes = Object.fromEntries(
          keys.filter((k) => values[k] !== before[k]).map((k) => [k, values[k].trim()]),
        );
        onDone();
        if (Object.keys(changes).length) void actions.run('edit', { files: [row.file], changes });
      }}
    >
      <p className='text-base-content/70 text-xs'>
        {_('The corrections stay in the library. The file itself is not changed.')}
      </p>
      {keys.map((key) => (
        <label key={key} className='flex items-center gap-3 text-sm'>
          <span className='text-base-content/70 w-24 shrink-0'>{names[key]}</span>
          <input
            value={values[key]}
            onChange={(event) => setValues({ ...values, [key]: event.target.value })}
            className={FIELD}
          />
        </label>
      ))}
      <div className='mt-1 flex justify-end gap-2'>
        <TextButton
          onClick={() => {
            onDone();
            void actions.run('edit', {
              files: [row.file],
              changes: Object.fromEntries(keys.map((k) => [k, null])),
            });
          }}
        >
          {_('Undo my corrections')}
        </TextButton>
        <TextButton type='submit' tone='main'>
          {_('Save')}
        </TextButton>
      </div>
    </form>
  );
};

const Stars: React.FC<{ rating: number | null; onRate: (rating: number | null) => void }> = ({
  rating,
  onRate,
}) => {
  const _ = useTranslation();
  return (
    <div role='group' aria-label={_('My rating')} className='flex items-center'>
      {[2, 4, 6, 8, 10].map((value) => {
        const Icon = (rating ?? 0) >= value ? MdStar : MdStarBorder;
        return (
          <button
            key={value}
            type='button'
            aria-label={_('{{count}} stars', { count: value / 2 })}
            aria-pressed={rating === value}
            className='touch-target p-0.5'
            onClick={() => onRate(rating === value ? null : value)}
          >
            <Icon size={22} />
          </button>
        );
      })}
    </div>
  );
};

const ChapterList: React.FC<{
  row: Row;
  chapters: Chapter[];
  read: number[];
  current: number | null;
  actions: Actions;
}> = ({ row, chapters, read, current, actions }) => {
  const _ = useTranslation();
  const done = useMemo(() => new Set(read), [read]);
  const [find, setFind] = useState('');
  const shown = useMemo(() => {
    const word = find.trim().toLocaleLowerCase();
    return chapters
      .map((chapter, index) => ({ chapter, index }))
      .filter(
        ({ chapter }) =>
          !word ||
          chapter.title.toLocaleLowerCase().includes(word) ||
          String(chapter.number) === word,
      );
  }, [chapters, find]);
  const mark = (indexes: number[], on: boolean) =>
    void actions.run('mark', { content: row.content, chapters: indexes, read: on });
  const real = chapters.filter((c) => c.kind === 'chapter').length;
  return (
    <>
      <div className='mt-6 flex flex-wrap items-center justify-between gap-2'>
        <h3 className='text-[0.95rem] font-semibold'>
          {_('{{count}} chapters', { count: real || chapters.length })}
          <span className='text-base-content/70 ms-2 text-xs font-normal'>
            {_('{{count}} read', { count: done.size })}
          </span>
        </h3>
        <input
          type='search'
          aria-label={_('Find a chapter')}
          placeholder={_('Find a chapter')}
          value={find}
          onChange={(event) => setFind(event.target.value)}
          className={clsx(FIELD, 'w-44!')}
        />
      </div>
      <div className='eink-bordered border-base-300 mt-2 overflow-hidden rounded-lg border'>
        <Virtuoso
          style={{ height: Math.min(360, Math.max(44, shown.length * 41)) }}
          totalCount={shown.length}
          initialTopMostItemIndex={Math.max(
            0,
            shown.findIndex((s) => s.index === current),
          )}
          itemContent={(i) => {
            const { chapter, index } = shown[i]!;
            const on = done.has(index);
            return (
              <div
                className={clsx(
                  'border-base-200 flex min-h-10 items-center gap-2 border-b px-2 text-sm',
                  index === current && 'bg-base-200 font-medium',
                )}
              >
                <button
                  type='button'
                  role='checkbox'
                  aria-checked={on}
                  aria-label={on ? _('Mark as not read') : _('Mark as read')}
                  title={on ? _('Mark as not read') : _('Mark as read')}
                  className={clsx(
                    'touch-target eink-bordered flex h-5 w-5 shrink-0 items-center justify-center rounded border',
                    on ? 'bg-base-content text-base-100' : 'border-base-content/40',
                  )}
                  onClick={(event) =>
                    // With Shift, everything before this chapter gets the same mark.
                    mark(
                      event.shiftKey ? Array.from({ length: index + 1 }, (_v, n) => n) : [index],
                      !on,
                    )
                  }
                >
                  {on && <MdCheck size={16} />}
                </button>
                <button
                  type='button'
                  disabled={row.state !== 'present' && row.identical < 2}
                  className='min-w-0 flex-1 truncate py-2 text-start hover:underline'
                  onClick={() =>
                    void actions.read([row.file], chapterTarget(row.format, chapter.place))
                  }
                >
                  {chapter.title ||
                    _('Chapter {{number}}', { number: chapter.number ?? index + 1 })}
                </button>
                {chapter.words > 0 && (
                  <span className='text-base-content/60 shrink-0 text-xs tabular-nums'>
                    {_('{{count}} words', { count: chapter.words })}
                  </span>
                )}
              </div>
            );
          }}
        />
      </div>
      <div className='mt-2 flex flex-wrap gap-2'>
        {current !== null && current > 0 && (
          <TextButton
            onClick={() =>
              mark(
                Array.from({ length: current }, (_v, n) => n),
                true,
              )
            }
          >
            {_('Mark everything before the current chapter as read')}
          </TextButton>
        )}
        {done.size > 0 && (
          <TextButton
            onClick={() =>
              mark(
                chapters.map((_c, n) => n),
                false,
              )
            }
          >
            {_('Mark all as not read')}
          </TextButton>
        )}
      </div>
    </>
  );
};

const Review: React.FC<{ content: number; text: string; actions: Actions }> = ({
  content,
  text,
  actions,
}) => {
  const _ = useTranslation();
  const [value, setValue] = useState(text);
  return (
    <div className='flex flex-col items-end gap-2'>
      <textarea
        aria-label={_('My notes about this book')}
        rows={3}
        maxLength={20000}
        value={value}
        onChange={(event) => setValue(event.target.value)}
        className='textarea eink-bordered border-base-300 bg-base-100 w-full rounded-lg border p-2.5 text-sm'
      />
      {value !== text && (
        <TextButton
          tone='main'
          onClick={() => void actions.run('review', { content, review: value })}
        >
          {_('Save')}
        </TextButton>
      )}
    </div>
  );
};

const Choices: React.FC<{
  label: string;
  list: [string, string][];
  value: string;
  onPick: (key: string) => void;
}> = ({ label, list, value, onPick }) => {
  const _ = useTranslation();
  return (
    <label className='text-base-content/70 flex items-center gap-2 text-sm'>
      {label}
      <select
        value={value}
        onChange={(event) => onPick(event.target.value)}
        className='select select-sm eink-bordered border-base-300 bg-base-100 text-base-content h-9 rounded-lg border'
      >
        {list.map(([key, name]) => (
          <option key={key} value={key}>
            {_(name)}
          </option>
        ))}
      </select>
    </label>
  );
};

export const DetailsDialog: React.FC<{ file: number; actions: Actions; onClose: () => void }> = ({
  file,
  actions,
  onClose,
}) => {
  const _ = useTranslation();
  const setOpen = useLibraryScreen((s) => s.setOpen);
  const { data, error } = useAnswer<Details>('details', { file });
  const [editing, setEditing] = useState(false);
  const [covering, setCovering] = useState(false);
  if (!data) {
    return (
      <Dialog isOpen title={_('About this book')} onClose={onClose} boxClassName='sm:max-w-[720px]'>
        <p className='p-6 text-sm'>{error || _('Loading…')}</p>
      </Dialog>
    );
  }
  const { row, more, tags = [], same = [], possible = [], chapters = [], progress } = data;
  const files = [row.file];
  const openable = row.state === 'present' || row.identical > 1;
  const kind = (name: string) =>
    tags
      .filter(([k]) => k === name)
      .map(([, value]) => value)
      .join(', ');
  return (
    <Dialog
      isOpen
      title={_('About this book')}
      onClose={onClose}
      boxClassName='sm:max-w-[720px] sm:h-[88vh]'
      contentClassName='px-5! pb-8'
    >
      <div className='flex gap-5'>
        <div className='eink-bordered h-[190px] w-[130px] shrink-0 overflow-hidden rounded-lg'>
          <Cover row={row} small={false} />
        </div>
        <div className='flex min-w-0 flex-1 flex-col gap-1.5'>
          <h2 className='break-words text-lg font-semibold leading-snug'>{row.title}</h2>
          <div className='text-base-content/80 text-sm'>{row.author || _('Unknown author')}</div>
          {row.series && (
            <div className='text-base-content/70 text-sm'>
              {row.series} {row.volume}
            </div>
          )}
          <div className='text-base-content/70 text-xs'>{factsText(_, row)}</div>
          <div className='flex flex-wrap gap-1'>
            <RowBadges row={row} />
          </div>
          <Stars
            rating={row.rating}
            onRate={(rating) => void actions.run('rate', { files, rating })}
          />
          <div className='mt-auto flex flex-wrap gap-2'>
            <TextButton tone='main' disabled={!openable} onClick={() => void actions.read(files)}>
              {row.fraction > 0 ? _('Continue reading') : _('Read')}
            </TextButton>
            {row.copies > 1 && row.work !== null && (
              <TextButton onClick={() => setOpen({ what: 'versions', work: row.work! })}>
                {_('Compare copies')}
              </TextButton>
            )}
            <TextButton onClick={() => setEditing(!editing)}>{_('Correct the details')}</TextButton>
            {row.content !== null && (
              <TextButton onClick={() => setCovering(!covering)}>
                {_('Change the cover')}
              </TextButton>
            )}
          </div>
        </div>
      </div>
      {(stateText(_, row) || healthText(_, row)) && (
        <p role='alert' className='eink-bordered bg-base-200 mt-4 rounded-lg p-3 text-sm'>
          {[stateText(_, row), healthText(_, row), row.problem].filter(Boolean).join('. ')}
          {row.health !== 'ok' && row.health !== 'waiting' && (
            <TextButton className='ms-3' onClick={() => void actions.run('retry', { files })}>
              {_('Try again')}
            </TextButton>
          )}
        </p>
      )}
      {covering && <CoverForm row={row} actions={actions} onDone={() => setCovering(false)} />}
      {editing && <EditForm row={row} actions={actions} onDone={() => setEditing(false)} />}

      <div className='mt-5 flex flex-wrap gap-4'>
        <Choices
          label={_('Status')}
          list={STATUSES}
          value={row.status}
          onPick={(status) => void actions.setStatus(files, status)}
        />
        <Choices
          label={_('Translation')}
          list={QUALITIES}
          value={row.quality}
          onPick={(quality) => void actions.setQuality(files, quality)}
        />
        <TextButton onClick={() => void actions.setFavourite(files, !row.favourite)}>
          {row.favourite ? _('Remove from favourites') : _('Add to favourites')}
        </TextButton>
        <TextButton onClick={() => actions.askTag(files)}>{_('Tags and groups…')}</TextButton>
      </div>

      {progress && (row.fraction > 0 || progress.read.length > 0) && (
        <>
          <Heading>{_('Progress')}</Heading>
          <ProgressLine value={row.fraction} />
          <p className='text-base-content/70 mt-1.5 text-sm'>
            {[
              progressText(_, row),
              progress.chapter !== null &&
                chapters[progress.chapter] &&
                _('now in “{{chapter}}”', { chapter: chapters[progress.chapter]!.title }),
              progress.page && progress.pages
                ? _('page {{page}} of {{pages}}', { page: progress.page, pages: progress.pages })
                : '',
              progress.seconds > 59 &&
                _('{{time}} of reading', { time: formatDuration(_, progress.seconds) }),
              progress.opened && _('last read {{date}}', { date: formatTime(progress.opened) }),
            ]
              .filter(Boolean)
              .join(' · ')}
          </p>
        </>
      )}

      {chapters.length > 0 && row.content !== null ? (
        <ChapterList
          row={row}
          chapters={chapters}
          read={progress?.read ?? []}
          current={progress?.chapter ?? null}
          actions={actions}
        />
      ) : (
        <>
          <Heading>{_('Chapters')}</Heading>
          <p className='text-base-content/70 text-sm'>
            {row.content === null
              ? _('This file has not been read yet')
              : row.scanned
                ? _('No chapters found. This book consists of scanned pages.')
                : _('No chapters found')}
          </p>
        </>
      )}

      {possible.length > 0 && (
        <>
          <Heading>{_('Maybe the same book')}</Heading>
          <ul className='eink-bordered border-base-300 divide-base-200 divide-y rounded-lg border'>
            {possible.map((match) => (
              <li key={match.row.file} className='flex items-center gap-3 p-2.5'>
                <div className='h-14 w-[39px] shrink-0 overflow-hidden rounded'>
                  <Cover row={match.row} />
                </div>
                <div className='min-w-0 flex-1 text-sm'>
                  <button
                    type='button'
                    className='block max-w-full truncate font-medium hover:underline'
                    onClick={() => setOpen({ what: 'details', file: match.row.file })}
                  >
                    {match.row.title}
                  </button>
                  <div className='text-base-content/70 truncate text-xs'>
                    {[match.row.author, factsText(_, match.row)].filter(Boolean).join(' · ')}
                  </div>
                  <div className='text-base-content/70 text-xs'>{match.reasons.join(', ')}</div>
                </div>
                <div className='flex shrink-0 flex-col gap-1.5 sm:flex-row'>
                  {match.decision !== 'same' && (
                    <TextButton
                      onClick={() =>
                        void actions.run('decide', {
                          a: row.content,
                          b: match.row.content,
                          decision: 'same',
                        })
                      }
                    >
                      {_('Same book')}
                    </TextButton>
                  )}
                  {match.decision !== 'not' && (
                    <TextButton
                      onClick={() =>
                        void actions.run('decide', {
                          a: row.content,
                          b: match.row.content,
                          decision: 'not',
                        })
                      }
                    >
                      {_('Not the same')}
                    </TextButton>
                  )}
                  {match.decision && (
                    <TextButton
                      onClick={() =>
                        void actions.run('decide', {
                          a: row.content,
                          b: match.row.content,
                          decision: null,
                        })
                      }
                    >
                      {_('Undo')}
                    </TextButton>
                  )}
                </div>
              </li>
            ))}
          </ul>
        </>
      )}

      {row.content !== null && (
        <>
          <Heading>{_('My notes about this book')}</Heading>
          <Review
            key={row.content}
            content={row.content}
            text={more?.review ?? ''}
            actions={actions}
          />
        </>
      )}

      {more?.description && (
        <>
          <Heading>{_('Description')}</Heading>
          <p className='whitespace-pre-line text-sm leading-relaxed'>{more.description}</p>
        </>
      )}

      <Heading>{_('File')}</Heading>
      <dl>
        <Fact name={_('Name')}>{row.name}</Fact>
        <Fact name={_('Folder')}>{row.folder}</Fact>
        <Fact name={_('Size')}>
          {formatSize(row.size)} ({formatCount(row.size)} {_('bytes')})
        </Fact>
        <Fact name={_('Added')}>{formatTime(row.added)}</Fact>
        {same.length > 1 && (
          <Fact name={_('Identical files')}>
            {same
              .filter((other) => other.file !== row.file)
              .map((other) => (
                <div key={other.file}>
                  {other.folder}/{other.name}{' '}
                  {other.state !== 'present' && <Badge>{stateText(_, other)}</Badge>}
                </div>
              ))}
          </Fact>
        )}
      </dl>
      {more && (
        <>
          <Heading>{_('What is inside')}</Heading>
          <dl>
            <Fact name={_('Language')}>{row.language}</Fact>
            <Fact name={_('Publisher')}>{more.publisher}</Fact>
            <Fact name={_('Published')}>{more.published}</Fact>
            <Fact name={_('Identifier')}>{more.identifier}</Fact>
            <Fact name={_('Words')}>{row.words > 0 && formatCount(row.words)}</Fact>
            <Fact name={_('Pictures')}>
              {row.images > 0 &&
                `${formatCount(row.images)}${
                  more.image_width ? ` (${more.image_width} × ${more.image_height})` : ''
                }`}
            </Fact>
            <Fact name={_('Audio and video')}>
              {[more.has_audio && _('Audio'), more.has_video && _('Video')]
                .filter(Boolean)
                .join(', ')}
            </Fact>
            <Fact name={_('Tags')}>{kind('tag')}</Fact>
            <Fact name={_('Collections')}>{kind('collection')}</Fact>
            <Fact name={_('My group')}>{kind('group')}</Fact>
            <Fact name={_('Subjects')}>{kind('subject')}</Fact>
            {tags
              .filter(([k]) => k === 'column')
              .map(([, text]) => (
                <Fact key={text} name={text.split(': ')[0]!}>
                  {text.split(': ').slice(1).join(': ')}
                </Fact>
              ))}
            <Fact name={_('Chapter list')}>
              {chapters.length > 0 &&
                (more.detected
                  ? _('Found in the text, so it can contain mistakes')
                  : _('From the table of contents of the book'))}
            </Fact>
            <Fact name={_('Text')}>
              {!more.text_reliable && _('The text of this file cannot be compared reliably')}
            </Fact>
            <Fact name='SHA-256'>
              {more.sha256 && <span className='font-mono text-xs'>{more.sha256}</span>}
            </Fact>
          </dl>
        </>
      )}
    </Dialog>
  );
};
