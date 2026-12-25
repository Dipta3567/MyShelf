import React, { useRef, useState } from 'react';
import { MdLockOutline } from 'react-icons/md';
import Dialog from '@/components/Dialog';
import PinInput from '@/components/PinInput';
import { useTranslation } from '@/hooks/useTranslation';
import { PIN_LENGTH, verifyPin } from '@/libs/crypto/applock';
import { useSettingsStore } from '@/store/settingsStore';
import { useLibraryActions } from './actions';
import { EMPTY_VIEW, type Page, type Row, type View } from './api';
import { Cover, TextButton } from './parts';
import { useLibraryScreen } from './store';
import { useAnswer } from './useAnswer';

/** Books get into kids mode by being in the collection with this name. */
export const KIDS_COLLECTION = 'Kids';

export const kidsView = (): View => ({
  ...EMPTY_VIEW,
  hide_deleted: true,
  rules: [{ field: 'collection', op: 'is', value: KIDS_COLLECTION }],
});

const newSum = () => {
  const a = 6 + Math.floor(Math.random() * 4);
  const b = 12 + Math.floor(Math.random() * 8);
  return { a, b, answer: String(a * b) };
};

/** Asks for the PIN of the app lock, or for a sum that a small child cannot do. */
const LeaveDialog: React.FC<{ onClose: () => void; onLeave: () => void }> = ({
  onClose,
  onLeave,
}) => {
  const _ = useTranslation();
  const { pinCodeEnabled, pinCodeHash, pinCodeSalt } = useSettingsStore((s) => s.settings);
  const usePin = !!(pinCodeEnabled && pinCodeHash && pinCodeSalt);
  const [sum, setSum] = useState(newSum);
  const [typed, setTyped] = useState('');
  const [wrong, setWrong] = useState(false);
  const checking = useRef(false);
  const check = async (value: string) => {
    if (checking.current) return;
    checking.current = true;
    const good = usePin
      ? await verifyPin(value, pinCodeSalt!, pinCodeHash!)
      : value.trim() === sum.answer;
    checking.current = false;
    if (good) return onLeave();
    setTyped('');
    setWrong(true);
    setSum(newSum());
  };
  return (
    <Dialog
      isOpen
      title={_('Leave kids mode')}
      onClose={onClose}
      aboveKeyboard
      boxClassName='sm:max-w-[400px] sm:h-fit!'
      contentClassName='px-5! pb-5'
    >
      {usePin ? (
        <PinInput
          value={typed}
          autoFocus
          shake={wrong}
          ariaLabel={_('PIN')}
          onChange={(next) => {
            setTyped(next);
            setWrong(false);
            if (next.length === PIN_LENGTH) void check(next);
          }}
        />
      ) : (
        <form
          onSubmit={(event) => {
            event.preventDefault();
            void check(typed);
          }}
        >
          <label className='block text-sm'>
            <span>{_('For grown-ups: how much is {{a}} × {{b}}?', { a: sum.a, b: sum.b })}</span>
            <input
              value={typed}
              inputMode='numeric'
              autoComplete='off'
              onChange={(event) => {
                setTyped(event.target.value);
                setWrong(false);
              }}
              className='input input-sm eink-bordered border-base-300 bg-base-100 mt-2 h-10 w-full rounded-lg border px-3 text-sm'
            />
          </label>
          <div className='mt-3 flex justify-end'>
            <TextButton type='submit' tone='main' disabled={!typed.trim()}>
              {_('Leave')}
            </TextButton>
          </div>
        </form>
      )}
      {wrong && (
        <p role='alert' className='mt-2 text-sm'>
          {_('That is not right. Try again.')}
        </p>
      )}
    </Dialog>
  );
};

/** Large covers of the chosen books, and nothing else: no menus, no settings, no files. */
export const KidsScreen: React.FC = () => {
  const _ = useTranslation();
  const { read } = useLibraryActions();
  const setKids = useLibraryScreen((s) => s.setKids);
  const [leaving, setLeaving] = useState(false);
  const { data } = useAnswer<Page<Row>>('rows', { view: kidsView(), offset: 0, limit: 500 });
  const rows = data?.rows;
  return (
    <div
      className='library-page full-height bg-base-200 text-base-content flex w-full select-none flex-col'
      style={{ paddingTop: 'env(safe-area-inset-top)' }}
    >
      <header className='flex shrink-0 items-center gap-3 px-6 py-4'>
        <h1 className='min-w-0 flex-1 text-2xl font-bold'>{_('My Books')}</h1>
        <button
          type='button'
          aria-label={_('Leave kids mode')}
          title={_('Leave kids mode')}
          className='btn btn-ghost btn-circle'
          onClick={() => setLeaving(true)}
        >
          <MdLockOutline size={24} />
        </button>
      </header>
      <main className='min-h-0 flex-1 overflow-y-auto px-6 pb-8'>
        <ul className='grid grid-cols-[repeat(auto-fill,minmax(160px,1fr))] gap-6'>
          {(rows ?? []).map((row) => (
            <li key={row.file}>
              <button
                type='button'
                disabled={row.state !== 'present' && row.identical < 2}
                className='block w-full text-center disabled:opacity-50'
                onClick={() => void read([row.file])}
              >
                <span className='eink-bordered block aspect-[2/3] w-full overflow-hidden rounded-xl shadow-md'>
                  <Cover row={row} small={false} />
                </span>
                <span className='mt-2 line-clamp-2 block text-base font-semibold' dir='auto'>
                  {row.title}
                </span>
              </button>
            </li>
          ))}
        </ul>
        {rows?.length === 0 && (
          <p className='py-12 text-center text-lg'>{_('There are no books here yet.')}</p>
        )}
      </main>
      {leaving && (
        <LeaveDialog onClose={() => setLeaving(false)} onLeave={() => void setKids(false)} />
      )}
    </div>
  );
};
