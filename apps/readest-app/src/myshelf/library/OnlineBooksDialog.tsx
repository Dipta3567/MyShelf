import React from 'react';
import type { Book } from '@/types/book';
import Dialog from '@/components/Dialog';
import { useEnv } from '@/context/EnvContext';
import { useAppRouter } from '@/hooks/useAppRouter';
import { useTranslation } from '@/hooks/useTranslation';
import { isFeedBook } from '@/services/rss/feedBookUrl';
import { useLibraryStore } from '@/store/libraryStore';
import { isAbsEbook, isAudiobook } from '@/utils/audiobook';
import { markBookDeleted } from '@/utils/book';
import { navigateToReader } from '@/utils/nav';
import { TextButton } from './parts';

/** Feeds and streamed books have no file, so they are not in the list of files. */
export const isOnlineBook = (book: Book): boolean =>
  !book.deletedAt && (isFeedBook(book) || isAudiobook(book) || isAbsEbook(book));

export const OnlineBooksDialog: React.FC<{ onAddFeed: () => void; onClose: () => void }> = ({
  onAddFeed,
  onClose,
}) => {
  const _ = useTranslation();
  const router = useAppRouter();
  const { envConfig } = useEnv();
  const books = useLibraryStore((s) => s.library).filter(isOnlineBook);
  return (
    <Dialog
      isOpen
      title={_('Feeds and online books')}
      onClose={onClose}
      boxClassName='sm:max-w-[560px] sm:h-fit! sm:max-h-[80vh]'
      contentClassName='px-5! pb-5'
    >
      <p className='text-base-content/70 text-sm'>{_('These need an internet connection')}</p>
      {books.length > 0 && (
        <ul className='eink-bordered border-base-300 divide-base-200 my-3 divide-y rounded-lg border'>
          {books.map((book) => (
            <li key={book.hash} className='flex items-center gap-2 p-2.5 text-sm'>
              <span className='min-w-0 flex-1 truncate'>{book.title}</span>
              <TextButton
                onClick={() =>
                  isAudiobook(book)
                    ? router.push(`/player?id=${book.hash}`)
                    : navigateToReader(router, [book.hash])
                }
              >
                {_('Open')}
              </TextButton>
              <TextButton
                onClick={() => {
                  const gone = { ...book };
                  markBookDeleted(gone, Date.now(), false);
                  void useLibraryStore.getState().updateBook(envConfig, gone);
                }}
              >
                {_('Remove')}
              </TextButton>
            </li>
          ))}
        </ul>
      )}
      <TextButton className='mt-2' onClick={onAddFeed}>
        {_('Add a feed')}
      </TextButton>
    </Dialog>
  );
};
