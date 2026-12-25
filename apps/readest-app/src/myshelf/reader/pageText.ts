import { changeAddresses, tidyCss } from './remoteCss';

/**
 * Makes the text of a page harmless before anything turns it into a page.
 *
 * Chromium freezes for minutes, only from reading them, if some hundred rules or brackets stand
 * inside each other in a style: `p{p{p{…`, `:is(:is(:is(…`, `var(--a,var(--a,…`. That happens in
 * the moment the page is made, so cleaning the page afterwards is too late.
 *
 * Pages without such a style come back as they were, letter for letter.
 */
export const disarm = (text: string): string => {
  if (!/style|<!ENTITY|=/i.test(text)) return text;
  const plain = withoutTrickyNames(text);
  const open = openings(plain);
  if (open.length <= ENOUGH) return plain;
  return withoutDeepStyles(withoutDeepAttributes(plain, open));
};

/** Real styles stand five or six deep. Chromium starts to suffer at some hundred. */
const ENOUGH = 200;

/** Where a bracket opens, however it is written. */
const openings = (text: string): number[] => {
  const found: number[] = [];
  const bracket =
    /[({[]|&(?:#0*(?:40|91|123);?|#x0*(?:28|5b|7b);?|lpar;|lsqb;|lbrack;|lcub;|lbrace;)/gi;
  for (let next = bracket.exec(text); next; next = bracket.exec(text)) found.push(next.index);
  return found;
};

/** How many of the places are in front of `at`. */
const countBefore = (places: number[], at: number) => {
  let [low, high] = [0, places.length];
  while (low < high) {
    const middle = (low + high) >> 1;
    if (places[middle]! < at) low = middle + 1;
    else high = middle;
  }
  return low;
};

/**
 * A page can give names to pieces of text (`<!ENTITY dash "&#8212;">`) and use them everywhere. If
 * one of them could hide a tag or a bracket, no name counts, and the page shows them as text.
 */
const withoutTrickyNames = (text: string) => {
  const all = text.match(/<!ENTITY/g)?.length ?? 0;
  if (!all) return text;
  const simple = text.match(
    /<!ENTITY\s+[\w.:-]{1,80}\s+(?:"[^"<({[%]{0,200}"|'[^'<({[%]{0,200}')\s*>/g,
  );
  const hides = /&#(?:0*(?:37|38|40|60|91|123)|x0*(?:25|26|28|3c|5b|7b));/i;
  if (simple?.length === all && !simple.some((name) => hides.test(name))) return text;
  return text.replaceAll('<!ENTITY', '<!NOTHING');
};

/** Attributes that a browser reads as a style: `style` itself, and those of drawings. */
const STYLED =
  /(?:^|[\s"'/:])(?:style|color|cursor|direction|display|fill|filter|mask|opacity|overflow|stroke|transform|visibility|(?:alignment|baseline|clip|color|dominant|fill|flood|font|glyph|image|letter|lighting|marker|mask|paint|pointer|shape|stop|stroke|text|transform|unicode|vector|word|writing)-[a-z-]{1,40})$/i;

const withoutDeepAttributes = (text: string, open: number[]) => {
  let out = '';
  let done = 0;
  let space = -1;
  for (let at = text.indexOf('='); at >= 0; at = text.indexOf('=', at + 1)) {
    let begin = at + 1;
    while (/\s/.test(text[begin] ?? '')) begin++;
    let end: number;
    if (text[begin] === '"' || text[begin] === "'") {
      end = text.indexOf(text[begin]!, begin + 1);
      begin++;
    } else {
      if (space < begin) {
        const next = text.slice(begin).search(/[\s>]/);
        space = next < 0 ? text.length : begin + next;
      }
      end = space;
    }
    if (end < 0) end = text.length;
    if (countBefore(open, end) - countBefore(open, begin) <= ENOUGH) continue;
    if (begin < done || !STYLED.test(text.slice(Math.max(0, at - 90), at).trimEnd())) continue;
    out += text.slice(done, begin);
    done = end;
  }
  return out + text.slice(done);
};

/**
 * `noframes` is an element that a browser reads exactly like `style`, but does nothing with. So the
 * page is made with it, and only styles that are safe become styles again.
 */
const withoutDeepStyles = (text: string) => {
  if (!/<(?:[\w.-]{1,40}:)?style/i.test(text)) return text;
  const mark = 'data-was-style=""';
  const safe = text
    .replace(/<((?:[\w.-]{1,40}:)?)noframes(?![\w.:-])/gi, '<$1p')
    .replace(/<\/((?:[\w.-]{1,40}:)?)noframes(?![\w.:-])/gi, '</$1p')
    .replace(/<((?:[\w.-]{1,40}:)?)style(?![\w.:-])/gi, `<$1noframes ${mark}`)
    .replace(/<\/((?:[\w.-]{1,40}:)?)style(?![\w.:-])/gi, '</$1noframes');
  let doc = new DOMParser().parseFromString(safe, 'application/xhtml+xml');
  const isXml = !doc.querySelector('parsererror');
  if (!isXml) doc = new DOMParser().parseFromString(safe, 'text/html');
  let changed = false;
  for (const element of doc.querySelectorAll('[data-was-style]')) {
    const css = element.textContent ?? '';
    // A broken page may be repaired and read as XML later, where a code means its letter.
    const hides = !isXml && css.includes('&') && openings(css).length > ENOUGH;
    if (hides) element.textContent = '';
    else if (isTooMuch(css)) element.textContent = tidyCss(css);
    else continue;
    changed = true;
  }
  if (!changed) return text;
  const page = isXml ? new XMLSerializer().serializeToString(doc) : doc.documentElement.outerHTML;
  return page
    .replaceAll(`noframes ${mark}`, 'style')
    .replace(/<\/((?:[\w.-]{1,40}:)?)noframes>/gi, '</$1style>');
};

/** Deeper or longer than any real style sheet. */
export const isTooMuch = (css: string) => changeAddresses(css, () => undefined) !== css;
