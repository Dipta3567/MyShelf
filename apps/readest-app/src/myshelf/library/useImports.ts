import { useCallback, useState } from 'react';
import type { Book } from '@/types/book';
import { useEnv } from '@/context/EnvContext';
import { useTranslation } from '@/hooks/useTranslation';
import {
  resolveTauriFileName,
  toastSkippedBooks,
  useFileSelector,
  type SelectedFile,
} from '@/hooks/useFileSelector';
import { useAndroidPickedBooks } from '@/hooks/useAndroidFilePicker';
import { getImportErrorMessage } from '@/services/errors';
import { ingestFile } from '@/services/ingestService';
import { extractCollectionPack, isReadestPackFile } from '@/services/pack/packService';
import type { AppService } from '@/types/system';
import { useLibraryStore } from '@/store/libraryStore';
import { useSettingsStore } from '@/store/settingsStore';
import { showFilePicker } from '@/utils/bridge';
import { toast } from './actions';
import { ask, errorText, type Root } from './api';
import { useLibraryScreen } from './store';

/** A pack is one file with several books in it. */
const openPacks = async (
  files: SelectedFile[],
  appService: AppService,
): Promise<SelectedFile[]> => {
  const all: SelectedFile[] = [];
  for (const one of files) {
    const name =
      one.name ||
      one.file?.name ||
      (one.path && (await resolveTauriFileName(one.path, appService)));
    if (name && isReadestPackFile(name)) {
      const data = one.file
        ? await one.file.arrayBuffer()
        : await appService.readFile(one.path!, 'None', 'binary');
      const pack = typeof data === 'string' ? null : await extractCollectionPack(data);
      if (pack) {
        all.push(...pack.books.map(({ file }) => ({ file, name: file.name })));
        continue;
      }
    }
    all.push(one);
  }
  return all;
};

/** The app's own folder for books that it saved itself. It is a library folder like any other. */
export const addOwnFolder = async (appService: AppService): Promise<void> => {
  const path = await appService.resolveFilePath('', 'Books');
  const clean = (p: string) => p.replaceAll('\\', '/').replace(/\/+$/, '').toLowerCase();
  const roots = await ask<Root[]>('roots');
  if (roots.some((root) => clean(root.path) === clean(path))) await ask('scan');
  else await ask('add_root', { path: path.replace(/[\\/]+$/, ''), exclude: [] });
};

/**
 * "Save a copy in the app": single files, clipped web pages, novels, catalogs.
 * The reader's own import makes the copy, then the library finds it by itself.
 */
export const useImports = () => {
  const _ = useTranslation();
  const { envConfig, appService } = useEnv();
  const { selectFiles } = useFileSelector(appService, _);
  const refresh = useLibraryScreen((s) => s.refresh);
  const [busy, setBusy] = useState(false);

  const importFiles = useCallback(
    async (chosen: SelectedFile[], skipped: string[] = []): Promise<Book[]> => {
      if (!appService) return [];
      setBusy(true);
      const books: Book[] = [];
      const problems = skipped.map(
        (name) => `${name}: ${_(getImportErrorMessage('Unsupported format'))}`,
      );
      try {
        const store = useLibraryStore.getState();
        if (!store.libraryLoaded) store.setLibrary(await appService.loadLibraryBooks());
        const { library } = useLibraryStore.getState();
        for (const one of await openPacks(chosen, appService)) {
          const file = one.file ?? one.path;
          if (!file) continue;
          try {
            const book = await ingestFile(
              { file, books: library },
              {
                appService,
                settings: useSettingsStore.getState().settings,
                isLoggedIn: false,
              },
            );
            if (book) books.push(book);
          } catch (error) {
            const name = one.name || one.file?.name || one.path || '';
            problems.push(`${name}: ${_(getImportErrorMessage(errorText(error)))}`);
          }
        }
        if (books.length > 0) {
          await useLibraryStore.getState().updateBooks(envConfig, books);
          await addOwnFolder(appService);
          await refresh();
        }
      } catch (error) {
        problems.push(errorText(error));
      } finally {
        setBusy(false);
      }
      if (problems.length > 0) toast('error', problems.slice(0, 5).join('\n'), 10000);
      else if (books.length > 0)
        toast('success', _('{{count}} books saved in the app', { count: books.length }));
      return books;
    },
    [appService, envConfig, refresh, _],
  );

  const importPicked = useCallback(
    (files: SelectedFile[], skipped: string[] = []) => {
      if (files.length > 0) void importFiles(files, skipped);
      else toastSkippedBooks(_, skipped);
    },
    [importFiles, _],
  );
  useAndroidPickedBooks(appService, importPicked);

  const pickFiles = useCallback(async () => {
    if (appService?.isAndroidApp) {
      // The answer comes as an event, because Android may close the app while I choose.
      showFilePicker().catch((error) => toast('error', errorText(error)));
      return;
    }
    const result = await selectFiles({ type: 'books', multiple: true });
    if (result.error) toast('error', result.error);
    else importPicked(result.files, result.skipped);
  }, [appService, selectFiles, importPicked]);

  return { busy, importFiles, pickFiles };
};
