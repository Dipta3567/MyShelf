import { afterEach, describe, expect, it, vi } from 'vitest';
import { getNetworkPolicy, setNetworkPolicy } from '@/myshelf/network';
import { EdgeTTSClient } from '@/services/tts/EdgeTTSClient';
import type { TTSController } from '@/services/tts/TTSController';
import type { TTSCacheStore } from '@/services/tts/providers/cache';

// The real switches: the common test setup opens them all.
vi.unmock('@/myshelf/network');

const store = { get: vi.fn(), put: vi.fn(), close: vi.fn() } as unknown as TTSCacheStore;
const start = async (online: boolean, offline: boolean) => {
  const policy = getNetworkPolicy();
  setNetworkPolicy({ offline, allowed: { ...policy.allowed, onlineVoices: online } });
  const dispatchEvent = vi.fn();
  const controller = { isAuthenticated: false, dispatchEvent } as unknown as TTSController;
  return { ready: await new EdgeTTSClient(controller, null, store).init(), dispatchEvent };
};

describe('the online voices when reading aloud starts', () => {
  const before = getNetworkPolicy();
  afterEach(() => setNetworkPolicy(before));

  it('stay out of the way while they are switched off, so an installed voice reads', async () => {
    const { ready, dispatchEvent } = await start(false, false);
    expect(ready).toBe(false);
    expect(dispatchEvent).not.toHaveBeenCalled();
  });

  it('still read what was downloaded before, when I switched them on and am offline', async () => {
    expect((await start(true, true)).ready).toBe(true);
  });
});
