import { invoke } from '@tauri-apps/api/core';
import type { TTSWordBoundary } from '@/libs/edgeTTS';
import { getOSPlatform } from '@/utils/misc';
import type { TTSVoice } from '../types';
import type { SpeechProvider, SpeechSynthesisRequest, SpeechSynthesisResult } from './types';

export const WINDOWS_VOICES_ENGINE = 'windows-voices';

/** Takes the block of `Speech::packed` (crates/myshelf-core/src/voices.rs) apart. */
export const unpackSpeech = (block: ArrayBuffer): SpeechSynthesisResult => {
  const length = new DataView(block).getUint32(0, true);
  const words = new TextDecoder().decode(new Uint8Array(block, 4, length));
  return { boundaries: JSON.parse(words) as TTSWordBoundary[], audio: block.slice(4 + length) };
};

/**
 * The voices that are installed in Windows (Settings > Time & language > Speech).
 * They work offline. It takes the place of Readest's paid voice service.
 */
export class WindowsVoiceProvider implements SpeechProvider {
  readonly id = WINDOWS_VOICES_ENGINE;
  readonly label = 'Windows';
  // An English voice cannot read Bangla: better silent than nonsense.
  readonly sameLanguageVoicesOnly = true;
  // Making the sound again is faster than reading it from a disk cache.
  readonly cacheable = false;

  #voices: Promise<TTSVoice[]> | null = null;

  async init(): Promise<boolean> {
    return (await this.getAllVoices()).length > 0;
  }

  getAllVoices(): Promise<TTSVoice[]> {
    this.#voices ??= this.#load();
    return this.#voices;
  }

  async #load(): Promise<TTSVoice[]> {
    if (process.env['NEXT_PUBLIC_APP_PLATFORM'] !== 'tauri' || getOSPlatform() !== 'windows') {
      return [];
    }
    try {
      return await invoke<TTSVoice[]>('windows_voices');
    } catch (error) {
      console.warn('The Windows voices could not be listed:', error);
      return [];
    }
  }

  async synthesize(request: SpeechSynthesisRequest): Promise<SpeechSynthesisResult> {
    const { voice, text, pitch } = request;
    return unpackSpeech(await invoke<ArrayBuffer>('windows_speak', { voice, text, pitch }));
  }
}
