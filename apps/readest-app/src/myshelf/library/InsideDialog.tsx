import React, { useState } from 'react';
import Dialog from '@/components/Dialog';
import { useTranslation } from '@/hooks/useTranslation';
import { toast, useLibraryActions } from './actions';
import { formatSize } from './labels';
import { TextButton } from './parts';
import { useAnswer } from './useAnswer';

interface Inside {
  number: number;
  name: string;
  folder: string;
  format: string;
  size: number;
}

/** The books in a ZIP file. The ZIP is only read; opened books are unpacked into the app's folder. */
export const InsideDialog: React.FC<{ file: number; onClose: () => void }> = ({
  file,
  onClose,
}) => {
  const _ = useTranslation();
  const { run, read } = useLibraryActions();
  const { data: books, error } = useAnswer<Inside[]>('inside', { file });
  const [busy, setBusy] = useState(false);
  const unpack = async (numbers: number[]): Promise<number[]> => {
    setBusy(true);
    const files = await run<number[]>('unpack', { file, numbers });
    setBusy(false);
    return files ?? [];
  };
  return (
    <Dialog
      isOpen
      title={_('Books in this ZIP file')}
      onClose={onClose}
      boxClassName='sm:max-w-[600px] sm:h-fit! sm:max-h-[85vh]'
      contentClassName='px-5! pb-5'
    >
      <p className='text-base-content/70 text-sm'>
        {_(
          'A book that you open here is unpacked into a folder of MyShelf and appears in the library. The ZIP file is not changed.',
        )}
      </p>
      {error && (
        <p role='alert' className='py-3 text-sm'>
          {_(error)}
        </p>
      )}
      <ul className='eink-bordered border-base-300 divide-base-200 my-3 divide-y rounded-lg border'>
        {(books ?? []).map((book) => (
          <li key={book.number}>
            <button
              type='button'
              disabled={busy}
              className='hover:bg-base-300/60 flex w-full items-center gap-3 px-3 py-2 text-start text-sm disabled:opacity-50'
              onClick={async () => {
                const files = await unpack([book.number]);
                if (files.length) await read(files);
              }}
            >
              <span className='min-w-0 flex-1'>
                <span className='block truncate font-medium' dir='auto'>
                  {book.name}
                </span>
                {book.folder && (
                  <span className='text-base-content/70 block truncate text-xs' dir='auto'>
                    {book.folder}
                  </span>
                )}
              </span>
              <span className='text-base-content/70 shrink-0 text-xs tabular-nums'>
                {formatSize(book.size)}
              </span>
            </button>
          </li>
        ))}
      </ul>
      {(books?.length ?? 0) > 1 && (
        <TextButton
          disabled={busy}
          onClick={async () => {
            const files = await unpack(books!.map((book) => book.number));
            if (!files.length) return;
            toast('success', _('{{count}} books unpacked', { count: files.length }));
            onClose();
          }}
        >
          {_('Unpack all')}
        </TextButton>
      )}
    </Dialog>
  );
};
