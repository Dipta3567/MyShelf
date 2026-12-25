import { isRemote, withoutRemote } from './remoteCss';

/**
 * Takes out of a cleaned page what the cleaning itself (DOMPurify) allows:
 * - `<meta http-equiv="refresh">`, which loads another page instead of the book
 * - style sheets from the internet
 * - pictures and sounds from this computer or the home network. The app itself answers on
 *   addresses like http://asset.localhost, and Windows would even ask a foreign computer there.
 *
 * Pictures with a normal internet address stay in the text, because the menu can load them. The
 * rules of the app (CSP) block them until then.
 */
export const withoutDangers = (page: Element) => {
  for (const element of [page, ...page.querySelectorAll('*')]) {
    const kind = element.localName.toLowerCase();
    if (kind === 'meta') {
      const does = element.getAttribute('http-equiv');
      if (does !== null && does.trim().toLowerCase() !== 'content-type') element.remove();
      // The text is no longer in the old alphabet. Another name for it could give it another meaning.
      else if (does !== null) element.setAttribute('content', 'text/html; charset=utf-8');
      if (element.hasAttribute('charset')) element.setAttribute('charset', 'utf-8');
      continue;
    }
    if (kind === 'link' && isRemote(element.getAttribute('href') ?? '')) {
      element.remove();
      continue;
    }
    if (kind === 'style') element.textContent = withoutRemote(element.textContent ?? '');
    // A link only leads somewhere after a click, and the app shows the address first.
    const isLink = kind === 'a' || kind === 'area';
    for (const attribute of [...element.attributes]) {
      const name = attribute.localName.toLowerCase();
      if (STYLE.has(name) || /url\(/i.test(attribute.value)) {
        const clean = withoutRemote(attribute.value);
        if (clean !== attribute.value) attribute.value = clean;
      } else if (!isLink && LOADS.has(name) && leadsInside(name, attribute.value))
        element.removeAttributeNode(attribute);
    }
  }
};

/** Attributes of drawings that are read like a style rule, so an address can hide in codes there. */
const STYLE = new Set(
  'style fill stroke filter mask clip-path cursor marker marker-start marker-mid marker-end'.split(
    ' ',
  ),
);

const LOADS = new Set(['src', 'href', 'srcset', 'poster', 'data', 'background', 'longdesc']);

const leadsInside = (name: string, value: string) =>
  (name === 'srcset' ? value.split(/[\s,]+/) : [value]).some(isInsideAddress);

/** True for this computer, the home network and shared folders, however they are written. */
export const isInsideAddress = (address: string): boolean => {
  const plain = address.trim();
  if (/^(?:blob|data):/i.test(plain) || !/[\\/:]/.test(plain)) return false;
  // Only addresses that name a computer are of interest. Files of the book have none.
  const nobody = 'nobody.invalid';
  if (!URL.canParse(plain, `http://${nobody}/`)) return true;
  const { protocol, hostname } = new URL(plain, `http://${nobody}/`);
  if (hostname === nobody) return plain.includes('\\\\');
  if (protocol !== 'http:' && protocol !== 'https:') return true;
  return (
    hostname.startsWith('[') ||
    /^[\d.]+$/.test(hostname) ||
    !hostname.includes('.') ||
    /\.(?:local|localhost|lan|home|internal|arpa)\.?$/i.test(hostname)
  );
};
