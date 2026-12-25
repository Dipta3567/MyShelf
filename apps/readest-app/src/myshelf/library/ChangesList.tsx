import clsx from 'clsx';
import React, { useCallback, useEffect, useState } from 'react';
import { Virtuoso } from 'react-virtuoso';
import { stubTranslation as stub } from '@/utils/misc';
import { useTranslation } from '@/hooks/useTranslation';
import { ask, coverUrl, errorText, type Change, type Root } from './api';
import type { useFileActions } from './fileActions';
import { formatTime } from './labels';
import { Badge, TextButton } from './parts';
import { useLibraryScreen } from './store';
import { useAnswer } from './useAnswer';

const PIECE = 100;

const KINDS: [key: string, label: string][] = [
  ['', stub('All changes')],
  ['added', stub('New')],
  ['changed', stub('Changed')],
  ['deleted', stub('Deleted')],
  ['moved', stub('Moved')],
  ['returned', stub('Back again')],
  ['scanned', stub('First scan')],
];

const TIMES: [days: number, label: string][] = [
  [0, stub('Any time')],
  [1, stub('Last day')],
  [7, stub('Last week')],
  [30, stub('Last month')],
  [365, stub('Last year')],
];

const SELECT =
  'select select-sm eink-bordered border-base-300 bg-base-100 h-9 rounded-lg border text-sm';

const nameOf = (path: string) => path.slice(path.lastIndexOf('/') + 1);

const Files: React.FC<{ id: number; actions: ReturnType<typeof useFileActions> }> = ({
  id,
  actions,
}) => {
  const _ = useTranslation();
  const setOpen = useLibraryScreen((s) => s.setOpen);
  const { data, error } = useAnswer<Change[]>('change', { id });
  if (!data) return <p className='px-4 pb-3 text-sm'>{error || _('Loading…')}</p>;
  return (
    <ul className='border-base-200 mx-4 mb-3 max-h-80 overflow-y-auto border-s-2 ps-3 text-sm'>
      {data.map((file) => (
        <li key={file.id} className='flex items-center gap-2 py-1'>
          <button
            type='button'
            disabled={file.file === null}
            className='min-w-0 flex-1 truncate text-start hover:underline'
            title={file.path}
            onClick={() => file.file !== null && setOpen({ what: 'details', file: file.file })}
          >
            {nameOf(file.path)}
          </button>
          {file.kind === 'deleted' && file.file !== null && (
            <TextButton
              onClick={() => void actions.run('hide', { files: [file.file], on: true })}
              title={_('Hides the deleted file from the list. You can show it again.')}
            >
              {_('Hide')}
            </TextButton>
          )}
        </li>
      ))}
    </ul>
  );
};

/** "Changes": what is new, changed, deleted, moved or back since I last looked. */
export const ChangesList: React.FC<{ actions: ReturnType<typeof useFileActions> }> = ({
  actions,
}) => {
  const _ = useTranslation();
  const version = useLibraryScreen((s) => s.version);
  const unseen = useLibraryScreen((s) => s.tabs?.unseen ?? 0);
  const { data: roots } = useAnswer<Root[]>('roots');
  const [filter, setFilter] = useState<{ kind: string; root: number | null; days: number }>({
    kind: '',
    root: null,
    days: 0,
  });
  const [list, setList] = useState<Change[]>([]);
  const [more, setMore] = useState(false);
  const [error, setError] = useState('');
  const [ready, setReady] = useState(false);
  const [opened, setOpened] = useState<number | null>(null);

  const load = useCallback(
    (offset: number, limit: number) => {
      const { kind, root, days } = filter;
      const since = days ? Date.now() - days * 86_400_000 : null;
      return ask<Change[]>('changes', { filter: { kind, root, since }, offset, limit });
    },
    [filter],
  );
  const shown = React.useRef(0);
  shown.current = list.length;
  useEffect(() => {
    let current = true;
    // After a change, as much as was on the screen is loaded again, so nothing jumps.
    const limit = Math.min(500, Math.max(PIECE, shown.current));
    load(0, limit)
      .then((rows) => {
        if (!current) return;
        setList(rows);
        setMore(rows.length === limit);
        setError('');
        setReady(true);
      })
      .catch((e) => current && setError(errorText(e)));
    return () => {
      current = false;
    };
  }, [load, version]);

  const loadMore = () => {
    if (!more) return;
    load(list.length, PIECE)
      .then((rows) => {
        setList((old) => [...old, ...rows]);
        setMore(rows.length === PIECE);
      })
      .catch((e) => setError(errorText(e)));
  };

  const sentence = (change: Change): string => {
    const count = change.count;
    const one = count === 1;
    const name = change.title || nameOf(change.path);
    switch (change.kind) {
      case 'added':
        return one ? name : _('{{count}} new files', { count });
      case 'deleted':
        return one ? name : _('{{count}} files deleted', { count });
      case 'moved':
        return one ? name : _('{{count}} files moved', { count });
      case 'returned':
        return one ? name : _('{{count}} files are back', { count });
      case 'scanned': {
        const files = (change.details as { files?: number } | null)?.files ?? 0;
        return _('Folder added with {{count}} files', { count: files });
      }
      default:
        return one ? name : _('{{count}} files changed', { count });
    }
  };

  return (
    <div className='flex h-full flex-col'>
      <div className='flex flex-wrap items-center gap-2 px-4 py-3'>
        <select
          aria-label={_('Kind of change')}
          className={SELECT}
          value={filter.kind}
          onChange={(event) => setFilter({ ...filter, kind: event.target.value })}
        >
          {KINDS.map(([key, label]) => (
            <option key={key} value={key}>
              {_(label)}
            </option>
          ))}
        </select>
        <select
          aria-label={_('Time')}
          className={SELECT}
          value={filter.days}
          onChange={(event) => setFilter({ ...filter, days: Number(event.target.value) })}
        >
          {TIMES.map(([days, label]) => (
            <option key={days} value={days}>
              {_(label)}
            </option>
          ))}
        </select>
        {(roots?.length ?? 0) > 1 && (
          <select
            aria-label={_('Folder')}
            className={clsx(SELECT, 'max-w-56')}
            value={filter.root ?? ''}
            onChange={(event) =>
              setFilter({ ...filter, root: event.target.value ? Number(event.target.value) : null })
            }
          >
            <option value=''>{_('All folders')}</option>
            {roots!.map((root) => (
              <option key={root.id} value={root.id}>
                {root.path}
              </option>
            ))}
          </select>
        )}
        <TextButton
          className='ms-auto'
          disabled={unseen === 0}
          onClick={() => void actions.run('seen')}
        >
          {_('Mark all as seen')}
        </TextButton>
      </div>
      {error && <p className='px-4 text-sm'>{error}</p>}
      {ready && list.length === 0 && (
        <p className='text-base-content/70 px-4 py-10 text-center text-sm'>
          {_('No changes here. New, moved and deleted files will be listed.')}
        </p>
      )}
      <Virtuoso
        className='min-h-0 flex-1'
        data={list}
        endReached={loadMore}
        computeItemKey={(_i, change) => change.id}
        itemContent={(_i, change) => (
          <div
            className={clsx('border-base-200 border-b', change.unseen && 'bg-base-200/50')}
            data-change={change.kind}
          >
            <button
              type='button'
              aria-expanded={opened === change.id}
              disabled={change.kind === 'scanned'}
              className='flex w-full items-center gap-3 px-4 py-2.5 text-start'
              onClick={() => setOpened(opened === change.id ? null : change.id)}
            >
              <ChangeCover content={change.count === 1 && change.cover ? change.content : null} />
              <span className='min-w-0 flex-1'>
                <span className='flex items-center gap-2'>
                  <Badge strong={change.unseen}>
                    {_(KINDS.find(([key]) => key === change.kind)?.[1] ?? change.kind)}
                  </Badge>
                  <span className='truncate text-sm font-medium'>{sentence(change)}</span>
                </span>
                {change.copy_of && (
                  <span className='text-base-content/80 mt-0.5 block text-xs'>
                    {change.copy_of[1] > 0
                      ? _('Another copy of “{{title}}”: has {{count}} more chapters', {
                          title: change.copy_of[0],
                          count: change.copy_of[1],
                        })
                      : change.copy_of[1] < 0
                        ? _('Another copy of “{{title}}”: has {{count}} fewer chapters', {
                            title: change.copy_of[0],
                            count: -change.copy_of[1],
                          })
                        : _('Another copy of “{{title}}”', { title: change.copy_of[0] })}
                  </span>
                )}
                <span className='text-base-content/70 mt-0.5 block truncate text-xs'>
                  {formatTime(change.at)} ·{' '}
                  {[change.root_path, change.folder].filter(Boolean).join('/')}
                </span>
                {change.kind === 'moved' && change.count === 1 && change.old_path && (
                  <span className='text-base-content/70 block truncate text-xs'>
                    {_('before: {{path}}', { path: change.old_path })}
                  </span>
                )}
              </span>
            </button>
            {opened === change.id && <Files id={change.id} actions={actions} />}
          </div>
        )}
      />
    </div>
  );
};

const ChangeCover: React.FC<{ content: number | null }> = ({ content }) => {
  const folder = useLibraryScreen((s) => s.status?.folder);
  const [failed, setFailed] = useState(false);
  return (
    <span aria-hidden='true' className='bg-base-300 h-12 w-[34px] shrink-0 overflow-hidden rounded'>
      {content !== null && folder && !failed && (
        <img
          src={coverUrl(folder, content)}
          alt=''
          loading='lazy'
          onError={() => setFailed(true)}
          className='h-full w-full object-cover'
        />
      )}
    </span>
  );
};
