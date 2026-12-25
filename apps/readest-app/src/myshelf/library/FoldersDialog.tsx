import React, { useState } from 'react';
import Dialog from '@/components/Dialog';
import { BoxedList, SettingsSwitchRow } from '@/components/settings/primitives';
import { useTranslation } from '@/hooks/useTranslation';
import { useLibraryActions } from './actions';
import type { Root } from './api';
import { formatSize, formatTime } from './labels';
import { Badge, Confirm, TextButton, type Question } from './parts';
import { useLibraryScreen } from './store';
import { useAnswer } from './useAnswer';

const FolderCard: React.FC<{ root: Root; onAsk: (question: Question) => void }> = ({
  root,
  onAsk,
}) => {
  const _ = useTranslation();
  const { run } = useLibraryActions();
  const [exclude, setExclude] = useState(root.exclude.join('\n'));
  const patterns = exclude
    .split('\n')
    .map((line) => line.trim())
    .filter(Boolean);
  const changed = patterns.join('\n') !== root.exclude.join('\n');
  return (
    <section
      className='eink-bordered border-base-300 rounded-lg border p-4'
      aria-label={root.path}
      data-root={root.id}
    >
      <div className='flex flex-wrap items-center gap-2'>
        <h3 className='min-w-0 flex-1 break-all text-sm font-semibold'>{root.path}</h3>
        {root.removable && <Badge>{root.drive || _('Portable drive')}</Badge>}
        {root.state === 'missing' && <Badge strong>{_('Not connected')}</Badge>}
      </div>
      <p className='text-base-content/70 mt-0.5 text-xs'>
        {[
          _('{{count}} files', { count: root.files }),
          formatSize(root.size),
          root.waiting > 0 && _('{{count}} still to read', { count: root.waiting }),
          root.scanned && _('last checked {{date}}', { date: formatTime(root.scanned) }),
        ]
          .filter(Boolean)
          .join(' · ')}
      </p>
      {root.state === 'missing' && (
        <p className='mt-2 text-sm'>
          {_('Your books and progress are kept. Connect the drive to read them.')}
        </p>
      )}
      {root.state === 'unsure' && (
        <div role='alert' className='eink-bordered bg-base-200 mt-3 rounded-lg p-3 text-sm'>
          <p>
            {_(
              'The folder looks empty or different. Nothing was marked as deleted, because this may be another drive.',
            )}
          </p>
          <TextButton
            className='mt-2'
            onClick={() =>
              onAsk({
                title: _('Is this the right folder?'),
                text: _(
                  'If you confirm, books that are not in the folder any more are marked as deleted. Your progress and notes are kept.',
                ),
                action: _('Yes, this is the right folder'),
                run: async () => {
                  await run('confirm_root', { root: root.id });
                },
              })
            }
          >
            {_('This is the right folder')}
          </TextButton>
        </div>
      )}
      <BoxedList className='mt-3'>
        <SettingsSwitchRow
          label={_('Read only')}
          description={_('The app cannot rename, move or delete files here')}
          checked={root.read_only}
          onChange={() =>
            void run('set_root', {
              root: root.id,
              read_only: !root.read_only,
              exclude: root.exclude,
            })
          }
        />
      </BoxedList>
      <label className='mt-3 block text-sm'>
        <span className='text-base-content/70'>
          {_('Leave out these folders or files, one per line, like Private or *.tmp.pdf')}
        </span>
        <textarea
          rows={2}
          value={exclude}
          onChange={(event) => setExclude(event.target.value)}
          className='textarea eink-bordered border-base-300 bg-base-100 mt-1 w-full rounded-lg border p-2 text-sm'
        />
      </label>
      <div className='mt-2 flex flex-wrap justify-end gap-2'>
        {changed && (
          <TextButton
            tone='main'
            onClick={() =>
              void run('set_root', {
                root: root.id,
                read_only: root.read_only,
                exclude: patterns,
              })
            }
          >
            {_('Save')}
          </TextButton>
        )}
        <TextButton
          onClick={() =>
            onAsk({
              title: _('Take this folder out of the library?'),
              text: (
                <>
                  <p className='mb-2 break-all font-medium'>{root.path}</p>
                  <p>
                    {_(
                      'No file is deleted. If you add the folder again, your progress and notes come back.',
                    )}
                  </p>
                </>
              ),
              action: _('Take out'),
              run: async () => {
                await run('remove_root', { root: root.id });
              },
            })
          }
        >
          {_('Take out of the library')}
        </TextButton>
      </div>
    </section>
  );
};

export const FoldersDialog: React.FC<{ onClose: () => void }> = ({ onClose }) => {
  const _ = useTranslation();
  const { run, addFolder } = useLibraryActions();
  const setOpen = useLibraryScreen((s) => s.setOpen);
  const { data: roots, error } = useAnswer<Root[]>('roots');
  const [question, setQuestion] = useState<Question | null>(null);
  const files = (roots ?? []).reduce((sum, root) => sum + root.files, 0);
  return (
    <Dialog
      isOpen
      title={_('Library folders')}
      onClose={onClose}
      boxClassName='sm:max-w-[640px] sm:h-[80vh]'
      contentClassName='px-5! pb-6'
    >
      <p className='text-base-content/70 text-sm'>
        {_('Books are read where they are. Nothing is copied, changed or moved.')}
      </p>
      <div className='my-3 flex flex-wrap items-center gap-2'>
        <TextButton tone='main' onClick={() => void addFolder()}>
          {_('Add folder')}
        </TextButton>
        <TextButton onClick={() => void run('scan')}>{_('Check for changes now')}</TextButton>
        <TextButton onClick={() => setOpen({ what: 'removed' })}>
          {_('Files removed from the list')}
        </TextButton>
        {files > 0 && (
          <span className='text-base-content/70 text-xs'>
            {_('{{count}} files', { count: files })}
          </span>
        )}
      </div>
      {error && <p className='text-sm'>{error}</p>}
      <div className='flex flex-col gap-4'>
        {roots?.map((root) => (
          <FolderCard
            key={`${root.id}-${root.exclude.join('|')}`}
            root={root}
            onAsk={setQuestion}
          />
        ))}
      </div>
      {roots?.length === 0 && (
        <p className='text-base-content/70 py-8 text-center text-sm'>{_('No folder added yet')}</p>
      )}
      <Confirm question={question} onClose={() => setQuestion(null)} />
    </Dialog>
  );
};
