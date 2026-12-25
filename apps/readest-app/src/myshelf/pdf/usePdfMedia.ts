import { copyFile } from '@tauri-apps/plugin-fs';
import { save as saveDialog } from '@tauri-apps/plugin-dialog';
import { useCallback, useRef } from 'react';
import type { BookDoc } from '@/libs/document';
import { isTauriAppPlatform } from '@/services/environment';
import type { TranslationFunc } from '@/hooks/useTranslation';
import { useBookDataStore } from '@/store/bookDataStore';
import { eventDispatcher } from '@/utils/event';
import { refreshPath } from '../library/openBook';
import { addPlayers, type ListedMedium, listMedia, placeOnPage, takeMedium } from './media';
import { passwordOf, pdfExtras } from './openPdf';

const saveCopy = async (_: TranslationFunc, path: string, name: string) => {
  try {
    const target = await saveDialog({ defaultPath: name });
    if (!target) return;
    await copyFile(path, target);
    eventDispatcher.dispatch('toast', { type: 'success', message: _('Saved') });
  } catch (error) {
    eventDispatcher.dispatch('toast', { type: 'error', message: String(error) });
  }
};

/** Shows the video and sound of each PDF page as it is loaded. */
export const usePdfMedia = (bookKey: string, bookDoc: BookDoc, _: TranslationFunc) => {
  const found = useRef<Promise<{ path: string; password: string; media: ListedMedium[] }>>(null);

  return useCallback(
    async (doc: Document, section: number) => {
      const extras = pdfExtras(bookDoc);
      const data = useBookDataStore.getState().getBookData(bookKey);
      if (!extras || !isTauriAppPlatform() || !data?.book?.filePath) return;
      const book = data.book;
      found.current ??= (async () => {
        await refreshPath(book);
        const path = book.filePath!;
        const password = passwordOf(bookDoc);
        return { path, password, media: await listMedia(path, password) };
      })();
      try {
        const { path, password, media } = await found.current;
        const page = extras.filePage(section);
        const here = media.filter((medium) => medium.page === page);
        if (here.length === 0) return;
        const { view, rotate } = await extras.area(section);
        addPlayers(
          doc,
          here.flatMap((medium) => {
            const at = placeOnPage(medium.area, view, rotate);
            return at ? [{ medium, at }] : [];
          }),
          {
            play: _('Play'),
            save: _('Save media file…'),
            close: _('Close'),
            flash: _('This is a Flash film. Flash has ended, and no program plays it safely.'),
            missing: (name) =>
              _('This film is in a separate file, "{{name}}", which is not beside the PDF.', {
                name,
              }),
            cannotPlay: _(
              'This format cannot be played here. Save the file and open it in another player.',
            ),
          },
          (number) => takeMedium(path, password, number),
          (file, name) => void saveCopy(_, file, name),
        );
      } catch (error) {
        // The book can be read without its films.
        console.warn('Video and sound of this PDF could not be read:', error);
      }
    },
    [bookKey, bookDoc, _],
  );
};
