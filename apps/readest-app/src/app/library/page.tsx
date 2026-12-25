'use client';

import { Suspense } from 'react';
import { LibraryScreen } from '@/myshelf/library/LibraryScreen';

/**
 * MyShelf has its own library screen. Readest's shelf (Bookshelf.tsx and the
 * files around it) is still in this folder, but nothing opens it any more.
 */
const LibraryPage = () => (
  <Suspense fallback={<div className='full-height bg-base-200' />}>
    <LibraryScreen />
  </Suspense>
);

export default LibraryPage;
