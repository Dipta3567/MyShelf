import React, { useState } from 'react';
import { open as openDialog } from '@tauri-apps/plugin-dialog';
import { revealItemInDir } from '@tauri-apps/plugin-opener';
import Dialog from '@/components/Dialog';
import { useEnv } from '@/context/EnvContext';
import { useTranslation } from '@/hooks/useTranslation';
import { isLocalSendEnabled } from '@/services/localsend/devicePrefs';
import { eventDispatcher } from '@/utils/event';
import { toast, useLibraryActions } from './actions';
import { ask, errorText, type Root, type Row } from './api';
import { booksToSend } from './openBook';
import { Confirm, TextButton, type Question } from './parts';
import { useLibraryScreen } from './store';

type Form =
  | { what: 'rename'; row: Row }
  | { what: 'move'; files: number[] }
  | { what: 'tag'; files: number[] }
  | { what: 'bundle'; files: number[] };

const TAG_KINDS = ['tag', 'collection', 'group', 'column'] as const;

/**
 * Actions on files, together with their questions. Anything that touches a file
 * on the disk asks first; the library refuses folders marked "read only".
 */
export const useFileActions = () => {
  const _ = useTranslation();
  const { appService } = useEnv();
  const { run, runOnFiles, read, pickFolder } = useLibraryActions();
  const [question, setQuestion] = useState<Question | null>(null);
  const [form, setForm] = useState<Form | null>(null);
  const stopSelecting = () => useLibraryScreen.getState().setSelected(null);

  const actions = {
    run,
    read,
    ask: setQuestion,
    setStatus: (files: number[], status: string) => run('set_status', { files, status }),
    setQuality: (files: number[], quality: string) => run('quality', { files, quality }),
    setFavourite: (files: number[], on: boolean) => run('favourite', { files, on }),
    setHidden: (files: number[], on: boolean) => run('hide', { files, on }),
    /** Only when I switched on "nearby devices" in the settings. */
    canSend: isLocalSendEnabled(),
    sendNearby: async (files: number[]) => {
      try {
        const { books, left } = await booksToSend(files);
        if (left) toast('info', _('ZIP files are not sent. Open them and send the books inside.'));
        if (books.length) await eventDispatcher.dispatch('localsend-send-books', { books });
        stopSelecting();
      } catch (error) {
        toast('error', errorText(error));
      }
    },
    askTag: (files: number[]) => setForm({ what: 'tag', files }),
    askRename: (row: Row) => setForm({ what: 'rename', row }),
    askMove: (files: number[]) => setForm({ what: 'move', files }),
    askBundle: (files: number[]) => setForm({ what: 'bundle', files }),
    showInFolder: async (row: Row) => {
      const path = `${row.folder}/${row.name}`;
      try {
        await revealItemInDir(
          appService?.osPlatform === 'windows' ? path.replaceAll('/', '\\') : path,
        );
      } catch (error) {
        toast('error', errorText(error));
      }
    },
    copyTo: async (files: number[]) => {
      const folder = await pickFolder();
      if (!folder) return;
      toast('info', _('Copying…'));
      await runOnFiles('copy_to', { files, folder }, (count) =>
        _('{{count}} files copied', { count }),
      );
    },
    relocate: async (row: Row) => {
      const path = await openDialog({ title: _('Choose where the file is now'), multiple: false });
      if (typeof path !== 'string') return;
      if ((await run('relocate', { file: row.file, path })) !== undefined)
        toast('success', _('The file is found again'));
    },
    askRemove: (files: number[]) =>
      setQuestion({
        title: _('Remove from the list?'),
        text: _(
          'The library forgets {{count}} files. The files stay on the disk, and you can put them back later.',
          { count: files.length },
        ),
        action: _('Remove from the list'),
        run: async () => {
          stopSelecting();
          await runOnFiles('remove', { files }, (count) =>
            _('{{count}} files removed from the list', { count }),
          );
        },
      }),
    askDelete: (files: number[], row?: Row) =>
      setQuestion({
        title:
          files.length === 1
            ? _('Delete this file?')
            : _('Delete {{count}} files?', { count: files.length }),
        text: (
          <>
            {row && <p className='mb-2 break-words font-medium'>{`${row.folder}/${row.name}`}</p>}
            <p>
              {appService?.isMobile
                ? _('The file goes to the trash of the app. You can bring it back from there.')
                : _(
                    'The file goes to the Recycle Bin. If its drive has no Recycle Bin, nothing is deleted.',
                  )}
            </p>
          </>
        ),
        action: appService?.isMobile ? _('Move to trash') : _('Move to Recycle Bin'),
        danger: true,
        run: async () => {
          stopSelecting();
          await runOnFiles('recycle', { files }, (count) =>
            _('{{count}} files deleted', { count }),
          );
        },
      }),
  };

  const dialogs = (
    <>
      <Confirm question={question} onClose={() => setQuestion(null)} />
      {form?.what === 'rename' && (
        <RenameForm
          row={form.row}
          onClose={() => setForm(null)}
          onDone={(name) => run('rename', { file: form.row.file, name })}
        />
      )}
      {form?.what === 'move' && (
        <MoveForm
          count={form.files.length}
          files={form.files}
          onClose={() => setForm(null)}
          onDone={async (folder) => {
            stopSelecting();
            await runOnFiles('move_into', { files: form.files, folder }, (count) =>
              _('{{count}} files moved', { count }),
            );
          }}
        />
      )}
      {form?.what === 'bundle' && (
        <BundleForm
          count={form.files.length}
          onClose={() => setForm(null)}
          onDone={async (name) => {
            const folder = await pickFolder();
            if (!folder) return;
            toast('info', _('Copying…'));
            const path = await run<string>('bundle', { files: form.files, folder, name });
            if (path) toast('success', _('Saved as {{path}}', { path }), 8000);
          }}
        />
      )}
      {form?.what === 'tag' && (
        <TagForm
          files={form.files}
          onClose={() => setForm(null)}
          onDone={({ kind, name, value, on, ...rest }) =>
            kind === 'column'
              ? run('column', { ...rest, name, value: on ? value : '' })
              : run('tag', { ...rest, kind, name, on })
          }
        />
      )}
    </>
  );
  return { ...actions, dialogs };
};

const FormBox: React.FC<{ title: string; onClose: () => void; children: React.ReactNode }> = ({
  title,
  onClose,
  children,
}) => (
  <Dialog
    isOpen
    title={title}
    onClose={onClose}
    aboveKeyboard
    boxClassName='sm:max-w-[480px] sm:h-fit!'
    contentClassName='px-5! pb-5'
  >
    {children}
  </Dialog>
);

const FIELD =
  'input input-sm eink-bordered border-base-300 bg-base-100 h-10 w-full rounded-lg border px-3 text-sm';

const RenameForm: React.FC<{
  row: Row;
  onClose: () => void;
  onDone: (name: string) => unknown;
}> = ({ row, onClose, onDone }) => {
  const _ = useTranslation();
  const dot = row.name.lastIndexOf('.');
  const extension = dot > 0 ? row.name.slice(dot) : '';
  const [name, setName] = useState(dot > 0 ? row.name.slice(0, dot) : row.name);
  const ready = name.trim() !== '' && name.trim() + extension !== row.name;
  return (
    <FormBox title={_('Rename file')} onClose={onClose}>
      <form
        className='flex flex-col gap-4'
        onSubmit={(event) => {
          event.preventDefault();
          if (!ready) return;
          onClose();
          void onDone(name.trim() + extension);
        }}
      >
        <p className='text-base-content/70 text-sm'>
          {_('This changes the name of the file on your disk')}
        </p>
        <label className='flex items-center gap-2'>
          <input
            autoFocus
            aria-label={_('New name')}
            value={name}
            onChange={(event) => setName(event.target.value)}
            className={FIELD}
          />
          <span className='text-base-content/70 text-sm'>{extension}</span>
        </label>
        <div className='flex justify-end gap-2'>
          <TextButton onClick={onClose}>{_('Cancel')}</TextButton>
          <TextButton type='submit' tone='main' disabled={!ready}>
            {_('Rename file')}
          </TextButton>
        </div>
      </form>
    </FormBox>
  );
};

/** One ZIP file with copies of the books and their groups, for another device. */
const BundleForm: React.FC<{
  count: number;
  onClose: () => void;
  onDone: (name: string) => unknown;
}> = ({ count, onClose, onDone }) => {
  const _ = useTranslation();
  const [name, setName] = useState('MyShelf books');
  return (
    <FormBox title={_('Put {{count}} files into one file', { count })} onClose={onClose}>
      <form
        className='flex flex-col gap-4'
        onSubmit={(event) => {
          event.preventDefault();
          if (!name.trim()) return;
          onClose();
          void onDone(name.trim());
        }}
      >
        <p className='text-base-content/70 text-sm'>
          {_(
            'This makes a ZIP file with copies of the books. It also holds their groups, tags, ratings, reviews and reading places. Copy it into a library folder of your other device, open it there and choose "Unpack all".',
          )}
        </p>
        <label className='flex items-center gap-2'>
          <input
            autoFocus
            aria-label={_('Name of the file')}
            value={name}
            onChange={(event) => setName(event.target.value)}
            className={FIELD}
          />
          <span className='text-base-content/70 text-sm'>.zip</span>
        </label>
        <div className='flex justify-end gap-2'>
          <TextButton onClick={onClose}>{_('Cancel')}</TextButton>
          <TextButton type='submit' tone='main' disabled={!name.trim()}>
            {_('Choose a folder')}
          </TextButton>
        </div>
      </form>
    </FormBox>
  );
};

/** A file moves only inside the folder that I added to the library, so its drive never changes. */
const MoveForm: React.FC<{
  count: number;
  files: number[];
  onClose: () => void;
  onDone: (folder: string) => unknown;
}> = ({ count, files, onClose, onDone }) => {
  const _ = useTranslation();
  const [folders, setFolders] = useState<string[] | null>(null);
  const [folder, setFolder] = useState('');
  const [problem, setProblem] = useState('');
  React.useEffect(() => {
    const load = async () => {
      const [rows, roots] = await Promise.all([
        ask<Row[]>('files', { files: files.slice(0, 500) }),
        ask<Root[]>('roots'),
      ]);
      const inside = (path: string) =>
        roots.filter((r) => path === r.path || path.startsWith(`${r.path}/`)).map((r) => r.id)[0];
      const all = new Set(rows.map((row) => inside(row.folder)));
      if (all.size !== 1 || all.has(undefined)) {
        setProblem(_('Choose files from one library folder at a time'));
        return;
      }
      setFolders(await ask<string[]>('folders', { root: [...all][0] }));
    };
    load().catch((error) => setProblem(errorText(error)));
  }, [files, _]);
  return (
    <FormBox title={_('Move {{count}} files', { count })} onClose={onClose}>
      <form
        className='flex flex-col gap-4'
        onSubmit={(event) => {
          event.preventDefault();
          onClose();
          void onDone(folder.trim());
        }}
      >
        <p className='text-base-content/70 text-sm'>
          {problem ||
            _(
              'Choose a folder inside the library folder, or type a new one. This moves the files on your disk.',
            )}
        </p>
        {folders && (
          <>
            <input
              autoFocus
              aria-label={_('Folder')}
              list='myshelf-folders'
              value={folder}
              placeholder={_('Top of the library folder')}
              onChange={(event) => setFolder(event.target.value)}
              className={FIELD}
            />
            <datalist id='myshelf-folders'>
              {folders.filter(Boolean).map((name) => (
                <option key={name} value={name} />
              ))}
            </datalist>
          </>
        )}
        <div className='flex justify-end gap-2'>
          <TextButton onClick={onClose}>{_('Cancel')}</TextButton>
          <TextButton type='submit' tone='main' disabled={!folders}>
            {_('Move files')}
          </TextButton>
        </div>
      </form>
    </FormBox>
  );
};

const TagForm: React.FC<{
  files: number[];
  onClose: () => void;
  onDone: (details: Record<string, unknown>) => unknown;
}> = ({ files, onClose, onDone }) => {
  const _ = useTranslation();
  const [kind, setKind] = useState<(typeof TAG_KINDS)[number]>('tag');
  const [names, setNames] = useState<[string, number][]>([]);
  const [name, setName] = useState('');
  const [value, setValue] = useState('');
  React.useEffect(() => {
    ask<[string, number][]>('names', { kind })
      .then(setNames)
      .catch((error) => toast('error', errorText(error)));
  }, [kind]);
  const labels = {
    tag: _('Tag'),
    collection: _('Collection'),
    group: _('My group'),
    column: _('My column'),
  };
  const isColumn = kind === 'column';
  // The library keeps a column as "Name: value".
  const columns = names.map(([n]) => n.split(': ') as [string, ...string[]]);
  const suggestions = isColumn ? [...new Set(columns.map(([n]) => n))] : names.map(([n]) => n);
  const values = columns.filter(([n]) => n === name.trim()).map(([, ...rest]) => rest.join(': '));
  const change = (on: boolean) => {
    if (!name.trim() || (on && isColumn && !value.trim())) return;
    onClose();
    void onDone({ files, kind, name: name.trim(), value: value.trim(), on });
  };
  return (
    <FormBox title={_('Tags, collections and groups')} onClose={onClose}>
      <form
        className='flex flex-col gap-4'
        onSubmit={(event) => {
          event.preventDefault();
          change(true);
        }}
      >
        <div role='radiogroup' aria-label={_('Kind')} className='flex flex-wrap gap-2'>
          {TAG_KINDS.map((k) => (
            <TextButton
              key={k}
              role='radio'
              aria-checked={kind === k}
              tone={kind === k ? 'main' : 'plain'}
              onClick={() => setKind(k)}
            >
              {labels[k]}
            </TextButton>
          ))}
        </div>
        <p className='text-base-content/70 text-sm'>
          {kind === 'group'
            ? _(
                'A book stands in one group. Use / for a group inside a group, like Novels/Fantasy.',
              )
            : isColumn
              ? _(
                  'A column of your own, like “Lent to” or “Genre”. You can group and filter by it.',
                )
              : _('A book can have as many as you like')}
        </p>
        <input
          autoFocus
          aria-label={isColumn ? _('Name of the column') : labels[kind]}
          placeholder={isColumn ? _('Name of the column') : undefined}
          list='myshelf-names'
          value={name}
          maxLength={isColumn ? 40 : 100}
          onChange={(event) => setName(event.target.value)}
          className={FIELD}
        />
        <datalist id='myshelf-names'>
          {suggestions.map((n) => (
            <option key={n} value={n} />
          ))}
        </datalist>
        {isColumn && (
          <>
            <input
              aria-label={_('Value')}
              placeholder={_('Value')}
              list='myshelf-values'
              value={value}
              maxLength={150}
              onChange={(event) => setValue(event.target.value)}
              className={FIELD}
            />
            <datalist id='myshelf-values'>
              {values.map((v) => (
                <option key={v} value={v} />
              ))}
            </datalist>
          </>
        )}
        <div className='flex justify-end gap-2'>
          <TextButton onClick={() => change(false)} disabled={!name.trim()}>
            {_('Take away')}
          </TextButton>
          <TextButton
            type='submit'
            tone='main'
            disabled={!name.trim() || (isColumn && !value.trim())}
          >
            {_('Add')}
          </TextButton>
        </div>
      </form>
    </FormBox>
  );
};
