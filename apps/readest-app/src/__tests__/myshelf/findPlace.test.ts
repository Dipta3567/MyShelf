// @vitest-environment jsdom
import { describe, expect, it, vi } from 'vitest';
import { findPlace, findRange } from '@/myshelf/reader/findPlace';
import type { FoliateView } from '@/types/view';

const page = (body: string) => new DOMParser().parseFromString(`<body>${body}</body>`, 'text/html');

describe('the exact place of a search result', () => {
  it('is found over the borders of tags, lines and paragraphs', () => {
    const doc = page('<h1>One</h1><p>The <b>sil</b>ver\n   lantern</p><p>was broken.</p>');
    expect(findRange(doc, 'One The ', 'silver lantern')?.toString()).toBe('silver\n   lantern');
    expect(findRange(doc, 'silver ', 'lantern was')?.toString()).toBe('lanternwas');
  });

  it('is the right one when the words occur twice', () => {
    const doc = page('<p>a red door and</p><p>a blue door</p>');
    const range = findRange(doc, 'blue ', 'door')!;
    expect(range.startContainer.nodeValue).toBe('a blue door');
    expect(range.startOffset).toBe(7);
  });

  it('works with Bangla', () => {
    const doc = page('<p>আমার সোনার বাংলা</p>');
    expect(findRange(doc, 'আমার ', 'সোনার')?.toString()).toBe('সোনার');
  });

  const view = (bodies: string[]) =>
    ({
      resolveNavigation: () => ({ index: 0 }),
      getCFI: vi.fn((i: number, range: Range) => `cfi-${i}-${range.toString()}`),
      book: { sections: bodies.map((b) => ({ createDocument: async () => page(b) })) },
    }) as unknown as FoliateView;

  it('may be in the next file of the same chapter', async () => {
    const at = await findPlace(view(['<p>x</p>', '<p>a gold ring</p>']), 'c1', '["a ","gold"]');
    expect(at).toBe('cfi-1-gold');
  });

  it('falls back to the start of the chapter', async () => {
    expect(await findPlace(view(['<p>x</p>']), 'c1', '["a","gold"]')).toBe('c1');
    vi.spyOn(console, 'warn').mockImplementation(() => {});
    expect(await findPlace(view(['<p>x</p>']), 'c1', 'broken')).toBe('c1');
  });
});
