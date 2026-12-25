import { useEffect, useRef, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import { useEnv } from '@/context/EnvContext';
import { useAppRouter } from '@/hooks/useAppRouter';
import { useTranslation } from '@/hooks/useTranslation';
import { parseOpenWithFiles } from '@/helpers/openWith';
import { ingestFile } from '@/services/ingestService';
import type { AppService } from '@/types/system';
import type { SystemSettings } from '@/types/settings';
import { useLibraryStore } from '@/store/libraryStore';
import { useSettingsStore } from '@/store/settingsStore';
import { lockScreenOrientation } from '@/utils/bridge';
import { navigateToReader } from '@/utils/nav';
import { tauriHandleSetAlwaysOnTop, tauriSetWindowTitle } from '@/utils/window';
import { toast } from './actions';
import { errorText, LIBRARY_CHANGED } from './api';
import { findPath, openFiles } from './openBook';
import { useLibraryScreen } from './store';

/** While a scan runs, the lists load again at most this often. */
const REFRESH_MS = 1200;

/** Loads settings and the list, then opens the book that Windows or Android asked for. */
export const useStartup = (searchKey: string) => {
  const _ = useTranslation();
  const router = useAppRouter();
  const { envConfig, appService } = useEnv();
  const { checkOpenWithBooks, checkLastOpenBooks, checkPendingLaunchLink } = useLibraryStore();
  const [error, setError] = useState('');
  const running = useRef(false);

  useEffect(() => {
    if (running.current) return;
    running.current = true;
    const { setCheckOpenWithBooks, setCheckLastOpenBooks } = useLibraryStore.getState();

    /** A file that is in the library opens with its progress. Another one opens without being added. */
    const openFromSystem = async (service: AppService, settings: SystemSettings) => {
      const paths = (await parseOpenWithFiles(service)) ?? [];
      const known: number[] = [];
      const keys: string[] = [];
      for (const path of paths) {
        try {
          const file = await findPath(path).catch(() => null);
          if (file !== null) {
            known.push(file);
            continue;
          }
          const { library } = useLibraryStore.getState();
          const book = await ingestFile(
            // Word files are turned into an EPUB first, so they need a place in the app.
            { file: path, books: library, transient: !/\.(docx|rtf)$/i.test(path) },
            { appService: service, settings, isLoggedIn: false },
          );
          if (book) keys.push(book.hash);
        } catch (e) {
          toast('error', errorText(e), 8000);
        }
      }
      if (keys.length > 0) {
        useLibraryStore.getState().setLibrary(useLibraryStore.getState().library);
        navigateToReader(router, keys);
      } else if (known.length > 0) {
        await openFiles(router, envConfig, known);
      }
      return keys.length + known.length > 0;
    };

    const openLast = async (service: AppService, settings: SystemSettings) => {
      const keys: string[] = [];
      for (const key of settings.lastOpenBooks ?? []) {
        const book = useLibraryStore.getState().getBookByHash(key);
        if (book && (await service.isBookAvailable(book))) keys.push(key);
      }
      if (keys.length > 0) navigateToReader(router, keys);
      return keys.length > 0;
    };

    const start = async () => {
      const service = await envConfig.getAppService();
      const settings = await service.loadSettings();
      useSettingsStore.getState().setSettings(settings);
      const store = useLibraryStore.getState();
      if (!store.libraryLoaded) store.setLibrary(await service.loadLibraryBooks());
      let opened = false;
      if (store.checkOpenWithBooks) opened = await openFromSystem(service, settings);
      setCheckOpenWithBooks(opened);
      if (!opened && store.checkLastOpenBooks && settings.openLastBooks) {
        opened = await openLast(service, settings);
      }
      setCheckLastOpenBooks(opened);
      const screen = useLibraryScreen.getState();
      await screen.restore();
      await screen.refresh();
    };

    start().catch((e) => {
      console.error('The library could not start:', e);
      setCheckOpenWithBooks(false);
      setCheckLastOpenBooks(false);
      // A link that waits for the library must not keep the page empty.
      useLibraryStore.getState().setCheckPendingLaunchLink(false);
      setError(errorText(e));
    });
    return () => {
      running.current = false;
    };
    // The address changes when another program asks to open a file.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [searchKey]);

  // Only when I leave this page: a new address means that a file is waiting to be opened.
  useEffect(
    () => () => {
      const store = useLibraryStore.getState();
      store.setCheckOpenWithBooks(false);
      store.setCheckLastOpenBooks(false);
    },
    [],
  );

  // The library tells about changes many times a second during a scan.
  useEffect(() => {
    let timer: ReturnType<typeof setTimeout> | null = null;
    let last = 0;
    const load = () => {
      timer = null;
      last = Date.now();
      useLibraryScreen
        .getState()
        .refresh()
        .catch((e) => setError(errorText(e)));
    };
    const stop = listen(LIBRARY_CHANGED, () => {
      timer ??= setTimeout(load, Math.max(0, last + REFRESH_MS - Date.now()));
    });
    return () => {
      if (timer) clearTimeout(timer);
      void stop.then((off) => off());
    };
  }, []);

  useEffect(() => {
    if (appService?.isMobileApp) void lockScreenOrientation({ orientation: 'auto' });
    if (!appService?.hasWindow) return;
    void tauriSetWindowTitle();
    // Reader windows save their changes to the disk; this window reads them again.
    const stop = getCurrentWebview().listen('close-reader-window', async () => {
      const service = await envConfig.getAppService();
      useSettingsStore.getState().setSettings(await service.loadSettings());
      useLibraryStore.getState().setLibrary(await service.loadLibraryBooks());
      await useLibraryScreen.getState().refresh();
    });
    return () => void stop.then((off) => off());
  }, [appService, envConfig]);

  const alwaysOnTop = useSettingsStore((s) => s.settings.alwaysOnTop);
  useEffect(() => {
    if (alwaysOnTop) void tauriHandleSetAlwaysOnTop(true);
  }, [alwaysOnTop]);

  return {
    error: error && `${_('The library could not be opened')}: ${error}`,
    waiting: checkOpenWithBooks || checkLastOpenBooks || checkPendingLaunchLink,
  };
};
