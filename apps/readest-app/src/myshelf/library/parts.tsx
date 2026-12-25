import clsx from 'clsx';
import React, { useState } from 'react';
import Dialog from '@/components/Dialog';
import { useTranslation } from '@/hooks/useTranslation';
import { coverUrl, type Row } from './api';
import { healthText, stateText } from './labels';
import { useLibraryScreen } from './store';

const COVER_COLOURS = ['#355c7d', '#6c5b7b', '#8a5a44', '#4a7c59', '#7d5a50', '#3f6c7a', '#7a4b5e'];

/** The book's cover, or a coloured panel with its title. */
export const Cover: React.FC<{
  row: Pick<Row, 'content' | 'has_cover' | 'own_cover' | 'title' | 'author' | 'format' | 'state'>;
  small?: boolean;
  className?: string;
}> = ({ row, small = true, className }) => {
  const folder = useLibraryScreen((s) => s.status?.folder);
  const [failed, setFailed] = useState('');
  const mine = `${row.content}-${row.own_cover}`;
  const dim = row.state !== 'present' && 'opacity-45 grayscale';
  const whole = useLibraryScreen((s) => s.look.includes('whole'));
  const hide = useLibraryScreen((s) => s.look.includes('hide') && !s.kids);
  if (hide)
    return <div aria-hidden='true' className={clsx('bg-base-300 h-full w-full', className)} />;
  if ((row.has_cover || row.own_cover > 0) && row.content !== null && folder && failed !== mine) {
    return (
      <img
        src={coverUrl(folder, row.content, small, row.own_cover)}
        alt=''
        loading='lazy'
        decoding='async'
        draggable={false}
        onError={() => setFailed(mine)}
        className={clsx(
          'bg-base-300 h-full w-full',
          whole ? 'object-contain' : 'object-cover',
          dim,
          className,
        )}
      />
    );
  }
  const colour = COVER_COLOURS[(row.title.length * 7 + row.author.length) % COVER_COLOURS.length];
  return (
    <div
      aria-hidden='true'
      style={{ backgroundColor: colour }}
      className={clsx(
        'flex h-full w-full flex-col justify-between overflow-hidden p-[8%] text-white',
        dim,
        className,
      )}
    >
      <span className='line-clamp-5 text-[0.7em] font-semibold leading-snug'>{row.title}</span>
      <span className='truncate text-[0.6em] opacity-80'>{row.author || row.format}</span>
    </div>
  );
};

export const Badge: React.FC<{
  children: React.ReactNode;
  strong?: boolean;
  title?: string;
  onClick?: () => void;
}> = ({ children, strong, title, onClick }) => {
  const style = clsx(
    'eink-bordered inline-flex shrink-0 items-center rounded-full px-1.5 py-px text-[0.7rem] font-medium leading-4',
    strong ? 'bg-base-content text-base-100' : 'bg-base-300/80 text-base-content/80',
  );
  if (!onClick) {
    return (
      <span className={style} title={title}>
        {children}
      </span>
    );
  }
  return (
    <button
      type='button'
      className={clsx(style, 'hover:bg-base-300 transition-colors duration-150')}
      title={title}
      onClick={(event) => {
        event.stopPropagation();
        onClick();
      }}
    >
      {children}
    </button>
  );
};

/** What I should know about a file before I open it. */
export const RowBadges: React.FC<{ row: Row; format?: boolean }> = ({ row, format = true }) => {
  const _ = useTranslation();
  const setOpen = useLibraryScreen((s) => s.setOpen);
  const state = stateText(_, row);
  const health = healthText(_, row);
  return (
    <>
      {format && <Badge>{row.format.toUpperCase()}</Badge>}
      {row.badge === 'new' && <Badge strong>{_('New')}</Badge>}
      {row.badge === 'updated' && <Badge strong>{_('Updated')}</Badge>}
      {state && <Badge strong>{state}</Badge>}
      {health && row.health !== 'waiting' && (
        <Badge strong title={row.problem}>
          {health}
        </Badge>
      )}
      {row.identical > 1 && (
        <Badge title={_('Another file has exactly the same content')}>{_('Identical')}</Badge>
      )}
      {row.copies > 1 && row.work !== null && (
        <Badge
          title={_('Show all copies of this book')}
          onClick={() => setOpen({ what: 'versions', work: row.work! })}
        >
          {_('{{count}} copies', { count: row.copies })}
        </Badge>
      )}
      {row.possible > 0 && (
        <Badge
          title={_('Look at books that may be the same')}
          onClick={() => setOpen({ what: 'details', file: row.file })}
        >
          {_('Possible match')}
        </Badge>
      )}
      {row.quality === 'good' && <Badge>{_('Good translation')}</Badge>}
      {row.quality === 'bad' && <Badge>{_('Bad translation')}</Badge>}
    </>
  );
};

export const ProgressLine: React.FC<{ value: number; className?: string }> = ({
  value,
  className,
}) =>
  value > 0 ? (
    <div
      role='progressbar'
      aria-valuenow={Math.round(value * 100)}
      aria-valuemin={0}
      aria-valuemax={100}
      className={clsx(
        'bg-base-300 eink-bordered h-1 w-full overflow-hidden rounded-full',
        className,
      )}
    >
      <div
        className='bg-base-content/70 h-full'
        style={{ width: `${Math.min(100, value * 100)}%` }}
      />
    </div>
  ) : null;

export const TextButton: React.FC<
  React.ButtonHTMLAttributes<HTMLButtonElement> & { tone?: 'plain' | 'main' | 'danger' }
> = ({ tone = 'plain', className, ...rest }) => (
  <button
    type='button'
    {...rest}
    className={clsx(
      'btn btn-sm eink-bordered h-9 min-h-9 rounded-lg px-3 font-medium',
      tone === 'main' && 'btn-contrast',
      tone === 'danger' && 'btn-error',
      tone === 'plain' && 'btn-ghost border-base-300 bg-base-100 border',
      className,
    )}
  />
);

export interface Question {
  title: string;
  text: React.ReactNode;
  /** The exact action, for example "Move to Recycle Bin". */
  action: string;
  danger?: boolean;
  run: () => void | Promise<void>;
}

/** Nothing happens to a file without this question. The safe answer has the focus. */
export const Confirm: React.FC<{ question: Question | null; onClose: () => void }> = ({
  question,
  onClose,
}) => {
  const _ = useTranslation();
  if (!question) return null;
  return (
    <Dialog
      isOpen
      title={question.title}
      onClose={onClose}
      boxClassName='sm:max-w-[460px] sm:h-fit!'
      contentClassName='px-5! pb-5'
    >
      <div className='flex flex-col gap-5'>
        <div className='text-sm leading-relaxed'>{question.text}</div>
        <div className='flex justify-end gap-2'>
          <TextButton autoFocus onClick={onClose}>
            {_('Cancel')}
          </TextButton>
          <TextButton
            tone={question.danger ? 'danger' : 'main'}
            onClick={() => {
              onClose();
              void question.run();
            }}
          >
            {question.action}
          </TextButton>
        </div>
      </div>
    </Dialog>
  );
};
