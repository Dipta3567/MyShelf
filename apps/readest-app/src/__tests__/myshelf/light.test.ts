import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const h = vi.hoisted(() => ({
  ask: vi.fn(),
  heard: [] as (() => void)[],
}));
vi.mock('@/myshelf/library/api', () => ({ ask: h.ask, LIBRARY_CHANGED: 'library-changed' }));
vi.mock('@/services/environment', () => ({ isTauriAppPlatform: () => true }));
vi.mock('@tauri-apps/api/event', () => ({
  listen: async (_name: string, work: () => void) => {
    h.heard.push(work);
    return () => undefined;
  },
}));

import { chooseLight, followLight } from '@/myshelf/light';
import { isLight, pagesMove } from '@/myshelf/lightState';

let stop = () => {};
beforeEach(() => {
  localStorage.clear();
  h.ask.mockReset();
  h.heard = [];
});
afterEach(() => stop());

describe('Light mode', () => {
  it('switches the movements off, and tells the next window', async () => {
    h.ask.mockResolvedValue({ mode: 'auto', on: true, weak: true });
    stop = followLight();
    await vi.waitFor(() => expect(isLight()).toBe(true));
    expect(pagesMove({ animated: true, isEink: false })).toBe(false);
    stop();
    document.documentElement.dataset['light'] = '';
    h.ask.mockReturnValue(new Promise(() => {}));
    stop = followLight();
    expect(isLight()).toBe(true);
  });

  it('asks again when the library was not open yet', async () => {
    vi.spyOn(console, 'info').mockImplementation(() => {});
    h.ask.mockRejectedValueOnce(new Error('The library is opening'));
    stop = followLight();
    await vi.waitFor(() => expect(h.heard).toHaveLength(1));
    expect(isLight()).toBe(false);
    h.ask.mockResolvedValue({ mode: 'on', on: true, weak: false });
    h.heard[0]!();
    await vi.waitFor(() => expect(isLight()).toBe(true));
    h.heard[0]!();
    expect(h.ask).toHaveBeenCalledTimes(2);
  });

  it('saves my choice, and open windows follow it', async () => {
    h.ask.mockResolvedValue({ mode: 'off', on: false, weak: true });
    stop = followLight();
    await chooseLight('off');
    expect(h.ask).toHaveBeenCalledWith('set_setting', { key: 'light', value: 'off' });
    expect(pagesMove({ animated: true })).toBe(true);
    window.dispatchEvent(new StorageEvent('storage', { key: 'myshelf-light', newValue: 'true' }));
    expect(isLight()).toBe(true);
  });
});
