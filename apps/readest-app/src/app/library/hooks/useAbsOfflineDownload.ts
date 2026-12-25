import { useCallback } from 'react';
import { useAuth } from '@/context/AuthContext';
import { useAppRouter } from '@/hooks/useAppRouter';
import { transferManager } from '@/services/transferManager';
import { isAbsOfflineAllowed } from '@/utils/access';
import { navigateToLogin, navigateToProfile } from '@/utils/nav';
import type { Book } from '@/types/book';

/**
 * "Download for Offline" on an Audiobookshelf book (#6256), a premium feature:
 * entitled users queue the download, everyone else is routed to the upgrade
 * page (or sign-in). Mirrors the offline TTS-audio gate in TTSPlayerSheet.
 */
export const useAbsOfflineDownload = () => {
  const router = useAppRouter();
  const { user } = useAuth();
  const entitled = isAbsOfflineAllowed();
  const offlinePremiumLabel = undefined;

  const handleBooksOfflineDownload = useCallback(
    (books: Book[]) => {
      if (entitled) {
        for (const book of books) transferManager.queueAbsOfflineDownload(book, 1);
      } else if (user) {
        navigateToProfile(router);
      } else {
        navigateToLogin(router);
      }
    },
    [entitled, user, router],
  );
  const handleBookOfflineDownload = useCallback(
    (book: Book) => handleBooksOfflineDownload([book]),
    [handleBooksOfflineDownload],
  );

  return { handleBookOfflineDownload, handleBooksOfflineDownload, offlinePremiumLabel };
};
