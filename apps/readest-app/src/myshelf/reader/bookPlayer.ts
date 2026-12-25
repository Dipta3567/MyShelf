const ENDINGS: Record<string, string> = {
  'video/mp4': 'mp4',
  'video/x-m4v': 'm4v',
  'video/webm': 'webm',
  'video/ogg': 'ogv',
  'video/quicktime': 'mov',
  'audio/mpeg': 'mp3',
  'audio/mp3': 'mp3',
  'audio/mp4': 'm4a',
  'audio/x-m4a': 'm4a',
  'audio/aac': 'aac',
  'audio/ogg': 'ogg',
  'audio/opus': 'opus',
  'audio/wav': 'wav',
  'audio/x-wav': 'wav',
  'audio/flac': 'flac',
};

export const mediaFilename = (mimeType: string): string => {
  const type = mimeType.split(';')[0]!.trim().toLowerCase();
  const kind = type.startsWith('audio/') ? 'sound' : 'film';
  return `${kind}.${ENDINGS[type] ?? 'bin'}`;
};

/**
 * The film or sound of an EPUB that was clicked, as a function that reads its
 * file. Null when the click was on something else, or when the player shows an
 * address on the web: only what is inside the book can be saved.
 */
export const getBookPlayer = (target: EventTarget | null): (() => Promise<Blob>) | null => {
  const element = (target as Element | null)?.closest?.('video, audio');
  if (!element || element.closest('.myshelf-media')) return null;
  const player = element as HTMLMediaElement;
  const src = player.currentSrc || player.src || player.querySelector('source')?.src || '';
  if (!/^(blob|data):/.test(src)) return null;
  return () => fetch(src).then((response) => response.blob());
};
