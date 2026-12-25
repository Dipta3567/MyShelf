import { useCallback, useEffect, useRef, useState } from 'react';
import { ask, errorText, type Page, type View } from './api';

export const PAGE_SIZE = 100;
/** More at once would only make each other wait, most of all on a weak PC. */
const AT_ONCE = 2;

/**
 * Loads a long list in pieces of 100, only where it is visible. After a change
 * in the library the old rows stay on the screen until the new ones arrive. Pieces that were
 * passed while scrolling fast are left out, so what is on the screen now never waits for them.
 */
export const usePages = <T>(what: 'rows' | 'groups', view: View, version: number) => {
  const key = JSON.stringify([what, view]);
  const pages = useRef(new Map<number, { rows: T[]; version: number }>());
  const wanted = useRef(new Set<string>());
  const failed = useRef(new Set<string>());
  const visible = useRef<[number, number]>([0, PAGE_SIZE - 1]);
  const current = useRef({ key, version });
  const [state, setState] = useState({ key: '', total: 0, files: 0, error: '', drawn: 0 });

  if (current.current.key !== key) {
    pages.current = new Map();
    visible.current = [0, PAGE_SIZE - 1];
  }
  current.current = { key, version };

  const load = useCallback(() => {
    const now = current.current;
    const [from, to] = visible.current;
    const last = Math.floor(Math.max(from, to) / PAGE_SIZE);
    for (let page = Math.floor(from / PAGE_SIZE); page <= last; page++) {
      if (wanted.current.size >= AT_ONCE) return;
      const name = `${now.key}|${now.version}|${page}`;
      if (pages.current.get(page)?.version === now.version) continue;
      if (wanted.current.has(name) || failed.current.has(name)) continue;
      wanted.current.add(name);
      ask<Page<T>>(what, {
        view: JSON.parse(now.key)[1] as View,
        offset: page * PAGE_SIZE,
        limit: PAGE_SIZE,
      })
        .then((answer) => {
          if (current.current.key !== now.key) return;
          const old = pages.current.get(page);
          if (old && old.version > now.version) return;
          pages.current.set(page, { rows: answer.rows, version: now.version });
          setState((s) => ({
            key: now.key,
            total: answer.total,
            files: answer.files,
            error: '',
            drawn: s.drawn + 1,
          }));
        })
        .catch((e) => {
          // Asked again only when I scroll or the library changes, not in a circle.
          failed.current.add(name);
          if (current.current.key !== now.key) return;
          setState((s) => ({
            key: now.key,
            total: 0,
            files: 0,
            error: errorText(e),
            drawn: s.drawn + 1,
          }));
        })
        .finally(() => {
          wanted.current.delete(name);
          load();
        });
    }
  }, [what]);

  const ensure = useCallback(
    (from: number, to: number) => {
      visible.current = [from, to];
      failed.current.clear();
      load();
    },
    [load],
  );

  useEffect(() => {
    ensure(...visible.current);
  }, [key, version, ensure]);

  const get = (index: number): T | undefined =>
    pages.current.get(Math.floor(index / PAGE_SIZE))?.rows[index % PAGE_SIZE];

  const ready = state.key === key;
  return { ...state, total: ready ? state.total : 0, ready, get, ensure };
};
