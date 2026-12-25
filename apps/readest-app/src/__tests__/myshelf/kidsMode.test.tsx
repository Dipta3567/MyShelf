import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { row } from './row';

const { ask, read } = vi.hoisted(() => ({ ask: vi.fn(), read: vi.fn() }));
vi.mock('@/myshelf/library/api', async (original) => ({
  ...(await original<typeof import('@/myshelf/library/api')>()),
  ask,
}));
vi.mock('@/myshelf/library/actions', () => ({ useLibraryActions: () => ({ read }) }));
vi.mock('@/myshelf/library/parts', async (original) => ({
  ...(await original<typeof import('@/myshelf/library/parts')>()),
  Cover: () => <span />,
}));
vi.mock('@/hooks/useTranslation', () => ({
  useTranslation: () => (text: string, values?: Record<string, unknown>) =>
    text.replace(/\{\{(\w+)\}\}/g, (_, name: string) => String(values?.[name])),
}));
vi.mock('@/components/Dialog', () => ({
  default: ({ children }: { children: React.ReactNode }) => <div>{children}</div>,
}));

import { KidsScreen, kidsView } from '@/myshelf/library/KidsScreen';
import { useLibraryScreen } from '@/myshelf/library/store';

beforeEach(() => {
  ask.mockImplementation(async (what: string) =>
    what === 'rows' ? { rows: [row({ title: 'Moon' })], total: 1, files: 1 } : null,
  );
  useLibraryScreen.setState({ kids: true });
});
afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

const answerSum = (change: number) => {
  const sum = screen.getByText(/how much is/).textContent!.match(/(\d+) × (\d+)/)!;
  const field = screen.getByRole('textbox');
  fireEvent.change(field, { target: { value: String(Number(sum[1]) * Number(sum[2]) + change) } });
  fireEvent.submit(field.closest('form')!);
};

describe('kids mode', () => {
  it('asks only for books of the collection and opens one with a click', async () => {
    render(<KidsScreen />);
    fireEvent.click(await screen.findByText('Moon'));
    expect(read).toHaveBeenCalledWith([row({ title: 'Moon' }).file]);
    expect(ask).toHaveBeenCalledWith('rows', { view: kidsView(), offset: 0, limit: 500 });
  });

  it('is left only with the right answer', async () => {
    render(<KidsScreen />);
    fireEvent.click(screen.getByRole('button', { name: 'Leave kids mode' }));
    answerSum(1);
    await screen.findByRole('alert');
    expect(useLibraryScreen.getState().kids).toBe(true);
    answerSum(0);
    await waitFor(() => expect(useLibraryScreen.getState().kids).toBe(false));
    expect(ask).toHaveBeenCalledWith('set_setting', { key: 'kids', value: '' });
  });
});
