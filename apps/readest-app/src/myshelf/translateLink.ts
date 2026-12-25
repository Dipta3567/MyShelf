import { getLocale } from '@/utils/misc';

// Windows and Android both open addresses of this length; much longer ones are
// cut off or refused by some browsers.
const MAX_URL_LENGTH = 8000;

/**
 * The Google Translate page for a selected text. MyShelf sends nothing itself:
 * the page opens in the user's browser after they press Translate.
 */
export const googleTranslateUrl = (text: string, targetLang?: string): string => {
  const target = (targetLang || getLocale()).toLowerCase();
  const lang = target.startsWith('zh') ? target : target.split('-')[0]!;
  const build = (value: string) =>
    `https://translate.google.com/?sl=auto&tl=${encodeURIComponent(lang)}&op=translate&text=${encodeURIComponent(value)}`;

  // Cut by whole characters, so a Bangla letter or emoji is never split.
  const letters = [...text.trim()];
  let url = build(letters.join(''));
  while (url.length > MAX_URL_LENGTH && letters.length > 1) {
    letters.length = Math.floor(letters.length * 0.8);
    url = build(letters.join(''));
  }
  return url;
};
