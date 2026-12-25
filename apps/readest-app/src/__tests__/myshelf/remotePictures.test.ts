import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const fetch = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/plugin-http', () => ({ fetch }));
vi.unmock('@/myshelf/network');

import { getNetworkPolicy, setNetworkPolicy } from '@/myshelf/network';
import {
  allowPictures,
  isPublicAddress,
  loadPictures,
  picturesAllowed,
} from '@/myshelf/reader/remotePictures';

const page = (body: string) => new DOMParser().parseFromString(`<body>${body}</body>`, 'text/html');
const answer = (type: string, status = 200, headers: Record<string, string> = {}) =>
  new Response(status === 200 ? new Uint8Array([1, 2, 3]) : null, {
    status,
    headers: { 'content-type': type, ...headers },
  });

describe('pictures from the internet in a book', () => {
  const before = getNetworkPolicy();
  beforeEach(() => fetch.mockReset());
  afterEach(() => setNetworkPolicy(before));

  it('are off for every book until I ask, and only for that book', () => {
    expect(picturesAllowed('a-1')).toBe(false);
    allowPictures('a-1');
    expect(picturesAllowed('a-1')).toBe(true);
    expect(picturesAllowed('b-1')).toBe(false);
  });

  it('are loaded into the page; pictures of the book itself stay as they are', async () => {
    fetch.mockImplementation(async () => answer('image/png'));
    const doc = page('<img src="https://example.com/a.png"><img src="blob:x/y"><p>text</p>');
    expect(await loadPictures(doc)).toEqual({ loaded: 1, failed: 0 });
    expect(fetch).toHaveBeenCalledTimes(1);
    const [first, second] = [...doc.querySelectorAll('img')];
    expect(first!.getAttribute('src')).toMatch(/^data:image\/png;base64,/);
    expect(second!.getAttribute('src')).toBe('blob:x/y');
  });

  it.each([
    'http://192.168.1.1/admin.png',
    'http://localhost/a.png',
    'http://127.0.0.1:8080/a.png',
    'http://[::1]/a.png',
    'http://[fe80::1]/a.png',
    'http://10.0.0.5/a.png',
    'http://172.20.0.1/a.png',
    'http://router/a.png',
    'http://printer.local/a.png',
    'http://0x7f000001/a.png',
    'file:///C:/a.png',
  ])('a book cannot reach my home network: %s', async (address) => {
    expect(isPublicAddress(address)).toBe(false);
    await loadPictures(page(`<img src="${address}">`));
    expect(fetch).not.toHaveBeenCalled();
  });

  it('a redirect to my home network is refused too', async () => {
    fetch.mockResolvedValueOnce(answer('', 302, { location: 'http://192.168.1.1/x.png' }));
    const doc = page('<img src="https://example.com/a.png">');
    expect(await loadPictures(doc)).toEqual({ loaded: 0, failed: 1 });
    expect(fetch).toHaveBeenCalledTimes(1);
  });

  it('only pictures are taken', async () => {
    fetch.mockResolvedValue(answer('text/html'));
    expect(await loadPictures(page('<img src="https://example.com/a">'))).toEqual({
      loaded: 0,
      failed: 1,
    });
  });

  it('nothing is loaded in offline mode', async () => {
    setNetworkPolicy({ ...before, offline: true });
    await expect(loadPictures(page('<img src="https://example.com/a.png">'))).rejects.toThrow();
    expect(fetch).not.toHaveBeenCalled();
  });
});
