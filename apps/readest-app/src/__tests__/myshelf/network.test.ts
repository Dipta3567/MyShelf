import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.unmock('@/myshelf/network');
const nativeFetch = vi.hoisted(() => vi.fn(async () => new Response('ok')));
vi.mock('@tauri-apps/plugin-http', () => ({ fetch: nativeFetch }));

import { fetch, fetchFor } from '@/myshelf/http';
import {
  featureForUrl,
  getNetworkPolicy,
  isNetworkAllowed,
  NETWORK_FEATURES,
  NetworkBlockedError,
  requireNetworkForUrl,
  setNetworkPolicy,
} from '@/myshelf/network';

const allow = (offline: boolean) =>
  setNetworkPolicy({
    offline,
    allowed: Object.fromEntries(NETWORK_FEATURES.map((f) => [f, true])) as ReturnType<
      typeof getNetworkPolicy
    >['allowed'],
  });

describe('network switches', () => {
  beforeEach(() => {
    localStorage.clear();
    nativeFetch.mockClear();
  });

  it('starts with every online feature off', () => {
    for (const feature of NETWORK_FEATURES) expect(isNetworkAllowed(feature)).toBe(false);
  });

  it('makes no connection while a feature is off', async () => {
    await expect(fetch('https://example.org/feed.xml')).rejects.toThrow(NetworkBlockedError);
    await expect(fetchFor('readingSync')('https://sync.example.org')).rejects.toThrow(
      NetworkBlockedError,
    );
    expect(nativeFetch).not.toHaveBeenCalled();
  });

  it('opens only the feature that was switched on', async () => {
    const policy = getNetworkPolicy();
    policy.allowed.dictionaries = true;
    setNetworkPolicy(policy);
    await fetch('https://en.wiktionary.org/w/api.php');
    expect(nativeFetch).toHaveBeenCalledTimes(1);
    await expect(fetch('https://example.org/')).rejects.toThrow(NetworkBlockedError);
  });

  it('lets offline mode win over every switch', async () => {
    allow(true);
    await expect(fetch('https://en.wikipedia.org/')).rejects.toThrow(NetworkBlockedError);
  });

  it('is not fooled by look-alike hosts or damaged settings', () => {
    expect(featureForUrl(new URL('https://wikipedia.org.evil.test/'))).toBe('catalogs');
    localStorage.setItem('myshelf.network', '{"allowed":{"catalogs":"yes"}}');
    expect(isNetworkAllowed('catalogs')).toBe(false);
    localStorage.setItem('myshelf.network', 'not json');
    expect(isNetworkAllowed('catalogs')).toBe(false);
  });

  it('never blocks the app reading its own files', () => {
    for (const url of [
      'blob:abc',
      'data:text/plain,a',
      'http://asset.localhost/a.epub',
      '/icon.png',
    ])
      expect(() => requireNetworkForUrl(url)).not.toThrow();
    // Another program on this PC is still a network address.
    expect(() => requireNetworkForUrl('http://localhost:59999/x')).toThrow(NetworkBlockedError);
  });
});
