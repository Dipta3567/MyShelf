import { useEffect, useState } from 'react';
import Dialog from '@/components/Dialog';
import { useEnv } from '@/context/EnvContext';
import { saveViewSettings } from '@/helpers/settings';
import { useTranslation } from '@/hooks/useTranslation';
import { useReaderStore } from '@/store/readerStore';
import { create } from 'zustand';
import { TextButton } from '../library/parts';
import { MOST_MARGIN, NO_CUT, type PageCut } from './layout';
import { usePdfPassword } from './password';

const useCutDialog = create<{ bookKey: string | null }>(() => ({ bookKey: null }));
export const openCutDialog = (bookKey: string) => useCutDialog.setState({ bookKey });

const PasswordDialog: React.FC = () => {
  const _ = useTranslation();
  const question = usePdfPassword((state) => state.question);
  const [password, setPassword] = useState('');
  useEffect(() => setPassword(''), [question]);
  if (!question) return null;
  const cancel = () => question.answer(null);
  return (
    <Dialog
      isOpen
      title={_('This PDF has a password')}
      onClose={cancel}
      boxClassName='sm:max-w-[440px] sm:h-fit!'
      contentClassName='px-5! pb-5'
    >
      <form
        className='flex flex-col gap-4'
        onSubmit={(event) => {
          event.preventDefault();
          if (password) question.answer(password);
        }}
      >
        <p className='break-words text-sm' dir='auto'>
          {question.name}
        </p>
        <label className='flex flex-col gap-1 text-sm'>
          {_('Password')}
          <input
            autoFocus
            type='password'
            autoComplete='off'
            className='input input-bordered eink-bordered h-10 w-full'
            value={password}
            onChange={(event) => setPassword(event.target.value)}
          />
        </label>
        {question.wrong && (
          <p role='alert' className='text-error text-sm'>
            {_('That password is not right. Try again.')}
          </p>
        )}
        <p className='text-base-content/70 text-xs'>
          {_('MyShelf keeps it only until you close the app, and never writes it down.')}
        </p>
        <div className='flex justify-end gap-2'>
          <TextButton onClick={cancel}>{_('Cancel')}</TextButton>
          <TextButton type='submit' tone='main' disabled={!password}>
            {_('Open')}
          </TextButton>
        </div>
      </form>
    </Dialog>
  );
};

const SIDES = ['top', 'bottom', 'left', 'right'] as const;

const CutForm: React.FC<{ bookKey: string; onClose: () => void }> = ({ bookKey, onClose }) => {
  const _ = useTranslation();
  const { envConfig } = useEnv();
  const { getViewSettings, recreateViewer } = useReaderStore();
  const [cut, setCut] = useState<PageCut>(getViewSettings(bookKey)?.pdfCut ?? NO_CUT);
  const names = { top: _('Top'), bottom: _('Bottom'), left: _('Left'), right: _('Right') };
  const ways = [
    ['off', _('Show the whole page')],
    ['auto', _('Cut empty margins automatically')],
    ['own', _('Cut my own margins')],
  ] as const;

  const save = async () => {
    onClose();
    await saveViewSettings(envConfig, bookKey, 'pdfCut', cut, true, false);
    recreateViewer(envConfig, bookKey);
  };

  return (
    <div className='flex flex-col gap-5 text-sm'>
      <fieldset className='flex flex-col gap-1'>
        <legend className='sr-only'>{_('Margins')}</legend>
        {ways.map(([way, label]) => (
          <label key={way} className='flex min-h-10 cursor-pointer items-center gap-3'>
            <input
              type='radio'
              name='pdf-crop'
              className='radio radio-sm'
              checked={cut.crop === way}
              onChange={() => setCut({ ...cut, crop: way })}
            />
            {label}
          </label>
        ))}
      </fieldset>
      {cut.crop === 'own' && (
        <div className='grid grid-cols-2 gap-3'>
          {SIDES.map((side) => (
            <label key={side} className='flex flex-col gap-1'>
              {names[side]} (%)
              <input
                type='number'
                min={0}
                max={MOST_MARGIN}
                step={1}
                className='input input-bordered eink-bordered h-10'
                value={cut.margins[side]}
                onChange={(event) => {
                  const value = Math.min(MOST_MARGIN, Math.max(0, Number(event.target.value) || 0));
                  setCut({ ...cut, margins: { ...cut.margins, [side]: value } });
                }}
              />
            </label>
          ))}
        </div>
      )}
      <label className='flex min-h-10 cursor-pointer items-center gap-3'>
        <input
          type='checkbox'
          className='checkbox checkbox-sm'
          checked={cut.split}
          onChange={() => setCut({ ...cut, split: !cut.split })}
        />
        {_('Show each half of a wide page as its own page')}
      </label>
      <p className='text-base-content/70 text-xs'>
        {_('This changes only how the pages are shown, not the file.')}
      </p>
      <div className='flex justify-end gap-2'>
        <TextButton onClick={onClose}>{_('Cancel')}</TextButton>
        <TextButton tone='main' onClick={() => void save()}>
          {_('Apply')}
        </TextButton>
      </div>
    </div>
  );
};

const CutDialog: React.FC = () => {
  const _ = useTranslation();
  const bookKey = useCutDialog((state) => state.bookKey);
  if (!bookKey) return null;
  const close = () => useCutDialog.setState({ bookKey: null });
  return (
    <Dialog
      isOpen
      title={_('Margins and double pages')}
      onClose={close}
      boxClassName='sm:max-w-[460px] sm:h-fit!'
      contentClassName='px-5! pb-5'
    >
      <CutForm bookKey={bookKey} onClose={close} />
    </Dialog>
  );
};

/** The questions and choices that belong to PDF files. Shown in the reader window. */
export const PdfDialogs: React.FC = () => (
  <>
    <PasswordDialog />
    <CutDialog />
  </>
);
