import React, { useState } from 'react';
import { MdArrowDownward, MdArrowUpward } from 'react-icons/md';
import Dialog from '@/components/Dialog';
import SegmentedControl from '@/components/SegmentedControl';
import { useTranslation } from '@/hooks/useTranslation';
import { toast, useLibraryActions } from './actions';
import type { ActionResult, Row, Shelf } from './api';
import { factsText } from './labels';
import { Confirm, TextButton, type Question } from './parts';
import { useLibraryScreen } from './store';
import { useAnswer } from './useAnswer';

const FIELD =
  'input input-sm eink-bordered border-base-300 bg-base-100 h-9 min-w-0 flex-1 rounded-lg border px-2.5 text-sm';

const LIST = 'eink-bordered border-base-300 divide-base-200 my-3 divide-y rounded-lg border';

/** A shelf is a saved view: tab, search, filters, groups and order together. */
export const ShelvesDialog: React.FC<{ onClose: () => void }> = ({ onClose }) => {
  const _ = useTranslation();
  const { run } = useLibraryActions();
  const view = useLibraryScreen((s) => s.view);
  const showShelf = useLibraryScreen((s) => s.showShelf);
  const { data: shelves, error } = useAnswer<Shelf[]>('shelves');
  const [name, setName] = useState('');
  const [names, setNames] = useState<Record<number, string>>({});
  const [question, setQuestion] = useState<Question | null>(null);
  const list = shelves ?? [];
  const swap = (index: number, by: number) => {
    const ids = list.map((s) => s.id);
    const [id] = ids.splice(index, 1);
    ids.splice(index + by, 0, id!);
    void run('order_shelves', { ids });
  };
  return (
    <Dialog
      isOpen
      title={_('Shelves')}
      onClose={onClose}
      boxClassName='sm:max-w-[600px] sm:h-fit! sm:max-h-[85vh]'
      contentClassName='px-5! pb-5'
    >
      <p className='text-base-content/70 text-sm'>
        {_('A shelf keeps the search, filters, groups and order that you see now')}
      </p>
      <form
        className='mt-3 flex gap-2'
        onSubmit={(event) => {
          event.preventDefault();
          if (!name.trim()) return;
          setName('');
          void run('save_shelf', {
            id: null,
            name: name.trim(),
            view: { ...view, path: [] },
            hidden: false,
          });
        }}
      >
        <input
          aria-label={_('Name of the new shelf')}
          placeholder={_('Name of the new shelf')}
          maxLength={80}
          value={name}
          onChange={(event) => setName(event.target.value)}
          className={FIELD}
        />
        <TextButton type='submit' tone='main' disabled={!name.trim()}>
          {_('Save this view')}
        </TextButton>
      </form>
      {error && <p className='mt-3 text-sm'>{error}</p>}
      {list.length > 0 && (
        <ul className={LIST}>
          {list.map((shelf, index) => {
            const text = names[shelf.id] ?? shelf.name;
            return (
              <li key={shelf.id} className='flex flex-wrap items-center gap-1.5 p-2'>
                <input
                  aria-label={_('Name')}
                  value={text}
                  maxLength={80}
                  onChange={(event) => setNames({ ...names, [shelf.id]: event.target.value })}
                  className={FIELD}
                />
                {text.trim() && text !== shelf.name && (
                  <TextButton
                    tone='main'
                    onClick={() => void run('save_shelf', { ...shelf, name: text.trim() })}
                  >
                    {_('Save')}
                  </TextButton>
                )}
                <TextButton
                  onClick={() => {
                    showShelf(shelf.view);
                    onClose();
                  }}
                >
                  {_('Show')}
                </TextButton>
                <TextButton
                  aria-label={_('Move up')}
                  title={_('Move up')}
                  className='px-2!'
                  disabled={index === 0}
                  onClick={() => swap(index, -1)}
                >
                  <MdArrowUpward size={16} />
                </TextButton>
                <TextButton
                  aria-label={_('Move down')}
                  title={_('Move down')}
                  className='px-2!'
                  disabled={index === list.length - 1}
                  onClick={() => swap(index, 1)}
                >
                  <MdArrowDownward size={16} />
                </TextButton>
                <TextButton
                  onClick={() => void run('save_shelf', { ...shelf, hidden: !shelf.hidden })}
                >
                  {shelf.hidden ? _('Show in the bar') : _('Hide from the bar')}
                </TextButton>
                <TextButton
                  onClick={() =>
                    setQuestion({
                      title: _('Delete this shelf?'),
                      text: _('Only the shelf “{{name}}” goes away. The books stay.', {
                        name: shelf.name,
                      }),
                      action: _('Delete shelf'),
                      run: async () => {
                        await run('delete_shelf', { id: shelf.id });
                      },
                    })
                  }
                >
                  {_('Delete')}
                </TextButton>
              </li>
            );
          })}
        </ul>
      )}
      <Confirm question={question} onClose={() => setQuestion(null)} />
    </Dialog>
  );
};

/** Files that I took out of the list. They are still on the disk. */
export const RemovedDialog: React.FC<{ onClose: () => void }> = ({ onClose }) => {
  const _ = useTranslation();
  const { run } = useLibraryActions();
  const { data: rows, error } = useAnswer<Row[]>('removed');
  const back = async (files: number[]) => {
    const result = await run<ActionResult>('put_back', { files });
    if (result)
      toast('success', _('{{count}} files are in the list again', { count: result.done }));
  };
  return (
    <Dialog
      isOpen
      title={_('Files removed from the list')}
      onClose={onClose}
      boxClassName='sm:max-w-[600px] sm:h-[70vh]'
      contentClassName='px-5! pb-5'
    >
      {error && <p className='text-sm'>{error}</p>}
      {rows?.length === 0 && (
        <p className='text-base-content/70 py-8 text-center text-sm'>{_('Nothing was removed')}</p>
      )}
      {(rows?.length ?? 0) > 1 && (
        <TextButton onClick={() => void back(rows!.map((r) => r.file))}>
          {_('Put all back')}
        </TextButton>
      )}
      {(rows?.length ?? 0) > 0 && (
        <ul className={LIST}>
          {rows!.map((row) => (
            <li key={row.file} className='flex items-center gap-3 p-2.5 text-sm'>
              <span className='min-w-0 flex-1'>
                <span className='block truncate font-medium'>{row.title}</span>
                <span className='text-base-content/70 block truncate text-xs'>
                  {row.folder}/{row.name}
                </span>
                <span className='text-base-content/70 block text-xs'>{factsText(_, row)}</span>
              </span>
              <TextButton onClick={() => void back([row.file])}>{_('Put back')}</TextButton>
            </li>
          ))}
        </ul>
      )}
    </Dialog>
  );
};

type NameKind = 'author' | 'tag' | 'collection' | 'group';

/** Joins two spellings of an author, and renames tags, collections and groups. */
export const NamesDialog: React.FC<{ onClose: () => void }> = ({ onClose }) => {
  const _ = useTranslation();
  const [kind, setKind] = useState<NameKind>('author');
  return (
    <Dialog
      isOpen
      title={_('Authors, tags and groups')}
      onClose={onClose}
      boxClassName='sm:max-w-[600px] sm:h-[80vh]'
      contentClassName='px-5! pb-5'
    >
      <SegmentedControl<NameKind>
        ariaLabel={_('Kind')}
        value={kind}
        onChange={setKind}
        options={[
          { value: 'author', label: _('Authors') },
          { value: 'tag', label: _('Tags') },
          { value: 'collection', label: _('Collections') },
          { value: 'group', label: _('My groups') },
        ]}
      />
      <NameList key={kind} kind={kind} />
    </Dialog>
  );
};

const NameList: React.FC<{ kind: NameKind }> = ({ kind }) => {
  const _ = useTranslation();
  const { run } = useLibraryActions();
  const { data, error } = useAnswer<[string, number][]>(
    kind === 'author' ? 'authors' : 'names',
    kind === 'author' ? {} : { kind },
  );
  const [find, setFind] = useState('');
  const [from, setFrom] = useState<string | null>(null);
  const [to, setTo] = useState('');
  const word = find.trim().toLocaleLowerCase();
  const all = (data ?? []).filter(([name]) => !word || name.toLocaleLowerCase().includes(word));
  const shown = all.slice(0, 200);
  const save = () => {
    const name = to.trim();
    if (!from || !name || name === from) return;
    setFrom(null);
    if (kind === 'author') void run('merge_authors', { from, to: name });
    else void run('rename_tag', { kind, from, to: name });
  };
  return (
    <>
      <p className='text-base-content/70 mt-3 text-sm'>
        {kind === 'author'
          ? _('Give two spellings of an author the same name to see their books together')
          : _('A name that exists already joins the two')}
      </p>
      <input
        type='search'
        aria-label={_('Find a name')}
        placeholder={_('Find a name')}
        value={find}
        onChange={(event) => setFind(event.target.value)}
        className={`${FIELD} mt-2 w-full`}
      />
      {error && <p className='mt-2 text-sm'>{error}</p>}
      {data?.length === 0 && (
        <p className='text-base-content/70 py-8 text-center text-sm'>{_('Nothing here yet')}</p>
      )}
      {shown.length > 0 && (
        <ul className={LIST}>
          {shown.map(([name, count]) => (
            <li key={name} className='flex min-h-11 items-center gap-2 px-3 py-1.5 text-sm'>
              {from === name ? (
                <form
                  className='flex flex-1 gap-2'
                  onSubmit={(event) => {
                    event.preventDefault();
                    save();
                  }}
                >
                  <input
                    autoFocus
                    aria-label={_('New name')}
                    list='myshelf-all-names'
                    value={to}
                    onChange={(event) => setTo(event.target.value)}
                    className={FIELD}
                  />
                  <TextButton onClick={() => setFrom(null)}>{_('Cancel')}</TextButton>
                  <TextButton type='submit' tone='main' disabled={!to.trim() || to === name}>
                    {_('Save')}
                  </TextButton>
                </form>
              ) : (
                <>
                  <span className='min-w-0 flex-1 truncate'>{name}</span>
                  <span className='text-base-content/70 text-xs'>{count}</span>
                  <TextButton
                    onClick={() => {
                      setFrom(name);
                      setTo(name);
                    }}
                  >
                    {_('Rename or join')}
                  </TextButton>
                </>
              )}
            </li>
          ))}
        </ul>
      )}
      {all.length > shown.length && (
        <p className='text-base-content/70 text-xs'>
          {_('{{count}} more names. Search to find them.', { count: all.length - shown.length })}
        </p>
      )}
      <datalist id='myshelf-all-names'>
        {(data ?? []).slice(0, 2000).map(([name]) => (
          <option key={name} value={name} />
        ))}
      </datalist>
    </>
  );
};
