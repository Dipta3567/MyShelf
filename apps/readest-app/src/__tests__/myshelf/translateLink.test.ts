import { describe, expect, it } from 'vitest';
import { googleTranslateUrl } from '@/myshelf/translateLink';

describe('googleTranslateUrl', () => {
  it('puts the text and target language in a Google Translate address', () => {
    const url = new URL(googleTranslateUrl(' a & b? ', 'bn-BD'));
    expect(url.origin).toBe('https://translate.google.com');
    expect(url.searchParams.get('text')).toBe('a & b?');
    expect(url.searchParams.get('tl')).toBe('bn');
  });

  it('shortens a very long Bangla text without breaking a letter', () => {
    const url = googleTranslateUrl('বাংলা '.repeat(3000), 'en');
    expect(url.length).toBeLessThanOrEqual(8000);
    expect(new URL(url).searchParams.get('text')).not.toContain('\uFFFD');
  });
});
