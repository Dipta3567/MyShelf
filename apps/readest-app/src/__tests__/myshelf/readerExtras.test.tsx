import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import tinycolor from 'tinycolor2';
import { BANGLA_FONTS, mountOwnFonts } from '@/myshelf/reader/fonts';
import { speedOf, withSpeed } from '@/myshelf/reader/speed';
import { isUsable, tapAction, type TapZones, USUAL_ZONES } from '@/myshelf/reader/tapZones';
import TapZonesRow from '@/myshelf/reader/TapZonesRow';
import { themes } from '@/styles/themes';

vi.mock('@/hooks/useTranslation', () => ({ useTranslation: () => (key: string) => key }));

afterEach(cleanup);

describe('own tap zones', () => {
  const zones: TapZones = [
    'menu',
    'none',
    'next',
    'previous',
    'next',
    'next',
    'previous',
    'none',
    'next',
  ];

  it('finds the part of the page', () => {
    expect(tapAction(zones, 0, 0)).toBe('menu');
    expect(tapAction(zones, 0.5, 0.1)).toBe('none');
    expect(tapAction(zones, 0.5, 0.5)).toBe('next');
    expect(tapAction(zones, 0.1, 0.9)).toBe('previous');
  });

  it('counts the outer edge, and a tap a little outside, as the last part', () => {
    expect(tapAction(zones, 1, 1)).toBe('next');
    expect(tapAction(zones, -0.01, -0.01)).toBe('menu');
  });

  it('needs one part for the menu', () => {
    expect(isUsable(USUAL_ZONES)).toBe(true);
    expect(isUsable(null)).toBe(false);
    expect(isUsable(zones.map(() => 'next' as const))).toBe(false);
  });

  it('never takes the last menu part away', () => {
    const onChange = vi.fn();
    render(<TapZonesRow zones={zones} onChange={onChange} />);
    const button = screen.getByRole('button', { name: 'Top left: Menu' });
    fireEvent.click(button);
    expect(onChange).not.toHaveBeenCalled();
    fireEvent.click(screen.getByRole('button', { name: 'Center: Next Page' }));
    expect(onChange.mock.calls[0]![0][4]).toBe('menu');
  });
});

describe('speech speed for each voice', () => {
  it('remembers one speed for each voice', () => {
    const rates = withSpeed({ ttsRate: 1, ttsRates: { a: 2 } }, 'b', 0.5);
    expect(speedOf({ ttsRate: 1, ttsRates: rates }, 'a')).toBe(2);
    expect(speedOf({ ttsRate: 1, ttsRates: rates }, 'b')).toBe(0.5);
    expect(speedOf({ ttsRate: 1.3, ttsRates: rates }, 'new')).toBe(1.3);
  });
});

describe('fonts in the app', () => {
  const folder = join(process.cwd(), 'public/fonts/books');
  const css = readFileSync(join(folder, 'books.css'), 'utf-8');

  it('has every file that the style sheet names, and nothing from the internet', () => {
    const files = [...css.matchAll(/url\(\.\/([^)]+)\)/g)].map((found) => found[1]!);
    expect(files.length).toBeGreaterThan(60);
    for (const file of files) expect(existsSync(join(folder, file)), file).toBe(true);
    expect(css).not.toContain('http');
  });

  it('has the Bangla fonts, OpenDyslexic and the default fonts', () => {
    for (const name of [...BANGLA_FONTS.slice(0, 2), 'OpenDyslexic', 'Bitter', 'Roboto']) {
      expect(css).toContain(`font-family: '${name}'`);
    }
  });

  it('is added to a page once', () => {
    const page = document.implementation.createHTMLDocument();
    mountOwnFonts(page);
    mountOwnFonts(page);
    expect(page.querySelectorAll('link')).toHaveLength(1);
  });
});

describe('themes', () => {
  it.each(['twilight', 'console'])('%s is easy to read', (name) => {
    const { colors } = themes.find((theme) => theme.name === name)!;
    for (const palette of [colors.light, colors.dark]) {
      expect(
        tinycolor.readability(palette['base-content'], palette['base-100']),
      ).toBeGreaterThanOrEqual(7);
    }
  });
});
