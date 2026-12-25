import React, { useEffect, useRef, useState } from 'react';
import Dialog from '@/components/Dialog';
import { useTranslation } from '@/hooks/useTranslation';
import { stubTranslation as stub } from '@/utils/misc';
import { useLibraryActions } from './actions';
import { ask, coverUrl, errorText, type Row } from './api';
import { formatCount, formatSize } from './labels';
import { chapterTarget, isPaged } from './openBook';
import { Confirm, type Question, TextButton } from './parts';
import { useLibraryScreen } from './store';
import { useAnswer } from './useAnswer';

interface TextStatus {
  on: boolean;
  done: number;
  total: number;
  size: number;
  /** Letters in all books. The index needs almost as many bytes. */
  expected: number;
}
interface Hit {
  title: string;
  place: string;
  before: string;
  found: string;
  after: string;
}
interface TextResults {
  books: { row: Row; parts: number; hits: Hit[] }[];
  stopped: boolean;
}

const WAYS: [string, string][] = [
  ['contains', stub('Contains')],
  ['words', stub('Whole words')],
  ['near', stub('Words near each other')],
  ['fuzzy', stub('With spelling mistakes')],
  ['pattern', stub('Pattern (regex)')],
];
/** Measured with the generated library: index size for each letter of text. */
const BYTES_PER_LETTER = 0.9;

/** Kept while the app runs, so that I can come back from a book to my results. */
let last: { query: string; how: string; results: TextResults | null } = {
  query: '',
  how: 'contains',
  results: null,
};

const Results: React.FC<{ results: TextResults }> = ({ results }) => {
  const _ = useTranslation();
  const actions = useLibraryActions();
  const folder = useLibraryScreen((s) => s.status?.folder ?? '');
  if (results.books.length === 0) {
    return <p className='text-base-content/70 py-6 text-sm'>{_('Nothing was found.')}</p>;
  }
  return (
    <>
      <p role='status' className='text-base-content/70 py-2 text-sm'>
        {_('{{count}} books', { count: results.books.length })}
        {results.stopped && ` · ${_('There may be more. Use more exact words.')}`}
      </p>
      <ul className='divide-base-200 divide-y'>
        {results.books.map(({ row, parts, hits }) => (
          <li key={row.file} className='flex gap-3 py-3' data-found={row.file}>
            {row.content !== null && (row.has_cover || row.own_cover > 0) ? (
              <img
                src={coverUrl(folder, row.content, true, row.own_cover)}
                alt=''
                loading='lazy'
                className='h-16 w-11 shrink-0 rounded-sm object-cover'
              />
            ) : (
              <span aria-hidden='true' className='bg-base-300 h-16 w-11 shrink-0 rounded-sm' />
            )}
            <div className='min-w-0 flex-1'>
              <h3 className='truncate text-sm font-semibold' dir='auto' title={row.name}>
                {row.title}
              </h3>
              <p className='text-base-content/70 truncate text-xs' dir='auto'>
                {[
                  row.author,
                  row.format.toUpperCase(),
                  isPaged(row.format)
                    ? _('on {{count}} pages', { count: parts })
                    : _('in {{count}} chapters', { count: parts }),
                ]
                  .filter(Boolean)
                  .join(' · ')}
              </p>
              <ul className='mt-1'>
                {hits.map((hit, i) => (
                  <li key={i}>
                    <button
                      type='button'
                      className='hover:bg-base-300/60 w-full rounded-md px-2 py-1.5 text-start text-sm'
                      onClick={() =>
                        void actions.read([row.file], chapterTarget(row.format, hit.place), [
                          hit.before,
                          hit.found,
                        ])
                      }
                    >
                      <span className='text-base-content/60 block truncate text-xs' dir='auto'>
                        {isPaged(row.format)
                          ? `${_('Page {{number}}', { number: hit.place })}${hit.title ? ` · ${hit.title}` : ''}`
                          : hit.title || _('Beginning')}
                      </span>
                      <span dir='auto' className='break-words'>
                        {hit.before}
                        <mark className='bg-base-content text-base-100 rounded-sm px-0.5'>
                          {hit.found}
                        </mark>
                        {hit.after}
                      </span>
                    </button>
                  </li>
                ))}
              </ul>
            </div>
          </li>
        ))}
      </ul>
    </>
  );
};

/** Searches the text of all books in the current list. The index is only made when I switch it on. */
export const TextSearchDialog: React.FC<{ onClose: () => void }> = ({ onClose }) => {
  const _ = useTranslation();
  const { run } = useLibraryActions();
  const view = useLibraryScreen((s) => s.view);
  const { data: status, error } = useAnswer<TextStatus>('text_status');
  const [query, setQuery] = useState(last.query);
  const [how, setHow] = useState(last.how);
  const [results, setResults] = useState(last.results);
  const [state, setState] = useState<'' | 'busy' | string>('');
  const [question, setQuestion] = useState<Question | null>(null);
  const turn = useRef(0);
  useEffect(() => {
    last = { query, how, results };
  }, [query, how, results]);

  const search = async () => {
    if (!query.trim()) return;
    const mine = ++turn.current;
    setState('busy');
    try {
      const found = await ask<TextResults>('text_search', { query, how, view });
      if (mine !== turn.current) return;
      setResults(found);
      setState('');
    } catch (problem) {
      if (mine === turn.current) setState(errorText(problem));
    }
  };

  return (
    <Dialog
      isOpen
      title={_('Search inside books')}
      onClose={onClose}
      boxClassName='sm:max-w-[760px] sm:h-[85vh]'
      contentClassName='px-5! pb-5'
    >
      {error && <p role='alert'>{error}</p>}
      {status && !status.on && (
        <div className='flex flex-col items-start gap-4 text-sm'>
          <p>
            {_(
              'MyShelf can keep the text of your EPUB and PDF books in an index, so that you can search all of them at once. The index stays on this device.',
            )}
          </p>
          <p>
            {_('{{count}} books with text. Expected size: about {{size}}.', {
              count: status.total,
              size: formatSize(status.expected * BYTES_PER_LETTER),
            })}
          </p>
          <TextButton tone='main' onClick={() => void run('text_switch', { on: true })}>
            {_('Make the index')}
          </TextButton>
        </div>
      )}
      {status?.on && (
        <>
          <form
            role='search'
            className='flex flex-wrap gap-2'
            onSubmit={(event) => {
              event.preventDefault();
              void search();
            }}
          >
            <input
              autoFocus
              type='search'
              value={query}
              aria-label={_('Words to look for')}
              placeholder={_('Words to look for')}
              onChange={(event) => setQuery(event.target.value)}
              className='input input-sm eink-bordered border-base-300 bg-base-100 h-9 min-w-48 flex-1 rounded-lg border px-2.5 text-sm'
            />
            <select
              value={how}
              aria-label={_('How to search')}
              onChange={(event) => setHow(event.target.value)}
              className='select select-sm eink-bordered border-base-300 bg-base-100 h-9 rounded-lg border text-sm'
            >
              {WAYS.map(([key, name]) => (
                <option key={key} value={key}>
                  {_(name)}
                </option>
              ))}
            </select>
            <TextButton type='submit' tone='main' disabled={!query.trim() || state === 'busy'}>
              {_('Search')}
            </TextButton>
          </form>
          <p className='text-base-content/70 mt-2 text-xs'>
            {status.done < status.total
              ? _('{{done}} of {{total}} books are in the index so far.', {
                  done: formatCount(status.done),
                  total: formatCount(status.total),
                })
              : _('Searches the books of the current list.')}{' '}
            <button
              type='button'
              className='underline underline-offset-2'
              onClick={() =>
                setQuestion({
                  title: _('Switch off the search inside books?'),
                  text: _('This deletes the index ({{size}}). Your books are not touched.', {
                    size: formatSize(status.size),
                  }),
                  action: _('Delete the index'),
                  run: async () => {
                    setResults(null);
                    await run('text_switch', { on: false });
                  },
                })
              }
            >
              {_('Switch off…')}
            </button>
          </p>
          {state === 'busy' ? (
            <div role='status' className='flex justify-center py-10'>
              <span className='loading loading-dots loading-md' />
              <span className='sr-only'>{_('Searching…')}</span>
            </div>
          ) : state ? (
            <p role='alert' className='py-6 text-sm'>
              {_(state)}
            </p>
          ) : (
            results && <Results results={results} />
          )}
        </>
      )}
      {question && <Confirm question={question} onClose={() => setQuestion(null)} />}
    </Dialog>
  );
};
