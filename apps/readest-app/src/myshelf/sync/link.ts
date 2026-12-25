import { create } from 'zustand';

/** What the QR code says: where the other device waits, and its code. */
export interface SyncLink {
  addresses: string[];
  code: string;
}

const START = 'myshelf://sync?';

export const toSyncLink = ({ addresses, code }: SyncLink): string =>
  `${START}${new URLSearchParams({ at: addresses.join(','), code })}`;

export const readSyncLink = (text: string): SyncLink | null => {
  if (!text.trim().toLowerCase().startsWith(START)) return null;
  const values = new URLSearchParams(text.trim().slice(START.length));
  const addresses = (values.get('at') ?? '').split(',').filter((at) => /^[\d.]+:\d+$/.test(at));
  const code = values.get('code') ?? '';
  return addresses.length && code ? { addresses, code } : null;
};

/** Finds the QR code in a photo or picture. */
export const readQrPicture = async (file: Blob): Promise<string | null> => {
  const { default: jsQR } = await import('jsqr');
  const picture = await createImageBitmap(file);
  // A phone's photo is much larger than needed, and a very large one is slow to search.
  for (const longest of [1000, 2000]) {
    const scale = Math.min(1, longest / Math.max(picture.width, picture.height));
    const canvas = document.createElement('canvas');
    canvas.width = Math.round(picture.width * scale);
    canvas.height = Math.round(picture.height * scale);
    const pen = canvas.getContext('2d');
    if (!pen) return null;
    pen.drawImage(picture, 0, 0, canvas.width, canvas.height);
    const { data } = pen.getImageData(0, 0, canvas.width, canvas.height);
    const found = jsQR(data, canvas.width, canvas.height);
    if (found?.data) return found.data;
  }
  return null;
};

/** The sync screen. A scanned link opens it, but I still press "Connect" myself. */
export const useSyncScreen = create<{ open: boolean; link: SyncLink | null }>(() => ({
  open: false,
  link: null,
}));

export const openSyncScreen = (link: SyncLink | null = null) =>
  useSyncScreen.setState({ open: true, link });
