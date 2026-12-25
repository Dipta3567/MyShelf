import { useCallback } from 'react';
import { useRouter } from 'next/navigation';
import { useEnv } from '@/context/EnvContext';
import { useTranslation } from '@/hooks/useTranslation';
import { eventDispatcher } from '@/utils/event';
import { requestStoragePermission } from '@/utils/permission';
import { ask, errorText, type ActionResult } from './api';
import { openFiles } from './openBook';
import { useLibraryScreen } from './store';

export const toast = (type: 'info' | 'success' | 'error', message: string, timeout = 4000) =>
  void eventDispatcher.dispatch('toast', { type, message, timeout });

/** Things that several parts of the screen can do. Every problem is told, never swallowed. */
export const useLibraryActions = () => {
  const _ = useTranslation();
  const router = useRouter();
  const { envConfig, appService } = useEnv();
  const refresh = useLibraryScreen((s) => s.refresh);

  /** Runs a question to the library and shows its error, if any. Undefined means it failed. */
  const run = useCallback(
    async <T>(what: string, details: Record<string, unknown> = {}): Promise<T | undefined> => {
      try {
        const answer = await ask<T>(what, details);
        await refresh();
        return answer;
      } catch (error) {
        toast('error', errorText(error), 8000);
        return undefined;
      }
    },
    [refresh],
  );

  /** The same for actions on files, where some can fail while others succeed. */
  const runOnFiles = useCallback(
    async (what: string, details: Record<string, unknown>, done: (count: number) => string) => {
      const result = await run<ActionResult>(what, details);
      if (!result) return false;
      if (result.problems.length > 0) {
        const first = result.problems[0]!.problem;
        const more = result.problems.length - 1;
        toast(
          'error',
          `${result.done > 0 ? `${done(result.done)} ` : ''}${first}${
            more > 0 ? ` ${_('({{count}} more problems)', { count: more })}` : ''
          }`,
          10000,
        );
      } else {
        toast('success', done(result.done));
      }
      return result.problems.length === 0;
    },
    [run, _],
  );

  const read = useCallback(
    async (files: number[], place?: string, find?: [before: string, found: string]) => {
      try {
        await openFiles(router, envConfig, files, place, find);
      } catch (error) {
        toast('error', errorText(error), 6000);
      }
    },
    [router, envConfig],
  );

  const pickFolder = useCallback(async (): Promise<string | null> => {
    if (!appService) return null;
    if (appService.isAndroidApp && !(await requestStoragePermission())) return null;
    const path = await appService.selectDirectory('read');
    return path || null;
  }, [appService]);

  const addFolder = useCallback(async () => {
    const path = await pickFolder();
    if (!path) return;
    const id = await run<number>('add_root', { path, exclude: [] });
    if (id !== undefined) toast('success', _('Folder added. Your files stay where they are.'));
  }, [pickFolder, run, _]);

  return { run, runOnFiles, read, pickFolder, addFolder };
};
