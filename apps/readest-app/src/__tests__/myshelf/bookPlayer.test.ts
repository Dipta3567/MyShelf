import { describe, expect, it } from 'vitest';
import { getBookPlayer, mediaFilename } from '@/myshelf/reader/bookPlayer';

describe('film and sound of an EPUB', () => {
  it('finds the player that was clicked', async () => {
    document.body.innerHTML =
      '<p>text</p><video src="data:video/webm;base64,AAEC"></video><audio src="https://example.com/a.mp3"></audio>';
    const read = getBookPlayer(document.querySelector('video'));
    const blob = await read!();
    expect(blob.type).toBe('video/webm');
    expect(new Uint8Array(await blob.arrayBuffer())).toEqual(new Uint8Array([0, 1, 2]));
    expect(getBookPlayer(document.querySelector('p'))).toBeNull();
    expect(getBookPlayer(document.querySelector('audio')), 'nothing from the web').toBeNull();
  });

  it('names the file by what it is', () => {
    expect(mediaFilename('video/mp4; codecs="avc1"')).toBe('film.mp4');
    expect(mediaFilename('audio/mpeg')).toBe('sound.mp3');
    expect(mediaFilename('')).toBe('film.bin');
  });
});
