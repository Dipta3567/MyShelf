import type { FoliateView } from '@/types/view';

/** Text without any spaces, and where each of its letters stands in the document. */
const lettersOf = (doc: Document) => {
  const nodes: { node: Text; from: number }[] = [];
  let text = '';
  const walker = doc.createTreeWalker(doc.body ?? doc.documentElement, NodeFilter.SHOW_TEXT);
  for (let node = walker.nextNode(); node; node = walker.nextNode()) {
    if (node.parentElement?.closest('script, style')) continue;
    nodes.push({ node: node as Text, from: text.length });
    text += (node.nodeValue ?? '').replace(/\s+/g, '');
  }
  const at = (position: number, end: boolean): [Text, number] | null => {
    const wanted = end ? position - 1 : position;
    const part = nodes.findLast((n) => n.from <= wanted);
    if (!part) return null;
    let left = wanted - part.from;
    const value = part.node.data;
    for (let i = 0; i < value.length; i++) {
      if (/\s/.test(value[i]!)) continue;
      if (left-- === 0) return [part.node, end ? i + 1 : i];
    }
    return null;
  };
  return { text: text.toLowerCase(), at };
};

export const findRange = (doc: Document, before: string, found: string): Range | null => {
  const plain = (text: string) => text.replace(/\s+/g, '').toLowerCase();
  const { text, at } = lettersOf(doc);
  const [lead, words] = [plain(before), plain(found)];
  if (!words) return null;
  // With the words before it, the same place is found even if the words occur often.
  const exact = lead ? text.indexOf(lead + words) : -1;
  const start = exact >= 0 ? exact + lead.length : text.indexOf(words);
  if (start < 0 || (exact < 0 && lead)) return null;
  const [from, to] = [at(start, false), at(start + words.length, true)];
  if (!from || !to) return null;
  const range = doc.createRange();
  range.setStart(...from);
  range.setEnd(...to);
  return range;
};

/** A chapter can go over several files of an EPUB. No chapter needs more than this. */
const MOST_SECTIONS = 12;

/** The exact address of a search result. If the words are not there, the start of its chapter. */
export const findPlace = async (
  view: FoliateView,
  chapter: string,
  find: string,
): Promise<string> => {
  try {
    const [before = '', found = ''] = JSON.parse(find) as string[];
    const start = view.resolveNavigation(chapter)?.index ?? 0;
    const sections = view.book.sections ?? [];
    for (let i = start; i < Math.min(sections.length, start + MOST_SECTIONS); i++) {
      const range = findRange(await sections[i]!.createDocument(), before, found);
      if (range) return view.getCFI(i, range);
    }
  } catch (error) {
    console.warn('The exact place was not found, so the chapter opens:', error);
  }
  return chapter;
};
