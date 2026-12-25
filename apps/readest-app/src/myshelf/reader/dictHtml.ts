import createPurifier, { type DOMPurify } from 'dompurify';
import { withoutRemote } from './remoteCss';

/**
 * The text of a dictionary is shown in the app's own page, not in a frame like a book. Dictionaries
 * come from strangers too, so everything goes that could load something from another address, open
 * another page, change the look of the app or run. Links stay: they only work after a click.
 */

/** "Play this sound of the dictionary". `mdictProvider.ts` puts its own button in its place. */
const PLAYS_SOUND = /^\s*(?:return\s+)?v0r\.v\s*\(\s*this\s*,\s*['"][\w ./\\-]*['"]\s*\)\s*;?\s*$/;
/** Nothing, a place inside the dictionary, or a picture that is written out. */
const isInside = (address: string) =>
  /^data:image\/(?!svg)/i.test(address) ||
  (!/[\0-\u001f]/.test(address) &&
    !/^\s*(?:[a-z][a-z\d+.-]*:|[\\/]{2})/i.test(address) &&
    !/^\s*[\\/]\s*[\\/]/.test(address));

let purifier: DOMPurify | null = null;

const getPurifier = () => {
  if (purifier) return purifier;
  purifier = createPurifier(window);
  purifier.addHook('uponSanitizeElement', (node, { tagName }) => {
    if (tagName === 'style') node.textContent = withoutRemote(node.textContent ?? '');
  });
  purifier.addHook('uponSanitizeAttribute', (node, data) => {
    const { attrName, attrValue } = data;
    if (attrName === 'style') data.attrValue = withoutRemote(attrValue);
    else if (attrName === 'onclick') data.forceKeepAttr = PLAYS_SOUND.test(attrValue);
    else if (attrName === 'href' && node.nodeName.toLowerCase() === 'link')
      data.keepAttr = isInside(attrValue);
    else if (['src', 'poster', 'background', 'xlink:href'].includes(attrName))
      data.keepAttr = isInside(attrValue);
  });
  return purifier;
};

/**
 * `ownStyles`: the text is shown in a part of the page with styles of its own (a shadow root), so
 * its style rules cannot reach the app.
 */
export const dictHtml = (html: string, { ownStyles = false } = {}): DocumentFragment =>
  getPurifier().sanitize(html, {
    RETURN_DOM_FRAGMENT: true,
    // A text that begins with a style sheet keeps it.
    FORCE_BODY: true,
    USE_PROFILES: { html: true, mathMl: true, svg: true },
    ADD_TAGS: ownStyles ? ['link', 'style'] : [],
    ADD_ATTR: ['target'],
    // Only says what a link is for. Wiktionary writes "mw:WikiLink", which looks like an address.
    ADD_URI_SAFE_ATTR: ['rel'],
    FORBID_TAGS: [
      ...(ownStyles ? [] : ['link', 'style']),
      ...['form', 'input', 'button', 'select', 'textarea', 'dialog', 'video', 'image', 'use'],
      ...['animate', 'animatetransform', 'animatemotion', 'set', 'feimage', 'template', 'slot'],
    ],
    FORBID_ATTR: ['srcset', 'action', 'formaction', 'ping', 'autofocus', 'popover'],
    ALLOWED_URI_REGEXP:
      /^(?:(?:https?|mailto|sound|entry|bword|data):|[^a-z]|[a-z+.-]+(?:[^a-z+.\-:]|$))/i,
  });

/** Instead of `element.innerHTML = html`. Fixed things stay inside the element. */
export const showDictHtml = (
  element: HTMLElement,
  html: string,
  options?: { ownStyles: boolean },
) => {
  element.style.contain = 'content';
  element.replaceChildren(dictHtml(html, options));
};
