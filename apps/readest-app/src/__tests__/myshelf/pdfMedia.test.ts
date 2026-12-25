import { beforeEach, describe, expect, it, vi } from 'vitest';
import {
  cutName,
  cutSides,
  half,
  printedArea,
  samplePages,
  shownPages,
} from '@/myshelf/pdf/layout';
import { addPlayers, type ListedMedium, placeOnPage } from '@/myshelf/pdf/media';

vi.mock('@tauri-apps/api/core', () => ({
  convertFileSrc: (path: string) => `asset://${path}`,
  invoke: vi.fn(),
}));

it('names each way to cut the pages differently', () => {
  const margins = { top: 5, right: 0, bottom: 5, left: 10 };
  expect(cutName({ crop: 'off', margins, split: false })).toBe('');
  expect(cutName({ crop: 'auto', margins, split: true })).toBe('_auto_split');
  expect(cutName({ crop: 'own', margins, split: false })).toBe('_own-5-0-5-10');
});

describe('where a film lies on the page', () => {
  it('follows the visible area and the rotation', () => {
    const area = [100, 500, 300, 700] as [number, number, number, number];
    const page = [0, 0, 400, 1000] as [number, number, number, number];
    expect(placeOnPage(area, page, 0)).toEqual({ left: 25, top: 30, width: 50, height: 20 });
    // Turned by 90 degrees, the top of the page is on the right.
    const turned = placeOnPage(area, page, 90)!;
    expect(turned.left).toBeCloseTo(50);
    expect(turned.top).toBeCloseTo(25);
    expect([turned.width, turned.height]).toEqual([20, 50]);
    expect(placeOnPage(area, half(page, 0, 0), 0)).toMatchObject({ left: 50, width: 50 });
    expect(placeOnPage([0, 0, 50, 50], half(page, 1, 0), 0)).toBeNull();
  });
});

describe('page cuts', () => {
  it('cuts the side that I see, also on a turned page', () => {
    expect(cutSides([0, 0, 100, 200], [0.1, 0, 0, 0], 0)).toEqual([0, 0, 100, 180]);
    // At 90 degrees, the left side of the page is seen at the top.
    expect(cutSides([0, 0, 100, 200], [0.1, 0, 0, 0], 90)).toEqual([10, 0, 100, 200]);
  });
  it('finds print on coloured paper, and nothing on an empty page', () => {
    const [w, h] = [20, 10];
    const pixels = new Uint8ClampedArray(w * h * 4).fill(230);
    expect(printedArea(pixels, w, h)).toBeNull();
    pixels.fill(0, (4 * w + 6) * 4, (4 * w + 9) * 4);
    expect(printedArea(pixels, w, h)).toEqual([6, 4, 9, 5]);
  });
  it('looks at odd and even pages', () => {
    const pages = samplePages(300);
    expect(pages.length).toBe(10);
    expect(Math.max(...pages)).toBeLessThanOrEqual(300);
    expect(pages.filter((p) => p % 2 === 0).length).toBe(5);
    expect(samplePages(3)).toEqual([1, 2, 3]);
  });
  it('shows the right half first in a book that is read from right to left', () => {
    expect(shownPages([false, true], true)).toEqual([
      { page: 1, half: null },
      { page: 2, half: 1 },
      { page: 2, half: 0 },
    ]);
  });
});

describe('players', () => {
  const words = {
    play: 'Play',
    save: 'Save',
    close: 'Close',
    flash: 'no flash',
    missing: (name: string) => `missing ${name}`,
    cannotPlay: 'cannot play',
  };
  const medium = (change: Partial<ListedMedium>): ListedMedium => ({
    number: 0,
    page: 0,
    area: [0, 0, 1, 1],
    name: 'a.mp4',
    kind: 'video',
    ending: 'mp4',
    place: 'inside',
    ...change,
  });
  const at = { left: 0, top: 0, width: 50, height: 50 };
  const show = (change: Partial<ListedMedium>) => {
    const take = vi.fn(async () => 'C:/media/1.mp4');
    const save = vi.fn();
    addPlayers(document, [{ medium: medium(change), at }], words, take, save);
    const press = () => document.querySelector<HTMLButtonElement>('.myshelf-media-play')!.click();
    return { take, save, press };
  };
  beforeEach(() => {
    document.body.innerHTML = '';
    vi.spyOn(HTMLMediaElement.prototype, 'play').mockResolvedValue();
  });

  it('copies and plays nothing before I press the button', async () => {
    const { take, save, press } = show({});
    expect(take).not.toHaveBeenCalled();
    expect(document.querySelector('video')).toBeNull();
    press();
    await vi.waitFor(() => expect(document.querySelector('video')).not.toBeNull());
    expect(document.querySelector('video')!.src).toContain('1.mp4');
    const [saveButton, closeButton] = document.querySelectorAll<HTMLButtonElement>(
      '.myshelf-media-bar button',
    );
    saveButton!.click();
    expect(save).toHaveBeenCalledWith('C:/media/1.mp4', 'a.mp4');
    closeButton!.click();
    expect(document.querySelector('video')).toBeNull();
  });

  it('says why a Flash film or a missing file does not play', () => {
    const flash = show({ kind: 'flash' });
    flash.press();
    expect(document.querySelector('[role=alert]')!.textContent).toBe('no flash');
    expect(flash.take).not.toHaveBeenCalled();
    document.body.innerHTML = '';
    const missing = show({ place: 'missing', name: 'gone.mp4' });
    missing.press();
    expect(document.querySelector('[role=alert]')!.textContent).toBe('missing gone.mp4');
  });
});
