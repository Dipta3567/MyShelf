import { listen } from '@tauri-apps/api/event';
import { isTauriAppPlatform } from '@/services/environment';
import { ask, LIBRARY_CHANGED } from './library/api';
import { showLight } from './lightState';

/**
 * Light mode, for a weak PC or phone: no movements on the screen, smaller caches, one reader for
 * new books. The library decides (crates/myshelf-core/src/light.rs) and I can overrule it.
 */
export type LightMode = 'auto' | 'on' | 'off';
export interface Light {
  mode: LightMode;
  on: boolean;
  /** What "auto" would choose on this device. */
  weak: boolean;
}

const KEY = 'myshelf-light';

const load = async () => {
  const light = await ask<Light>('light');
  showLight(light.on);
  // The next window knows it before its first page, and the open ones hear about it.
  localStorage.setItem(KEY, String(light.on));
  return light;
};

export const chooseLight = async (mode: LightMode) => {
  await ask('set_setting', { key: 'light', value: mode });
  return load();
};

/** Runs once in every window. Returns how to stop it. */
export const followLight = () => {
  showLight(localStorage.getItem(KEY) === 'true');
  const heard = (event: StorageEvent) => {
    if (event.key === KEY) showLight(event.newValue === 'true');
  };
  window.addEventListener('storage', heard);
  let known = false;
  let stop: Promise<() => void> | null = null;
  const tryToLoad = () => {
    if (known) return;
    load().then(
      () => {
        known = true;
      },
      // At the very start the library is not open yet. It says when it is.
      (error) => console.info('Light mode is asked again later:', error),
    );
  };
  if (isTauriAppPlatform()) {
    stop = listen(LIBRARY_CHANGED, tryToLoad);
    tryToLoad();
  }
  return () => {
    window.removeEventListener('storage', heard);
    void stop?.then((off) => off());
  };
};
