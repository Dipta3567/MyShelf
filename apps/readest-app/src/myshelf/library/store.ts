import { create } from 'zustand';
import { ask, EMPTY_VIEW, type Status, type Tab, type Tabs, type View } from './api';

export type Layout = 'grid' | 'list' | 'table';
export type CoverSize = 's' | 'm' | 'l';
export type Screen = 'books' | 'changes';

/** Choices for covers that have nothing to do with which books are shown. */
export const LOOKS = ['whole', 'only', 'hide', 'pages', 'rows'] as const;
export type Look = (typeof LOOKS)[number];

/** What is on top of the list. Only one of them at a time. */
export type Open =
  | { what: 'details'; file: number }
  | { what: 'compare'; files: number[] }
  | { what: 'versions'; work: number }
  | { what: 'folders' }
  | { what: 'filters' }
  | { what: 'shelves' }
  | { what: 'removed' }
  | { what: 'names' }
  | { what: 'text' }
  | { what: 'notes' }
  | { what: 'settings' }
  | { what: 'inside'; file: number }
  | null;

interface Saved {
  view: View;
  labels: string[];
  layout: Layout;
  cover: CoverSize;
  look: Look[];
}

interface LibraryScreenState extends Saved {
  screen: Screen;
  /** Goes up when the library changed, so that lists load again. */
  version: number;
  status: Status | null;
  tabs: Tabs | null;
  /** Null: not selecting. */
  selected: Set<number> | null;
  open: Open;
  restored: boolean;
  /** Only the books of the collection "Kids", without menus. Stays on after a restart. */
  kids: boolean;
  setKids: (on: boolean) => Promise<void>;
  setView: (patch: Partial<View>) => void;
  setTab: (tab: Tab) => void;
  showShelf: (view: View) => void;
  openGroup: (key: string, label: string) => void;
  backTo: (level: number) => void;
  setLayout: (layout: Layout) => void;
  setCover: (cover: CoverSize) => void;
  toggleLook: (look: Look) => void;
  setScreen: (screen: Screen) => void;
  setOpen: (open: Open) => void;
  setSelected: (files: Set<number> | null) => void;
  toggle: (file: number) => void;
  restore: () => Promise<void>;
  refresh: () => Promise<void>;
}

/** Accepts only what this version knows, so an old or damaged setting cannot break the screen. */
export const readSaved = (json: string | null): Partial<Saved> => {
  if (!json) return {};
  let value: Partial<Saved>;
  try {
    value = JSON.parse(json) as Partial<Saved>;
  } catch (error) {
    console.warn('The saved view could not be read:', error);
    return {};
  }
  if (typeof value !== 'object' || value === null) return {};
  const out: Partial<Saved> = {};
  if (value.view && typeof value.view === 'object') {
    const view = { ...EMPTY_VIEW } as Record<string, unknown>;
    for (const [key, standard] of Object.entries(EMPTY_VIEW)) {
      const saved = (value.view as unknown as Record<string, unknown>)[key];
      if (typeof saved === typeof standard && Array.isArray(saved) === Array.isArray(standard)) {
        view[key] = saved;
      }
    }
    out.view = view as unknown as View;
    out.labels = Array.isArray(value.labels) ? value.labels.map(String) : [];
  }
  if (value.layout === 'grid' || value.layout === 'list' || value.layout === 'table')
    out.layout = value.layout;
  if (Array.isArray(value.look)) out.look = LOOKS.filter((look) => value.look!.includes(look));
  if (value.cover === 's' || value.cover === 'm' || value.cover === 'l') out.cover = value.cover;
  return out;
};

let saveTimer: ReturnType<typeof setTimeout> | null = null;
const saveSoon = (state: Saved) => {
  if (saveTimer) clearTimeout(saveTimer);
  saveTimer = setTimeout(() => {
    const { view, labels, layout, cover, look } = state;
    // A search belongs to the moment, not to the next start.
    const value = JSON.stringify({ view: { ...view, search: '' }, labels, layout, cover, look });
    ask('set_setting', { key: 'screen', value }).catch((e) =>
      console.warn('The view could not be saved:', e),
    );
  }, 800);
};

export const useLibraryScreen = create<LibraryScreenState>((set, get) => {
  const change = (patch: Partial<LibraryScreenState>) => {
    set(patch);
    saveSoon(get());
  };
  return {
    view: EMPTY_VIEW,
    labels: [],
    layout: 'grid',
    cover: 'm',
    look: [],
    screen: 'books',
    version: 0,
    status: null,
    tabs: null,
    selected: null,
    open: null,
    restored: false,
    kids: false,
    setKids: async (on) => {
      await ask('set_setting', { key: 'kids', value: on ? '1' : '' });
      set({ kids: on, open: null, selected: null });
    },
    setView: (patch) => {
      const view = { ...get().view, ...patch };
      // Another grouping starts at its first level again.
      if (patch.groups) view.path = [];
      change({
        view,
        labels: view.path.length ? get().labels : [],
        selected: get().selected && new Set(),
      });
    },
    setTab: (tab) => change({ view: { ...get().view, tab }, screen: 'books' }),
    showShelf: (view) =>
      change({ view: { ...EMPTY_VIEW, ...view }, labels: view.path ?? [], screen: 'books' }),
    openGroup: (key, label) => {
      const { view, labels } = get();
      change({
        view: { ...view, path: [...view.path, key] },
        labels: [...labels.slice(0, view.path.length), label],
      });
    },
    backTo: (level) => {
      const { view, labels } = get();
      change({
        view: { ...view, path: view.path.slice(0, level) },
        labels: labels.slice(0, level),
        selected: get().selected && new Set(),
      });
    },
    setLayout: (layout) => change({ layout }),
    setCover: (cover) => change({ cover }),
    toggleLook: (look) => {
      const now = get().look;
      change({ look: LOOKS.filter((l) => (l === look ? !now.includes(l) : now.includes(l))) });
    },
    setScreen: (screen) => set({ screen, selected: null }),
    setOpen: (open) => set({ open }),
    setSelected: (selected) => set({ selected }),
    toggle: (file) => {
      const selected = new Set(get().selected ?? []);
      if (!selected.delete(file)) selected.add(file);
      set({ selected });
    },
    restore: async () => {
      if (get().restored) return;
      const [screen, kids] = await Promise.all([
        ask<string | null>('setting', { key: 'screen' }),
        ask<string | null>('setting', { key: 'kids' }),
      ]);
      set({ ...readSaved(screen), kids: kids === '1', restored: true });
    },
    refresh: async () => {
      const [status, tabs] = await Promise.all([ask<Status>('status'), ask<Tabs>('tabs')]);
      set((s) => ({ status, tabs, version: s.version + 1 }));
    },
  };
});
