# Feature table: what MyShelf has

Every feature that was planned, with its state.

**How to read the last column**

- **EXE**: seen working in the real Windows program (`scripts/dev/check_*.mjs`), with generated books.
- **Tests**: covered by automatic tests of the code, but not yet seen in the real program.
- **Readest**: Readest's own feature, kept as it is, with Readest's own tests. Not tried by hand in MyShelf.
- **You**: not tested yet. It needs a real phone, ears, a real drive or real files.

## 10.1 Library

| Feature | Goal | Status | Checked |
|---|---|---|---|
| Automatic detection of books in chosen folders | P0 | Works. New, moved, changed, deleted and returned files are noticed | EXE |
| Favourites, To Read, Have Read | P0 | Works. Also Reading, On hold and Abandoned | EXE |
| Authors, series, formats, folders, downloads | P0 | Works. 23 ways to group, two levels | EXE |
| Collections, a book in several | P0 | Works | EXE |
| Search by title, author, series, format, language | P0 | Works | EXE |
| Views | P0 | Covers in three sizes, list, table, groups as rows of covers | EXE |
| "About this book" page | P0 | Details, chapters, copies, notes; title, author and series can be changed | EXE |
| Review and rating | P1 | Works | EXE |
| Copy, move, rename, delete, share files | P1 | Works. Deleting goes to the Recycle Bin after a question | EXE: rename, move, Recycle Bin. Copy and share: tests |
| Books inside ZIP and RAR | P1/P2 | ZIP: opens a copy, the ZIP is only read. RAR: comics (CBR) only | Tests |
| Kids mode | P2 | One collection, large covers, no menus. Leaving needs a sum. The reader's own page settings can still be opened inside a book | EXE |

## 10.2 Reading

| Feature | Goal | Status | Checked |
|---|---|---|---|
| Continue at the last position | P0 | Works | EXE |
| Themes, custom colours | P0 | Readest's themes and editor, plus Twilight and Console | Tests |
| Page turning, scrolling | P0 | Works | EXE (paged), Readest (rest) |
| Font, size, weight, spacing, margins, hyphenation | P0 | Works | Readest |
| My own fonts | P0 | Works. 10 free fonts are part of the app | Tests |
| Brightness below the system minimum | P0 | Dimming layer on Windows, system brightness and layer on Android | Readest |
| Contents, page history, progress line, page numbers | P0 | Works | EXE (contents, numbers) |
| Page thumbnails | P0/P1 | PDF: pictures in the contents. EPUB: "Page Overview" with small live pages | EXE |
| Footnotes | P1 | Popup | Readest |
| PDF zoom, crop margins, split double pages | P0/P1 | Works | EXE |
| Search in the book with history | P0 | Works | Readest |
| Several documents side by side | P1 | Works | Readest |
| Rotation lock | P0 | Android | You |
| OpenDyslexic | P1 | Part of the app | Tests |

## 10.3 Notes and language

| Feature | Goal | Status | Checked |
|---|---|---|---|
| Bookmarks, highlights, notes, more colours | P0 | Works | Readest |
| All notes and reviews in one place, search, Markdown | P0 | Works | EXE |
| Offline dictionaries, "Translate" opens Google Translate | P1 | Works. Nothing is sent before the click. Entries are cleaned before they are shown | EXE: a StarDict dictionary. Adding one through the dialog, and the other kinds: Tests |
| Saved words | P1 | Works | Readest |
| Copy, share, web search | P0 | Works | Readest |

## 10.4 Read aloud

| Feature | Goal | Status | Checked |
|---|---|---|---|
| Voice, speed, highlighted text | P1 | Windows: installed voices, offline, with word times. Android: system voices | EXE; Android: You |
| Repeat a sentence or passage | P1 | Works | Readest |
| Background and locked screen | P1 | Android | You |
| Speed 0.1x to 4x, saved per voice | P1 | Works | Tests |
| Sleep timer | P1 | Works | Readest |

## 10.5 Sync and backup

| Feature | Goal | Status | Checked |
|---|---|---|---|
| One backup file for Windows and Android | P0 | Works, with chapters read, ratings, tags, shelves and own covers | Tests |
| Wi-Fi sync, paired by QR code | P1 | Works, encrypted. Asks when the newest place is far behind the other one. Own covers are not sent | EXE (two copies on this PC), APK on the emulator to the PC; phone: You |

## 10.6 Formats

| Format | Goal | Status | Checked |
|---|---|---|---|
| EPUB, PDF (also with a password) | P0 | Works | EXE |
| FB2, CBZ, TXT, Markdown, HTML | P1 | Works, with chapters in the library | EXE |
| MOBI, AZW3 | P1 | Opens in the reader. The library shows no chapters and takes the title from the file name | Readest |
| DOCX, ODT, RTF | P2 | Opens as an EPUB copy, the file itself is only read | EXE |
| DOC, CHM, DJVU, CBR | P2 | The same way | Tests with made files. You: real ones |

## 10.7 Controls

| Feature | Status | Checked |
|---|---|---|
| Windows keys, wheel zoom, full screen, mouse buttons, own shortcuts | Works | Readest |
| "Open with", drag and drop | Works | EXE ("Open with"), Readest (drag) |
| Android tap zones | Size and action of each zone. One zone always keeps the menu | Tests; You |
| Swipe, volume keys, brightness swipe, full screen | Works | You |

## 10.8 Images, GIF and video

| Feature | Status | Checked |
|---|---|---|
| EPUB images full screen, zoom, next, save | Works | Readest |
| EPUB sound and film, saving them | Works; right click or long press saves | Tests |
| PDF sharp when zooming | Redrawn after zooming | Readest. You: 400% on your screen |
| Save images from a PDF at original quality | Works | Tests |
| PDF video and sound | Plays after a click. Flash cannot play and is only named | EXE |

## 10.11 Readest's own features

| Feature | Goal | Status | Checked |
|---|---|---|---|
| Whole covers, rows, covers only, page count, hidden covers | P1 | Works | EXE (rows), Tests |
| Field search with and/or/not, exact, regex, history | P1 | Filters in the new library screen | EXE |
| Text search in all books: words, parts, near, spelling mistakes, patterns | P1 | Works. 9,019 books: index in 70 s, answers in 12 to 540 ms | EXE |
| Tags, many books at once, own columns, columns of calibre | P1/P2 | Works | EXE |
| Own cover; online cover search | P1/P3 | Own picture, also by paste. Online search opens the browser | EXE |
| Import limits | P0 | Formats, smallest size, folders to leave out | Tests |
| Paste text as a book | P2 | Works | Readest |
| Chosen books in one file | P2 | A normal ZIP with groups, tags and places | EXE |
| "Open with" in the Explorer | P0 | Works. On Android also while MyShelf is already open. MyShelf never takes a file type from another program | EXE, APK on the emulator |
| Pictures of covers in the Explorer | P2 | **Left out** (build 23). MyShelf shows the covers in its own library | - |
| Light mode for weak devices | - | On by itself with about 4 GB of memory or two cores: no movements, one book read at a time, small caches. Switch in the library settings | EXE, APK on the emulator |
| Android widgets | P2 | Kept | You |
| Columns 1 to 4, one chapter at a time, page turn styles | P0 to P2 | Works | Readest |
| Stable and printed page numbers, progress bar, header and footer | P1 | Works | Readest |
| Auto Scroll 25% to 500% | P1 | Limits read in the code: 25 and 500 | Readest |
| Parallel Read, ruler, paragraph mode, speed reading, dialogue | P1/P2 | Works | Readest |
| Settings for all books or one; publisher styles | P0 | Works | Readest |
| Separate Bangla font | P0 | Works | Tests |
| Right-to-left, vertical, Chinese variants, furigana | P2 | Works | Readest |
| Theme editor, textures, automatic theme, light sensor | P0/P2 | Works | Readest |
| Dark mode for images, also line art | P1 | Works | Readest |
| My own CSS | P2 | Works. Addresses of the internet are taken out | EXE |
| Code colours, e-ink mode | P2 | Works | Readest |
| Command palette, searchable settings, shortcuts | P1 | Works | Readest |
| PDF layouts, theme colours, contrast to 300%, selection | P0/P1 | Works | Readest |
| Comics: webtoon, right-to-left, wide pages | P2 | Works | EXE (opens), Readest |
| Notebook, citations, note exports, quote cards, handwriting | P1/P2 | Works | Readest |
| Import from a ReadEra backup | P1 | Kept | You: one real backup |
| Dictionaries of six kinds, popup | P1/P2 | Works | Readest |
| Online lookup without a key | P3 | Works, off by default | Tests |
| Vocabulary, CSV, Anki file, AnkiDroid | P1 to P3 | Works, nothing is locked | Readest; AnkiDroid: You |
| Word Lens | P3 | Word lists are part of the app. **English to Bangla is missing**: its free data is a 2.8 GB download | Tests |
| Proofread rules | P2 | Works | Readest |
| Save a chapter as a sound file | P2 | With voices of Windows. Android voices do not allow it | Tests |
| Recorded narration, own audiobook with an EPUB | P2 | Works (in the reader's book menu) | Readest |
| Android Auto | P3 | Kept, but other apps are refused since build 16, so a phone that shows its media in a car may be refused too | You |
| Statistics, merge, delete | P1 | Works. After a delete, a sync with a device that still has them brings them back | Readest |
| Send books on the same Wi-Fi | P1 | LocalSend, off by default. From the menu of a book or for many books | Tests; You |
| Choose what is synced, and the direction | P1 | Works | EXE |
| KOReader, Obsidian, OPDS, Calibre, web pages as books | P2/P3 | Each has its own switch, off by default | Readest |
| Notion, Hardcover, Audiobookshelf and others | P3 | Not in the app: they need an account or server you did not name | |
| App lock with PIN and fingerprint | P2 | Works. It does not encrypt files | Readest |
| Screen reader and keyboard | P1 | Names and keyboard order are there | You: NVDA, TalkBack |
| Show and clear the cache | P1 | Works | Readest |

## Known gaps

- No own drag-and-drop order inside "My order".
- Inside a group, the bottom line counts the unreadable files of the whole library, not of the group.
- Own columns can hold two values when two devices set different ones before a sync.
- Pictures from the internet stay blocked until "Load Pictures From the Internet" in the menu of the book, and only until the book is closed. Sound and film from the internet are always blocked.
- MOBI and AZW3 have no chapters and no cover in the library.
- A PDF with a password has no cover.
