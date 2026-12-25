/**
 * Takes addresses of the internet and of other computers out of a style sheet, so that opening a
 * book or using my own CSS never tells anyone what I read. Files of the book stay.
 *
 * It reads the text as a browser does (CSS Syntax Level 3): comments, texts in quotes, names with
 * letters written as codes. Looking for patterns is not enough, because there is always another
 * way to write the same thing. It goes over the text once: a style sheet can be made to hurt.
 */
export const withoutRemote = (css: string): string => {
  if (css.length < 1000 && !/["'\\]|url\(/i.test(css)) return css;
  return changeAddresses(css, (address, use) => {
    // The name of a language of tags looks like an address, but nothing is ever loaded from it.
    if (use === 'name') return undefined;
    if (use === 'text') return leadsAway(address) ? '' : undefined;
    if (!isRemote(address)) return undefined;
    return use === 'import' ? 'data:text/css,' : NOTHING;
  });
};

/** An empty address would mean the page itself. */
const NOTHING = 'data:,';

/** What a text in quotes or an address in `url()` is for. */
export type AddressUse = 'url' | 'import' | 'image' | 'text' | 'name';

interface Piece {
  /** The place behind it. */
  end: number;
  /** What it says, with all codes turned into letters. */
  value: string;
}

const isNewline = (letter: string | undefined) =>
  letter === '\n' || letter === '\r' || letter === '\f';
const isSpace = (letter: string | undefined) =>
  letter === ' ' || letter === '\t' || isNewline(letter);
const skipSpaces = (css: string, at: number) => {
  let end = at;
  while (isSpace(css[end])) end++;
  return end;
};

/** A letter written as a code, for example "\69 ". `at` is the place of the backslash. */
const readCode = (css: string, at: number): Piece => {
  const next = at + 1;
  if (next >= css.length) return { end: next, value: '\uFFFD' };
  const hex = /^[\da-f]{1,6}/i.exec(css.slice(next, next + 6))?.[0];
  if (!hex) {
    const value = String.fromCodePoint(css.codePointAt(next)!);
    return { end: next + value.length, value };
  }
  let end = next + hex.length;
  if (css[end] === '\r' && css[end + 1] === '\n') end += 2;
  else if (isSpace(css[end])) end++;
  const code = Number.parseInt(hex, 16);
  const known = code > 0 && code <= 0x10ffff && !(code >= 0xd800 && code <= 0xdfff);
  return { end, value: known ? String.fromCodePoint(code) : '\uFFFD' };
};

const NAME = /[-\w\0\u0080-\uffff]+/y;
const readName = (css: string, at: number): Piece => {
  let end = at;
  let value = '';
  for (;;) {
    NAME.lastIndex = end;
    const plain = NAME.exec(css)?.[0];
    if (plain) {
      value += plain;
      end += plain.length;
    } else if (css[end] === '\\' && !isNewline(css[end + 1])) {
      const code = readCode(css, end);
      value += code.value;
      end = code.end;
    } else return { end, value };
  }
};

const PLAIN_TEXT = /[^\\"'\n\r\f]+/y;
/** A text in quotes. A line break ends it, and what follows counts again. */
const readText = (css: string, at: number): Piece => {
  const quote = css[at];
  let end = at + 1;
  let value = '';
  while (end < css.length) {
    PLAIN_TEXT.lastIndex = end;
    const plain = PLAIN_TEXT.exec(css)?.[0];
    if (plain) {
      value += plain;
      end += plain.length;
    } else if (css[end] === quote) return { end: end + 1, value };
    else if (isNewline(css[end])) return { end, value };
    else if (css[end] !== '\\') value += css[end++];
    else if (css[end + 1] === '\r' && css[end + 2] === '\n') end += 3;
    else if (isNewline(css[end + 1])) end += 2;
    else {
      const code = readCode(css, end);
      value += code.value;
      end = code.end;
    }
  }
  return { end, value };
};

/** An address without quotes, up to its bracket. */
const readBareAddress = (css: string, at: number): Piece => {
  let close = css.indexOf(')', at);
  if (close < 0) close = css.length;
  const plain = css.slice(at, close);
  if (!plain.includes('\\')) return { end: Math.min(close + 1, css.length), value: plain.trim() };
  let end = at;
  let value = '';
  while (end < css.length && css[end] !== ')') {
    if (css[end] === '\\' && !isNewline(css[end + 1])) {
      const code = readCode(css, end);
      value += code.value;
      end = code.end;
    } else value += css[end++];
  }
  return { end: Math.min(end + 1, css.length), value: value.trim() };
};

const TAKES_TEXT = /(?:^|-)(?:image-set|image|src)$/;
/** `url(` is taken apart too, so that nobody takes it for an address by mistake. */
const quoted = (address: string) =>
  `"${address
    .replace(/["\\\n\r\f]/g, (letter) => `\\${letter.charCodeAt(0).toString(16)} `)
    .replace(/(url)\(/gi, '$1\\28 ')}"`;

/**
 * No real style sheet goes beyond these, but one that is made to hurt does. The rest of the sheet
 * is left out then. Browsers and the patterns of the reader need hours for such texts.
 */
const LIMIT = { depth: 50, rule: 20_000, comment: 10_000, gap: 30 };
const LONG_GAP = /\s{30}/;
/** A mark for old Duokan books. As a part of a picture it only makes a pattern slow. */
const SLOW_MARK = /duokan-bleed/i;

/** Asks `change` about every address and every text in quotes. `undefined` leaves it as it is. */
export const changeAddresses = (
  css: string,
  change: (address: string, use: AddressUse) => string | undefined,
  dropComments = false,
): string => {
  let out = '';
  let done = 0;
  const put = (from: number, to: number, text: string) => {
    out += css.slice(done, from) + text;
    done = to;
  };
  /** For every open bracket: does it take addresses in quotes? */
  const brackets: boolean[] = [];
  let images = 0;
  let depth = 0;
  let rule = '';
  /** Where the current rule began. Long pictures in `data:` and long comments do not count. */
  let begin = 0;
  const meaning = (otherwise: AddressUse): AddressUse =>
    rule === 'import' ? 'import' : rule === 'namespace' ? 'name' : otherwise;

  let at = 0;
  while (at < css.length) {
    if (depth > LIMIT.depth || at - begin > LIMIT.rule) return out + css.slice(done, at);
    const letter = css[at]!;
    if (isSpace(letter)) {
      const end = skipSpaces(css, at);
      if (end - at >= LIMIT.gap) {
        put(at, end, '\n');
        begin += end - at;
      }
      at = end;
    } else if (letter === '/' && css[at + 1] === '*') {
      const close = css.indexOf('*/', at + 2);
      const end = close < 0 ? css.length : close + 2;
      const tooLong = end - at > LIMIT.comment;
      if (dropComments || tooLong) put(at, end, '/**/');
      if (tooLong) begin += end - at;
      at = end;
    } else if (letter === '"' || letter === "'") {
      const { end, value } = readText(css, at);
      const next = change(value, meaning(images > 0 ? 'image' : 'text'));
      if (next !== undefined) put(at, end, quoted(next));
      if (rule === 'import') rule = '';
      at = end;
    } else if (letter === '@') {
      const { end, value } = readName(css, at + 1);
      rule = value.toLowerCase();
      at = Math.max(end, at + 1);
    } else if (letter === '(') {
      brackets.push(false);
      depth++;
      at++;
    } else if (letter === ')') {
      if (brackets.pop()) images--;
      depth = Math.max(0, depth - 1);
      at++;
    } else if (letter === ';' || letter === '{' || letter === '}') {
      // An address comes first in its rule, so "import" only ends here if there was none.
      if (rule !== 'import' || letter !== ';' || brackets.length === 0) rule = '';
      if (letter === '{') depth++;
      if (letter === '}') depth = Math.max(0, depth - 1);
      at++;
      begin = at;
    } else {
      const { end, value } = readName(css, at);
      if (end === at) {
        at++;
        continue;
      }
      if (css[end] !== '(') {
        at = end;
        continue;
      }
      const name = value.toLowerCase();
      const inside = skipSpaces(css, end + 1);
      if (name !== 'url') {
        const takesText = TAKES_TEXT.test(name);
        brackets.push(takesText);
        depth++;
        if (takesText) images++;
        at = end + 1;
        continue;
      }
      const hasQuotes = css[inside] === '"' || css[inside] === "'";
      const address = hasQuotes ? readText(css, inside) : readBareAddress(css, inside);
      const slow = SLOW_MARK.test(address.value) || LONG_GAP.test(address.value);
      const next = slow ? NOTHING : change(address.value, meaning('url'));
      if (next !== undefined) put(at, address.end, `url(${quoted(next)}${hasQuotes ? '' : ')'}`);
      if (rule === 'import') rule = '';
      if (hasQuotes) {
        brackets.push(false);
        depth++;
      }
      if (/^data:/i.test(address.value)) begin += address.end - at;
      at = address.end;
    }
  }
  return out + css.slice(done);
};

/**
 * Writes every address as `url("…")`, with nothing in it that needs care, so that the
 * reader package finds it quickly.
 */
export const tidyCss = (css: string): string =>
  changeAddresses(
    css,
    (address, use) => (use === 'text' || use === 'image' ? address : plainAddress(address)),
    true,
  );

/** An address without spaces, quotes and brackets. They mean the same when written as codes. */
const plainAddress = (address: string) =>
  (address.trim() || NOTHING).replace(
    /[\s"'()\\]/g,
    (letter) => `%${letter.charCodeAt(0).toString(16).padStart(2, '0')}`,
  );

/** Enough to see where an address leads. Pictures inside a style sheet can be megabytes long. */
const ENOUGH = 64;

/** Files of the book have an address that begins with "blob:", or they are written out in "data:". */
export const isRemote = (address: string): boolean => {
  const start = address.search(/[^\u0000-\u0020"']/);
  if (start < 0) return false;
  const head = address.slice(start, start + ENOUGH);
  if (/^(?:blob|data):/i.test(head)) return false;
  // The web view leaves out tabs and line breaks, so "ht<tab>tps:" would work. No file needs them.
  // A bracket in front of an address is a mistake that a browser ignores. It goes too, to be sure.
  return (
    /[\\\t\n\r]/.test(head) ||
    /^(?:[a-z][a-z\d+.-]*:|\/\/)/i.test(head) ||
    /\(.*(?::|\/\/)/.test(head)
  );
};

/**
 * For a text that is only shown, normally. But a style sheet can keep a text under a name and use
 * it as an address somewhere else, so it goes too if it is clearly the address of a computer.
 */
const leadsAway = (text: string) =>
  /^[\0- ]*(?:(?:https?|ftp|wss?|file|asset|rangefile|ipc|tauri):|[a-z][a-z\d+.-]*:[\\/]{2}|[\\/]{2}[\w[%])/i.test(
    text.slice(0, 4 * ENOUGH).replace(/[\t\n\r]/g, ''),
  );
