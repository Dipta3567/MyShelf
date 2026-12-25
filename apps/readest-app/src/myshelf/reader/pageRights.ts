/**
 * The page of a book never gets the right to run scripts, whatever is left in it.
 *
 * The reader package (foliate-js) asks for `allow-scripts`, because Safari needs it for clicks. The
 * web views of Windows and Android are both Chromium and do not. The scripts of the app itself
 * still reach the page. This is changed here, and not in the package, so the package stays as it is.
 */
const withoutScripts = (rights: string) =>
  rights
    .split(/\s+/)
    .filter((right) => right && right.toLowerCase() !== 'allow-scripts')
    .join(' ');

const MARK = Symbol.for('myshelf.pageRights');
type Marked = HTMLIFrameElement & { [MARK]?: boolean };

export const guardBookPages = () => {
  if (typeof HTMLIFrameElement === 'undefined') return;
  const frame = HTMLIFrameElement.prototype as Marked;
  if (frame[MARK]) return;
  frame[MARK] = true;
  const setAttribute = Element.prototype.setAttribute;
  frame.setAttribute = function (name: string, value: string) {
    const isSandbox = name.toLowerCase() === 'sandbox';
    setAttribute.call(this, name, isSandbox ? withoutScripts(String(value)) : value);
  };
};

guardBookPages();
