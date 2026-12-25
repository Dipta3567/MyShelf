import { renderHook, waitFor } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';

const h = vi.hoisted(() => ({ files: [] as string[], opened: vi.fn() }));
const service = {
  loadSettings: async () => ({ openLastBooks: false }),
  loadLibraryBooks: async () => [],
};
vi.mock('@tauri-apps/api/event', () => ({ listen: async () => () => undefined }));
vi.mock('@tauri-apps/api/webview', () => ({ getCurrentWebview: vi.fn() }));
vi.mock('@/context/EnvContext', () => {
  const env = { envConfig: { getAppService: async () => service }, appService: null };
  return { useEnv: () => env };
});
vi.mock('@/hooks/useAppRouter', () => ({ useAppRouter: () => ({}) }));
vi.mock('@/hooks/useTranslation', () => ({ useTranslation: () => (text: string) => text }));
vi.mock('@/helpers/openWith', () => ({ parseOpenWithFiles: async () => h.files }));
vi.mock('@/services/ingestService', () => ({
  ingestFile: async ({ file }: { file: string }) => ({ hash: `hash of ${file}` }),
}));
vi.mock('@/utils/nav', () => ({ navigateToReader: h.opened }));
vi.mock('@/utils/bridge', () => ({ lockScreenOrientation: vi.fn() }));
vi.mock('@/utils/window', () => ({
  tauriHandleSetAlwaysOnTop: vi.fn(),
  tauriSetWindowTitle: vi.fn(),
}));
vi.mock('@/myshelf/library/actions', () => ({ toast: vi.fn() }));
vi.mock('@/myshelf/library/openBook', () => ({ findPath: async () => null, openFiles: vi.fn() }));
vi.mock('@/myshelf/library/store', () => ({
  useLibraryScreen: { getState: () => ({ restore: async () => {}, refresh: async () => {} }) },
}));

import { useStartup } from '@/myshelf/library/useStartup';
import { useLibraryStore } from '@/store/libraryStore';

afterEach(() => vi.clearAllMocks());

it('opens a book from another app while the library is already on the screen', async () => {
  const page = renderHook(({ address }) => useStartup(address), { initialProps: { address: '' } });
  await waitFor(() => expect(useLibraryStore.getState().checkOpenWithBooks).toBe(false));
  // What useOpenWithBooks does when Android or Windows hands over a file.
  h.files = ['content://files/Night%20Garden.epub'];
  useLibraryStore.getState().setCheckOpenWithBooks(true);
  page.rerender({ address: 'reload=1' });
  await waitFor(() =>
    expect(h.opened).toHaveBeenCalledWith({}, ['hash of content://files/Night%20Garden.epub']),
  );
  page.unmount();
  expect(useLibraryStore.getState().checkOpenWithBooks).toBe(false);
});
