import { afterEach, describe, expect, it, vi } from 'vitest';
import {
  unpackSpeech,
  WINDOWS_VOICES_ENGINE,
  WindowsVoiceProvider,
} from '@/services/tts/providers/windowsVoices';

const invoke = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', () => ({ invoke }));
const platform = vi.hoisted(() => ({ current: 'windows' }));
vi.mock('@/utils/misc', () => ({ getOSPlatform: () => platform.current }));

const pack = (words: unknown, sound: string) => {
  const list = new TextEncoder().encode(JSON.stringify(words));
  const block = new Uint8Array(4 + list.length + sound.length);
  new DataView(block.buffer).setUint32(0, list.length, true);
  block.set(list, 4);
  block.set(new TextEncoder().encode(sound), 4 + list.length);
  return block.buffer;
};

describe('Windows voices', () => {
  afterEach(() => {
    invoke.mockReset();
    vi.unstubAllEnvs();
    platform.current = 'windows';
  });

  it('takes the word times and the sound apart, also with Bangla text', () => {
    const words = [{ offset: 5, duration: 7, text: 'বই' }];
    const { boundaries, audio } = unpackSpeech(pack(words, 'RIFF....'));
    expect(boundaries).toEqual(words);
    expect(new TextDecoder().decode(audio)).toBe('RIFF....');
  });

  it('offers what Windows has and speaks one sentence', async () => {
    vi.stubEnv('NEXT_PUBLIC_APP_PLATFORM', 'tauri');
    invoke.mockImplementation(async (command: string) =>
      command === 'windows_voices'
        ? [{ id: 'zira', name: 'Microsoft Zira', lang: 'en-US' }]
        : pack([], 'RIFF'),
    );
    const provider = new WindowsVoiceProvider();
    expect(provider.id).toBe(WINDOWS_VOICES_ENGINE);
    expect(await provider.init()).toBe(true);
    await provider.synthesize({ lang: 'en', text: 'Hello.', voice: 'zira', pitch: 1 });
    expect(invoke).toHaveBeenLastCalledWith('windows_speak', {
      voice: 'zira',
      text: 'Hello.',
      pitch: 1,
    });
  });

  it('is unavailable on Android and in a browser, without asking the system', async () => {
    vi.stubEnv('NEXT_PUBLIC_APP_PLATFORM', 'tauri');
    platform.current = 'android';
    expect(await new WindowsVoiceProvider().init()).toBe(false);
    vi.stubEnv('NEXT_PUBLIC_APP_PLATFORM', 'web');
    platform.current = 'windows';
    expect(await new WindowsVoiceProvider().init()).toBe(false);
    expect(invoke).not.toHaveBeenCalled();
  });
});
