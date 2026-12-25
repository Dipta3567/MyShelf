/** Writes a chapter that a voice of Windows reads into one sound file, without the internet. */

export interface Sentence {
  lang: string;
  text: string;
}
export interface SoundFile {
  extension: 'aac' | 'wav';
  mimeType: string;
  parts: BlobPart[];
}

const RATE = 44100;
const PAUSE = 0.25;
/** A WAV file says its own length in 32 bits. */
const LONGEST_WAV = 0xffffffff - 44;

/** The sound inside a WAV file: 16 bits, the first channel. */
export const readWav = (wav: ArrayBuffer): { rate: number; samples: Int16Array } => {
  const view = new DataView(wav);
  const name = (at: number) => String.fromCharCode(...new Uint8Array(wav, at, 4));
  if (wav.byteLength < 44 || name(0) !== 'RIFF') throw new Error('The voice gave no WAV sound');
  let rate = 0;
  let channels = 1;
  for (let at = 12; at + 8 <= wav.byteLength; ) {
    const size = view.getUint32(at + 4, true);
    if (name(at) === 'fmt ') {
      channels = view.getUint16(at + 10, true);
      rate = view.getUint32(at + 12, true);
      if (view.getUint16(at + 22, true) !== 16) throw new Error('This sound is not in 16 bits');
    } else if (name(at) === 'data') {
      const length = Math.floor(Math.min(size, wav.byteLength - at - 8) / 2 / channels);
      const samples = new Int16Array(length);
      for (let i = 0; i < length; i++) samples[i] = view.getInt16(at + 8 + i * 2 * channels, true);
      if (!rate) break;
      return { rate, samples };
    }
    at += 8 + size + (size % 2);
  }
  throw new Error('The voice gave no WAV sound');
};

/** The same sound with another number of samples in a second. */
export const toRate = (samples: Int16Array, from: number, to: number): Int16Array => {
  if (from === to || !samples.length) return samples;
  const out = new Int16Array(Math.round((samples.length * to) / from));
  for (let i = 0; i < out.length; i++) {
    const at = (i * from) / to;
    const left = Math.min(samples.length - 1, Math.floor(at));
    const right = Math.min(samples.length - 1, left + 1);
    out[i] = samples[left]! + (samples[right]! - samples[left]!) * (at - left);
  }
  return out;
};

export const wavHeader = (rate: number, bytes: number): ArrayBuffer => {
  const view = new DataView(new ArrayBuffer(44));
  const word = (at: number, text: string) =>
    [...text].forEach((letter, i) => view.setUint8(at + i, letter.charCodeAt(0)));
  word(0, 'RIFF');
  view.setUint32(4, 36 + bytes, true);
  word(8, 'WAVEfmt ');
  view.setUint32(16, 16, true);
  view.setUint16(20, 1, true);
  view.setUint16(22, 1, true);
  view.setUint32(24, rate, true);
  view.setUint32(28, rate * 2, true);
  view.setUint16(32, 2, true);
  view.setUint16(34, 16, true);
  word(36, 'data');
  view.setUint32(40, bytes, true);
  return view.buffer as ArrayBuffer;
};

interface Writer {
  add: (samples: Int16Array) => Promise<void>;
  finish: () => Promise<SoundFile>;
}

const wavWriter = (rate: number): Writer => {
  const parts: BlobPart[] = [];
  let bytes = 0;
  return {
    add: async (samples) => {
      bytes += samples.byteLength;
      if (bytes > LONGEST_WAV) throw new Error('This chapter is too long for one sound file');
      parts.push(samples as Int16Array<ArrayBuffer>);
    },
    finish: async () => ({
      extension: 'wav',
      mimeType: 'audio/wav',
      parts: [wavHeader(rate, bytes), ...parts],
    }),
  };
};

/** AAC is ten times smaller. Windows has the encoder; where there is none, the file is a WAV. */
const aacWriter = async (rate: number): Promise<Writer | null> => {
  const config = {
    codec: 'mp4a.40.2',
    sampleRate: rate,
    numberOfChannels: 1,
    bitrate: 96_000,
    aac: { format: 'adts' },
  } as AudioEncoderConfig;
  if (typeof AudioEncoder === 'undefined') return null;
  const { supported } = await AudioEncoder.isConfigSupported(config);
  if (!supported) return null;
  const parts: BlobPart[] = [];
  let problem: Error | null = null;
  let written = 0;
  const encoder = new AudioEncoder({
    output: (chunk) => {
      const bytes = new Uint8Array(chunk.byteLength);
      chunk.copyTo(bytes);
      parts.push(bytes);
    },
    error: (error) => {
      problem = error;
    },
  });
  encoder.configure(config);
  return {
    add: async (samples) => {
      if (problem) throw problem;
      if (!samples.length) return;
      const data = new AudioData({
        format: 's16',
        sampleRate: rate,
        numberOfFrames: samples.length,
        numberOfChannels: 1,
        timestamp: Math.round((written / rate) * 1_000_000),
        data: samples as Int16Array<ArrayBuffer>,
      });
      written += samples.length;
      encoder.encode(data);
      data.close();
      // Otherwise the encoder would hold the sound of the whole chapter.
      while (encoder.encodeQueueSize > 20 && !problem) await new Promise((go) => setTimeout(go, 5));
    },
    finish: async () => {
      await encoder.flush();
      if (problem) throw problem;
      encoder.close();
      return { extension: 'aac', mimeType: 'audio/aac', parts };
    },
  };
};

export const makeSoundFile = async (
  sentences: Sentence[],
  speak: (sentence: Sentence) => Promise<ArrayBuffer>,
  onProgress: (done: number, total: number) => void,
  signal: AbortSignal,
): Promise<SoundFile | null> => {
  let writer: Writer | null = null;
  const pause = new Int16Array(Math.round(RATE * PAUSE));
  for (const [i, sentence] of sentences.entries()) {
    onProgress(i, sentences.length);
    const { rate, samples } = readWav(await speak(sentence));
    if (signal.aborted) return null;
    writer ??= (await aacWriter(RATE)) ?? wavWriter(RATE);
    await writer.add(toRate(samples, rate, RATE));
    await writer.add(pause);
  }
  onProgress(sentences.length, sentences.length);
  return writer ? writer.finish() : null;
};
