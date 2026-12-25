import React, { useEffect, useMemo, useState } from 'react';
import Dialog from '@/components/Dialog';
import { useEnv } from '@/context/EnvContext';
import { useTranslation } from '@/hooks/useTranslation';
import { useSettingsStore } from '@/store/settingsStore';
import { stubTranslation as stub } from '@/utils/misc';
import { toast, useLibraryActions } from './actions';
import { errorText } from './api';
import { formatDate } from './labels';
import {
  filterNotebook,
  loadNotebook,
  type NoteItem,
  type NoteKind,
  type NotedBook,
  toMarkdown,
} from './notebook';
import { TextButton } from './parts';
import { useLibraryScreen } from './store';

const KINDS: [NoteKind, string, string][] = [
  ['highlight', stub('Highlights'), stub('Highlight')],
  ['note', stub('Notes'), stub('Note')],
  ['bookmark', stub('Bookmarks'), stub('Bookmark')],
  ['review', stub('Reviews'), stub('Review')],
];
/** More than this makes the window slow. A search finds the others. */
const SHOWN = 500;

/** Kept while the app runs, so that I can come back from a book. */
let last: { search: string; kinds: NoteKind[] } = { search: '', kinds: [] };

const Item: React.FC<{ item: NoteItem; onOpen?: () => void }> = ({ item, onOpen }) => {
  const _ = useTranslation();
  const facts = [
    _(KINDS.find(([kind]) => kind === item.kind)![2]),
    item.page ? _('Page {{number}}', { number: item.page }) : '',
    item.changed ? formatDate(item.changed) : '',
  ];
  return (
    <button
      type='button'
      disabled={!onOpen}
      onClick={onOpen}
      className='enabled:hover:bg-base-300/60 w-full rounded-md px-2 py-1.5 text-start text-sm'
    >
      <span className='text-base-content/60 block text-xs'>
        {facts.filter(Boolean).join(' · ')}
      </span>
      {item.quote && (
        <span
          dir='auto'
          className='border-base-content/40 line-clamp-6 block whitespace-pre-line border-s-2 ps-2'
        >
          {item.quote}
        </span>
      )}
      {item.note && (
        <span dir='auto' className='block whitespace-pre-line font-medium'>
          {item.note}
        </span>
      )}
    </button>
  );
};

/** Quotes, notes, bookmarks and reviews of all books in one place. */
export const NotebookDialog: React.FC<{ onClose: () => void }> = ({ onClose }) => {
  const _ = useTranslation();
  const { envConfig } = useEnv();
  const actions = useLibraryActions();
  const setOpen = useLibraryScreen((s) => s.setOpen);
  const [books, setBooks] = useState<NotedBook[] | null>(null);
  const [problem, setProblem] = useState('');
  const [search, setSearch] = useState(last.search);
  const [kinds, setKinds] = useState(last.kinds);
  useEffect(() => {
    last = { search, kinds };
  }, [search, kinds]);
  useEffect(() => {
    let current = true;
    envConfig
      .getAppService()
      .then((service) => loadNotebook(service, useSettingsStore.getState().settings))
      .then((all) => current && setBooks(all))
      .catch((error) => current && setProblem(errorText(error)));
    return () => {
      current = false;
    };
  }, [envConfig]);

  const found = useMemo(
    () => filterNotebook(books ?? [], search, new Set(kinds)),
    [books, search, kinds],
  );
  const count = found.reduce((sum, book) => sum + book.items.length, 0);
  let left = SHOWN;

  const save = async () => {
    const words = Object.fromEntries(KINDS.map(([kind, , name]) => [kind, _(name)]));
    const text = toMarkdown(found, { ...words, page: _('Page') } as Parameters<
      typeof toMarkdown
    >[1]);
    try {
      const service = await envConfig.getAppService();
      const done = await service.saveFile('MyShelf notes.md', text, { mimeType: 'text/markdown' });
      if (done) toast('success', _('The notes are saved.'));
    } catch (error) {
      toast('error', errorText(error));
    }
  };

  return (
    <Dialog
      isOpen
      title={_('Notes of all books')}
      onClose={onClose}
      boxClassName='sm:max-w-[760px] sm:h-[85vh]'
      contentClassName='px-5! pb-5'
    >
      <div className='flex flex-wrap items-center gap-2'>
        <input
          autoFocus
          type='search'
          value={search}
          aria-label={_('Search notes')}
          placeholder={_('Search notes')}
          onChange={(event) => setSearch(event.target.value)}
          className='input input-sm eink-bordered border-base-300 bg-base-100 h-9 min-w-48 flex-1 rounded-lg border px-2.5 text-sm'
        />
        <TextButton disabled={!count} onClick={save}>
          {_('Save as Markdown…')}
        </TextButton>
      </div>
      <fieldset className='mt-2 flex flex-wrap gap-x-4'>
        <legend className='sr-only'>{_('Show')}</legend>
        {KINDS.map(([kind, name]) => (
          <label key={kind} className='flex items-center gap-2 py-1 text-sm'>
            <input
              type='checkbox'
              className='checkbox checkbox-sm'
              checked={!kinds.length || kinds.includes(kind)}
              onChange={() => {
                const all = KINDS.map(([k]) => k);
                const now = kinds.length ? kinds : all;
                const next = now.includes(kind) ? now.filter((k) => k !== kind) : [...now, kind];
                setKinds(next.length === all.length ? [] : next);
              }}
            />
            {_(name)}
          </label>
        ))}
      </fieldset>
      {problem && <p role='alert'>{problem}</p>}
      {!books && !problem && (
        <div role='status' className='flex justify-center py-10'>
          <span className='loading loading-dots loading-md' />
          <span className='sr-only'>{_('Loading...')}</span>
        </div>
      )}
      {books && (
        <p role='status' className='text-base-content/70 py-2 text-sm'>
          {count
            ? _('{{count}} entries in {{books}} books', { count, books: found.length })
            : books.length
              ? _('Nothing was found.')
              : _('What you highlight, note, bookmark or review appears here.')}
          {count > SHOWN && ` · ${_('Only the first {{count}} are shown.', { count: SHOWN })}`}
        </p>
      )}
      <ul className='divide-base-200 divide-y'>
        {found.map((book) => {
          const items = book.items.slice(0, Math.max(0, left));
          left -= items.length;
          const { row } = book;
          if (!items.length) return null;
          return (
            <li key={book.key} className='py-3'>
              <h3 className='truncate text-sm font-semibold' dir='auto'>
                {book.title}
                {book.author && (
                  <span className='text-base-content/70 font-normal'> · {book.author}</span>
                )}
              </h3>
              {!row && (
                <p className='text-base-content/70 text-xs'>
                  {_('The library does not have this book now.')}
                </p>
              )}
              <ul className='mt-1'>
                {items.map((item) => (
                  <li key={item.id}>
                    <Item
                      item={item}
                      onOpen={
                        !row
                          ? undefined
                          : item.kind === 'review'
                            ? () => setOpen({ what: 'details', file: row.file })
                            : () => void actions.read([row.file], item.place)
                      }
                    />
                  </li>
                ))}
              </ul>
            </li>
          );
        })}
      </ul>
    </Dialog>
  );
};
