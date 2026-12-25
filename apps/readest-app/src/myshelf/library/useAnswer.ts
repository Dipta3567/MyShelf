import { useCallback, useEffect, useState } from 'react';
import { ask, errorText } from './api';
import { useLibraryScreen } from './store';

/**
 * One answer of the library, asked again when the library changes. The old
 * answer stays on the screen until the new one is here.
 */
export const useAnswer = <T>(what: string, details: Record<string, unknown> = {}) => {
  const version = useLibraryScreen((s) => s.version);
  const key = JSON.stringify([what, details]);
  const [state, setState] = useState<{ key: string; data: T | null; error: string }>({
    key: '',
    data: null,
    error: '',
  });
  const load = useCallback(async () => {
    const [name, values] = JSON.parse(key) as [string, Record<string, unknown>];
    try {
      return { key, data: await ask<T>(name, values), error: '' };
    } catch (error) {
      return { key, data: null, error: errorText(error) };
    }
  }, [key]);
  useEffect(() => {
    let current = true;
    void load().then((answer) => {
      if (current) setState(answer);
    });
    return () => {
      current = false;
    };
  }, [load, version]);
  const same = state.key === key;
  return { data: same ? state.data : null, error: same ? state.error : '' };
};
