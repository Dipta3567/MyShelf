import { act, renderHook, waitFor } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { EMPTY_VIEW } from '@/myshelf/library/api';
import { usePages } from '@/myshelf/library/usePages';

const asked: number[] = [];
const answers: (() => void)[] = [];
let broken = false;
vi.mock('@/myshelf/library/api', async (original) => ({
  ...(await original<object>()),
  ask: (_what: string, { offset }: { offset: number }) => {
    asked.push(offset);
    return new Promise((ok, bad) =>
      answers.push(() =>
        broken ? bad(new Error('broken')) : ok({ total: 10_000, files: 10_000, rows: [offset] }),
      ),
    );
  },
}));
const answerAll = async () => {
  for (let i = 0; i < 20 && answers.length; i++)
    await act(async () => answers.splice(0).forEach((a) => a()));
};
beforeEach(() => {
  asked.length = answers.length = 0;
  broken = false;
});

describe('a long list', () => {
  it('leaves out what I passed while scrolling fast', async () => {
    const { result } = renderHook(() => usePages<number>('rows', EMPTY_VIEW, 1));
    await answerAll();
    for (let row = 100; row < 9000; row += 100) result.current.ensure(row, row + 30);
    result.current.ensure(9950, 9999);
    await answerAll();
    // The first one, the two that were on their way, and the place where I stopped.
    expect(asked).toEqual([0, 100, 200, 9900]);
    expect(result.current.get(9900)).toBe(9900);
  });

  it('loads again after a change in the library, and shows the old rows until then', async () => {
    const { result, rerender } = renderHook(({ v }) => usePages<number>('rows', EMPTY_VIEW, v), {
      initialProps: { v: 1 },
    });
    await answerAll();
    rerender({ v: 2 });
    await waitFor(() => expect(asked).toEqual([0, 0]));
    expect(result.current.get(0)).toBe(0);
    await answerAll();
  });

  it('does not ask in a circle when something is broken', async () => {
    broken = true;
    const { result } = renderHook(() => usePages<number>('rows', EMPTY_VIEW, 1));
    await answerAll();
    expect(asked).toEqual([0]);
    expect(result.current.error).toContain('broken');
    broken = false;
    result.current.ensure(0, 30);
    await answerAll();
    expect(result.current.error).toBe('');
  });
});
