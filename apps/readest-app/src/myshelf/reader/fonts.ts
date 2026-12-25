/** Fonts that are part of the app, so that books look the same without the internet. */
export const BANGLA_FONTS = ['Noto Serif Bengali', 'Noto Sans Bengali', 'Nirmala UI'];
export const DEFAULT_BANGLA_FONT = 'Noto Serif Bengali';

export const FONTS_CSS = '/fonts/books/books.css';

/** A page of a book has its own document, which knows nothing of the app's style sheets. */
export const mountOwnFonts = (page: Document) => {
  if (!page.head || page.querySelector('link[data-own-fonts]')) return;
  const link = page.createElement('link');
  link.rel = 'stylesheet';
  // A page has a blob: address, so the full address is needed.
  link.href = new URL(FONTS_CSS, window.location.origin).href;
  link.dataset['ownFonts'] = 'true';
  page.head.appendChild(link);
};
