import React, { useState } from 'react';
import { relaunch } from '@tauri-apps/plugin-process';
import Dialog from '@/components/Dialog';
import { useEnv } from '@/context/EnvContext';
import { useTranslation } from '@/hooks/useTranslation';
import { stubTranslation as stub } from '@/utils/misc';
import { toast, useLibraryActions } from './actions';
import { errorText } from './api';
import { LightSection } from './LightSection';
import { KIDS_COLLECTION, kidsView } from './KidsScreen';
import { useLibraryScreen } from './store';
import { formatSize, formatTime, STANDARD_RANGES } from './labels';
import { Confirm, TextButton, type Question } from './parts';
import { RANGE_NAMES, readLimits } from './ranges';
import { useAnswer } from './useAnswer';
import { useRanges } from './useRanges';

const RANGE_LABELS = {
  size: stub('File size, in MB'),
  chapters: stub('Number of chapters'),
  pages: stub('Number of pages'),
};

const RangeField: React.FC<{ name: (typeof RANGE_NAMES)[number]; limits: number[] }> = ({
  name,
  limits,
}) => {
  const _ = useTranslation();
  const { run } = useLibraryActions();
  const saved = limits.join(', ');
  const [typed, setTyped] = useState(saved);
  const wanted = readLimits(typed);
  const save = (next: number[]) => {
    setTyped(next.join(', '));
    void run('set_setting', { key: `ranges_${name}`, value: JSON.stringify(next) });
  };
  const standard = STANDARD_RANGES[name];
  return (
    <div className='mt-3'>
      <label className='block text-sm'>
        <span className='font-medium'>{_(RANGE_LABELS[name])}</span>
        <input
          value={typed}
          inputMode='decimal'
          aria-invalid={!wanted}
          onChange={(event) => setTyped(event.target.value)}
          className='input input-sm eink-bordered border-base-300 bg-base-100 mt-1 h-10 w-full rounded-lg border px-3 text-sm'
        />
      </label>
      {!wanted && (
        <p role='alert' className='mt-1 text-xs'>
          {_('Type numbers that go up, for example 10, 50, 200.')}
        </p>
      )}
      <div className='mt-1 flex justify-end gap-2'>
        {saved !== standard.join(', ') && (
          <TextButton onClick={() => save(standard)}>{_('Standard ranges')}</TextButton>
        )}
        {wanted && wanted.join(', ') !== saved && (
          <TextButton tone='main' onClick={() => save(wanted)}>
            {_('Save')}
          </TextButton>
        )}
      </div>
    </div>
  );
};

interface Backup {
  path: string;
  size: number;
  time: number | null;
}

/** Ranges for the groups, and the copies that the library makes of its own database. */
export const LibrarySettingsDialog: React.FC<{ onClose: () => void }> = ({ onClose }) => {
  const _ = useTranslation();
  const { appService } = useEnv();
  const { run } = useLibraryActions();
  const ranges = useRanges();
  const { data: backups } = useAnswer<Backup[]>('backups');
  const { data: kidsBooks } = useAnswer<number[]>('ids', { view: kidsView() });
  const setKids = useLibraryScreen((s) => s.setKids);
  const [question, setQuestion] = useState<Question | null>(null);
  const [waiting, setWaiting] = useState(false);
  const goBack = (backup: Backup) =>
    setQuestion({
      title: _('Go back to this library?'),
      text: _(
        'Groups, tags, ratings and chapters read will be as they were on {{date}}. No book file is changed. The library of today is kept as another backup.',
        { date: formatTime(backup.time) },
      ),
      action: _('Go back and restart'),
      run: async () => {
        if ((await run('restore', { path: backup.path })) === undefined) return;
        if (appService?.isDesktopApp) await relaunch();
        else setWaiting(true);
      },
    });
  return (
    <Dialog
      isOpen
      title={_('Library settings')}
      onClose={onClose}
      boxClassName='sm:max-w-[560px] sm:h-[80vh]'
      contentClassName='px-5! pb-6'
    >
      <section>
        <h3 className='text-sm font-semibold'>{_('Ranges for groups')}</h3>
        <p className='text-base-content/70 mt-1 text-sm'>
          {_('Each number is the end of one group. The last group has everything above it.')}
        </p>
        {RANGE_NAMES.map((name) => (
          <RangeField key={`${name} ${ranges[name].join()}`} name={name} limits={ranges[name]} />
        ))}
      </section>
      <section className='mt-6'>
        <h3 className='text-sm font-semibold'>{_('Kids mode')}</h3>
        <p className='text-base-content/70 mt-1 text-sm'>
          {_(
            'Shows only the books in the collection "{{name}}", with large covers and without menus. To add books, open the menu of a book and choose Tags, collections and groups.',
            { name: KIDS_COLLECTION },
          )}
        </p>
        <TextButton
          className='mt-3'
          disabled={!kidsBooks?.length}
          onClick={() => setKids(true).catch((error) => toast('error', errorText(error)))}
        >
          {_('Start kids mode ({{count}} books)', { count: kidsBooks?.length ?? 0 })}
        </TextButton>
      </section>
      <LightSection />
      <section className='mt-6'>
        <h3 className='text-sm font-semibold'>{_('Backups of the library')}</h3>
        <p className='text-base-content/70 mt-1 text-sm'>
          {_(
            'MyShelf makes these by itself and keeps them on this device. For another device or drive, use Backup & Restore in the settings menu.',
          )}
        </p>
        {waiting && (
          <p role='alert' className='eink-bordered bg-base-200 mt-3 rounded-lg p-3 text-sm'>
            {_('Close MyShelf completely and open it again to finish.')}
          </p>
        )}
        <TextButton
          className='mt-3'
          onClick={async () => {
            if (await run('backup_now', { path: null })) toast('success', _('Backup made'));
          }}
        >
          {_('Make a backup now')}
        </TextButton>
        <ul className='eink-bordered border-base-300 divide-base-200 mt-3 divide-y rounded-lg border empty:hidden'>
          {(backups ?? []).map((backup) => (
            <li key={backup.path} className='flex items-center gap-3 px-3 py-2 text-sm'>
              <span className='min-w-0 flex-1'>
                <span className='block'>{formatTime(backup.time)}</span>
                <span className='text-base-content/70 text-xs'>{formatSize(backup.size)}</span>
              </span>
              <TextButton onClick={() => goBack(backup)}>{_('Go back to this')}</TextButton>
            </li>
          ))}
        </ul>
      </section>
      <Confirm question={question} onClose={() => setQuestion(null)} />
    </Dialog>
  );
};
