import { invoke } from '@tauri-apps/api/core';
import type { TranslationFunc } from '@/hooks/useTranslation';
import type { AppService } from '@/types/system';
import { useBookDataStore } from '@/store/bookDataStore';
import { useReaderStore } from '@/store/readerStore';
import { eventDispatcher } from '@/utils/event';
import { requestStoragePermission } from '@/utils/permission';
import { makeSafeFilename } from '@/utils/misc';
import { refreshPath } from '../library/openBook';
import { passwordOf, pdfExtras } from './openPdf';

interface Answer {
  files: string[];
  failed: number;
  problem: string | null;
}

/** Saves the pictures of the page on the screen as they are in the PDF, into a folder that I choose. */
export const savePagePictures = async (
  _: TranslationFunc,
  appService: AppService,
  bookKey: string,
) => {
  const say = (type: 'info' | 'success' | 'error', message: string) =>
    void eventDispatcher.dispatch('toast', { type, message, timeout: 6000 });
  const data = useBookDataStore.getState().getBookData(bookKey);
  const progress = useReaderStore.getState().getProgress(bookKey);
  const extras = data?.bookDoc && pdfExtras(data.bookDoc);
  if (!data?.book || !data.bookDoc || !extras || !progress) return;
  try {
    const page = extras.filePage(progress.index);
    if (appService.isAndroidApp && !(await requestStoragePermission())) return;
    const folder = await appService.selectDirectory('write');
    if (!folder) return;
    await refreshPath(data.book);
    const { files, failed, problem } = await invoke<Answer>('pdf_pictures', {
      path: data.book.filePath,
      password: passwordOf(data.bookDoc),
      page,
      folder,
      name: makeSafeFilename(data.book.title).slice(0, 80),
    });
    if (problem) throw new Error(problem);
    const lost = failed > 0 ? ` ${_('{{count}} could not be saved.', { count: failed })}` : '';
    if (files.length > 0) {
      say('success', _('{{count}} pictures saved.', { count: files.length }) + lost);
    } else say('info', _('No pictures were found on this page.') + lost);
  } catch (error) {
    say('error', error instanceof Error ? error.message : String(error));
  }
};
