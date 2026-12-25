import { fetch as nativeFetch } from '@tauri-apps/plugin-http';
import { isTauriAppPlatform } from '@/services/environment';
import { type NetworkFeature, requireNetwork, requireNetworkForUrl } from './network';

type NativeFetch = typeof nativeFetch;

const addressOf = (input: Parameters<NativeFetch>[0]) =>
  input instanceof Request ? input.url : input;

/**
 * The only way MyShelf code may use the native HTTP client. A request whose
 * switch is off fails here, before any connection is made.
 */
export const fetch: NativeFetch = async (input, init) => {
  requireNetworkForUrl(addressOf(input));
  return nativeFetch(input, init);
};

/** For services at an address the user typed in, which no host list can know. */
export const fetchFor =
  (feature: NetworkFeature) =>
  async (input: string | URL, init?: RequestInit): Promise<Response> => {
    requireNetwork(feature);
    return isTauriAppPlatform() ? nativeFetch(input, init) : globalThis.fetch(input, init);
  };

let guarded = false;

/** Puts the same rule on the page's own `fetch`. */
export const guardWindowFetch = (): void => {
  if (guarded || typeof window === 'undefined') return;
  guarded = true;
  const original = window.fetch.bind(window);
  window.fetch = async (input, init) => {
    requireNetworkForUrl(input instanceof Request ? input.url : input);
    return original(input, init);
  };
};
