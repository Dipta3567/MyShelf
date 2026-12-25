import { encode } from 'uqr';
import { describe, expect, it } from 'vitest';
import { readQrPicture, readSyncLink, toSyncLink } from '@/myshelf/sync/link';

const link = { addresses: ['192.168.0.7:50123'], code: 'ABCDE-12345-FGHJK-6789M' };

/** A photo of a screen: the code is small, turned a little, on a grey background. */
const photo = async (text: string | null, turn: number, width: number) => {
  const canvas = new OffscreenCanvas(width, Math.round(width * 0.75));
  const pen = canvas.getContext('2d')!;
  pen.fillStyle = '#8a8f94';
  pen.fillRect(0, 0, canvas.width, canvas.height);
  if (text) {
    const { data, size } = encode(text, { ecc: 'M', border: 4 });
    const dot = (canvas.height * 0.55) / size;
    pen.translate(canvas.width / 2, canvas.height / 2);
    pen.rotate((turn * Math.PI) / 180);
    pen.translate((-size * dot) / 2, (-size * dot) / 2);
    pen.fillStyle = '#f4f4f0';
    pen.fillRect(0, 0, size * dot, size * dot);
    pen.fillStyle = '#1c1c1c';
    data.forEach((row, y) =>
      row.forEach((dark, x) => {
        if (dark) pen.fillRect(x * dot, y * dot, dot + 0.5, dot + 0.5);
      }),
    );
  }
  return canvas.convertToBlob({ type: 'image/jpeg', quality: 0.8 });
};

describe('photo of the QR code', () => {
  it.each([
    [0, 800],
    [7, 1600],
    [90, 4000],
  ])('is read when turned by %i degrees, %i dots wide', async (turn, width) => {
    const found = await readQrPicture(await photo(toSyncLink(link), turn, width));
    expect(readSyncLink(found ?? '')).toEqual(link);
  });

  it('says so when there is no code', async () => {
    expect(await readQrPicture(await photo(null, 0, 800))).toBeNull();
  });
});
