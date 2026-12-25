import { describe, expect, it } from 'vitest';
import type { BookNote } from '@/types/book';
import { filterNotebook, type NotedBook, toItem, toMarkdown } from '@/myshelf/library/notebook';

const note = (patch: Partial<BookNote>) =>
  ({
    id: 'n',
    type: 'annotation',
    cfi: 'epubcfi(/6/4)',
    note: '',
    updatedAt: 7,
    ...patch,
  }) as BookNote;
const books: NotedBook[] = [
  {
    key: 'k',
    title: 'Winter *Light*',
    author: 'Ada',
    row: null,
    items: [
      toItem(note({ id: 'a', text: 'The sea was calm\nand grey', color: 'red' })),
      toItem(note({ id: 'b', text: 'Moon', note: 'Remember this_one' })),
      toItem(note({ id: 'c', type: 'bookmark', page: 12 })),
    ],
  },
  { key: 'l', title: 'বই', author: '', row: null, items: [toItem(note({ note: 'ভালো লেখা' }))] },
];

describe('notes of all books', () => {
  it('knows highlights, notes and bookmarks', () => {
    expect(books[0]!.items.map((item) => item.kind)).toEqual(['highlight', 'note', 'bookmark']);
    expect(toItem(note({ type: 'notebook' })).kind).toBe('note');
  });

  it('finds words in the quote, the note and the title, also in Bangla', () => {
    const ids = (search: string, ...kinds: ('note' | 'bookmark')[]) =>
      filterNotebook(books, search, new Set(kinds)).flatMap((b) => b.items.map((i) => i.id));
    expect(ids('GREY calm')).toEqual(['a']);
    expect(ids('ada remember')).toEqual(['b']);
    expect(ids('winter')).toEqual(['a', 'b', 'c']);
    expect(ids('winter', 'bookmark')).toEqual(['c']);
    expect(ids('ভালো')).toEqual(['n']);
    expect(ids('nothing')).toEqual([]);
  });

  it('writes Markdown that shows the text as it was', () => {
    const names = { highlight: 'Highlight', note: 'Note', bookmark: 'Bookmark', review: 'Review' };
    expect(toMarkdown([books[0]!], { ...names, page: 'page' })).toBe(
      `# Winter \\*Light\\*

*Ada*

**Highlight**

> The sea was calm
> and grey

---

**Note**

> Moon

Remember this\\_one

---

**Bookmark, page 12**
`,
    );
  });
});
