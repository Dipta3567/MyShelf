import { describe, expect, it, vi } from 'vitest';
import { makeSoundFile, readWav, toRate, wavHeader } from '@/myshelf/reader/saveAudio';

const wav = (samples: number[], rate = 22050): ArrayBuffer => {
  const data = new Int16Array(samples);
  const out = new Uint8Array(44 + data.byteLength);
  out.set(new Uint8Array(wavHeader(rate, data.byteLength)));
  out.set(new Uint8Array(data.buffer), 44);
  return out.buffer;
};

describe('a chapter as a sound file', () => {
  it('reads what Windows gives, also with other blocks in the file', () => {
    expect(readWav(wav([1, -2, 300]))).toEqual({
      rate: 22050,
      samples: new Int16Array([1, -2, 300]),
    });
    const plain = new Uint8Array(wav([5, 6]));
    const extra = new Uint8Array(plain.length + 12);
    extra.set(plain.slice(0, 36));
    extra.set(new TextEncoder().encode('LIST'), 36);
    extra[40] = 3; // an odd length is followed by one empty byte
    extra.set(plain.slice(36), 48);
    expect([...readWav(extra.buffer).samples]).toEqual([5, 6]);
    expect(() => readWav(new ArrayBuffer(50))).toThrow('no WAV');
  });

  it('changes the number of samples without changing the length in time', () => {
    expect([...toRate(new Int16Array([0, 100]), 22050, 44100)]).toEqual([0, 50, 100, 100]);
    expect(toRate(new Int16Array(16000), 16000, 44100)).toHaveLength(44100);
  });

  it('puts all sentences in order into one file, with pauses', async () => {
    const speak = vi.fn(async ({ text }: { text: string }) => wav([text.length, 0], 44100));
    const seen: number[] = [];
    const file = await makeSoundFile(
      ['a', 'bbb'].map((text) => ({ lang: 'en', text })),
      speak,
      (done) => seen.push(done),
      new AbortController().signal,
    );
    expect(file!.extension).toBe('wav');
    const { rate, samples } = readWav(await new Blob(file!.parts).arrayBuffer());
    const pause = 44100 / 4;
    expect([rate, samples.length, samples[0], samples[pause + 2]]).toEqual([
      44100,
      2 * (pause + 2),
      1,
      3,
    ]);
    expect(seen).toEqual([0, 1, 2]);
  });

  it('stops when I press stop', async () => {
    const stop = new AbortController();
    const speak = vi.fn(async () => {
      stop.abort();
      return wav([1]);
    });
    const sentences = [1, 2, 3].map((n) => ({ lang: 'en', text: `${n}` }));
    expect(await makeSoundFile(sentences, speak, () => {}, stop.signal)).toBeNull();
    expect(speak).toHaveBeenCalledTimes(1);
  });
});
