import React from 'react';
import { MdPause, MdPlayArrow } from 'react-icons/md';
import { useTranslation } from '@/hooks/useTranslation';
import { useLibraryActions } from './actions';
import { formatCount, formatSize } from './labels';
import { useLibraryScreen } from './store';

/** What the library is doing now, with a pause button. The app can be used meanwhile. */
export const StatusLine: React.FC<{ shown: { files: number; total: number } | null }> = ({
  shown,
}) => {
  const _ = useTranslation();
  const { run } = useLibraryActions();
  const answer = useLibraryScreen((s) => s.status);
  const tabs = useLibraryScreen((s) => s.tabs);
  const work = answer?.status;
  // The list of changes shows no books. There the line tells about the whole library.
  const files = shown?.files ?? tabs?.all ?? 0;
  const total = shown?.total ?? files;
  const text = !work?.stage
    ? ''
    : work.stage === 'files'
      ? _('Looking for files: {{count}} found', { count: work.done })
      : work.stage === 'fingerprints'
        ? _('Comparing files: {{done}} of {{total}}', {
            done: formatCount(work.done),
            total: formatCount(work.total),
          })
        : work.stage === 'covers'
          ? _('Making covers again: {{done}} of {{total}}', {
              done: formatCount(work.done),
              total: formatCount(work.total),
            })
          : work.stage === 'texts'
            ? _('Search index: {{done}} of {{total}} books', {
                done: formatCount(work.done),
                total: formatCount(work.total),
              })
            : _('Reading books: {{done}} of {{total}}', {
                done: formatCount(work.done),
                total: formatCount(work.total),
              });
  return (
    <footer className='border-base-300 text-base-content/70 flex h-8 shrink-0 items-center gap-3 border-t px-4 text-xs'>
      <span className='truncate' data-testid='count'>
        {files === (tabs?.all ?? 0) || files === total
          ? _('{{count}} files', { count: files })
          : _('{{files}} files in {{count}} groups', { files: formatCount(files), count: total })}
        {tabs && files === tabs.all && ` · ${formatSize(tabs.size)}`}
        {(tabs?.problems ?? 0) > 0 &&
          ` · ${_('{{count}} cannot be read', { count: tabs!.problems })}`}
      </span>
      <span role='status' className='ms-auto truncate'>
        {work?.message || text}
      </span>
      {(work?.stage || work?.paused) && (
        <>
          {work.total > 0 && work.stage !== 'files' && (
            <progress className='progress w-24' value={work.done} max={work.total} />
          )}
          <button
            type='button'
            aria-label={work.paused ? _('Continue') : _('Pause')}
            title={work.paused ? _('Continue') : _('Pause')}
            className='touch-target hover:bg-base-300 flex h-6 w-6 items-center justify-center rounded-full'
            onClick={() => void run('pause', { on: !work.paused })}
          >
            {work.paused ? <MdPlayArrow size={16} /> : <MdPause size={16} />}
          </button>
        </>
      )}
    </footer>
  );
};
