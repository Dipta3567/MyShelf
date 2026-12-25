# Library design (as built, December 2026)

This describes the finished program.

## In one paragraph

One SQLite database holds the list of all files, what is inside them, the groups and the reading progress. A Rust part of the app, the **library engine** (`crates/myshelf-core`), looks into the folders and fills the database. The screen (`apps/readest-app/src/myshelf`) never opens the database and never holds the whole library: it asks for the rows that can be seen, through one command named `library` (`src/api.rs`). Readest's reader stayed as it was. It keeps the exact place, notes and page settings in its own files and tells the engine after each save.

```mermaid
flowchart LR
  B[Book folders, only read] --> S[scan.rs: list of files]
  S --> W[worker.rs: reads one book]
  W --> D[(library.db)]
  D --> Q[query.rs]
  Q --> L[Library screen]
  L -->|opens a book| R[Readest's reader]
  R -->|place after each save| D
```

## The main idea: file, content, work

| Level | Meaning | Example |
|---|---|---|
| **File** | One file on one drive | `D:\Books\Novel (1).epub` |
| **Content** | The exact bytes. Identical files share one content | Two exact copies of that EPUB |
| **Work** | The novel itself. Groups all versions | "Novel", with 6 different versions |

- **Every file is a row that I can see** in its group. Nothing is merged, skipped or hidden by the app.
- **Progress, marks and notes belong to the content.** So they survive moving and renaming, and exact copies share them.
- Works only point to contents. Splitting or joining a group never changes a file, its progress or its notes.

## Tables in `library.db`

| Table | Holds |
|---|---|
| `settings` | Settings of the library itself |
| `roots` | Chosen folders: drive (volume), path on the drive, read-only switch, connected or not, folders to leave out |
| `files` | One row for each file: folder, name, size, time, quick fingerprint, state, how often reading was tried, its content |
| `contents` | Format, health, title, author, series, volume, language, pages, words, chapters, pictures, fingerprints of cover and text, my rating, review, favourite, "good or bad translation", and my corrections (`edits`), which always win over a new scan |
| `authors`, `content_authors` | Authors, and which content has which |
| `works` | One row per novel, with its main copy |
| `clues` | Name words, cover and text fingerprints. Only books that share a clue are compared |
| `matches` | Pairs of contents: level (same, possible, part), score, reasons, and my decision |
| `progress`, `chapter_reads`, `sessions` | Place, chapters read, reading time by day |
| `tags`, `shelves`, `own_covers` | My tags and collections, saved views, my own cover pictures |
| `changes` | Timeline for the page "Changes" |
| `marked`, `waiting`, `sessions_elsewhere`, `shelves_gone` | For the sync: when each fact changed, and facts about books that this device does not have yet |
| `search` | Word index of titles, authors, file names and series |

The chapters of a book are kept as one packed list in `contents`, because they are always read together.

The text of all books, for "Search inside books", is in a file of its own, `text.db`. It is only made when I switch it on, can be made again at any time, and is never in a backup.

**Upgrades:** `VERSIONS` in `src/db.rs`. A released step is never changed, a new one is added.

## Who owns which data

| Data | Owner |
|---|---|
| Files, folders, groups, copies, chapters, covers, marks, tags, shelves, changes | Library engine, `Library/library.db` |
| Exact place while a book is open, notes, bookmarks, page settings | Readest's files: `library.json` (only books that I opened) and one folder per book. After each save `src/myshelf/progress.ts` tells the engine |
| Which network features are allowed | `src/myshelf/network.ts` |

This differs from the draft, which wanted notes in the database too. Leaving them with the reader keeps updates from Readest possible.

## Telling files apart

1. **Quick fingerprint** for every file: size plus hashes of blocks of 64 KB.
2. **Full SHA-256** only when two quick fingerprints are equal. Only this proves "Identical".
3. Readest knows a book by a hash of parts of the file (`book_key`). MyShelf keeps that value to talk to the reader, but never uses it as proof.

## Grouping versions of one novel

All limits are in one place, at the top of `src/matching.rs`.

| Signal | Effect |
|---|---|
| Different volume or part numbers | Never the same book. This always wins |
| Same full hash | Identical |
| Similar name and similar author, cover or text | Same book, another version |
| Chapters 1 to 100 and 101 to 200 of one novel | "Part": a set, not copies |
| Same cover only, or not enough proof | Possible match, for me to confirm |
| **Different text** | **No effect.** It may be another translation |
| My own decision | Wins over everything except "it is another file" |

## Reading files safely

- **Windows:** the app starts itself again without a window (`--myshelf-reader`). That process reads books, one at a time, with at most 1 GB of memory and a time limit. If it hangs or crashes, only that process ends.
- **Android:** the same code runs in a thread of the app, with half the limits. This is weaker than the draft wanted: a file that brings down the whole reader would also end the app.
- A file that stopped the app twice is marked and left out.
- Every converter has limits against files that unpack to something giant.
- A PDF cover gets 8 seconds.
- Light mode (`src/light.rs`): one reader at a time and small caches on weak devices.

## Changing files

`src/files.rs` is the only place that renames, moves or recycles a book. Each function is called after a button for exactly that action and a confirmation, refuses folders marked as read-only, and never overwrites.

## Portable drives

- A folder is found again by the drive's own number (volume), not by its letter.
- A missing drive or an unreadable folder means "not connected", never "deleted".

## Backups

One a day, the newest seven stay. A damaged library is set aside, never deleted, and the newest good backup is used. "Going back" first keeps the library of now as a file.

## Long lists

The screen loads pieces of 100 rows, and only the ones that can be seen now (`usePages.ts`). Covers stand in lines, and each line is as high as its highest card. `usePlace.ts` brings a list back to the place where I left it.

## Speed

Measured with 10,000 books on Windows, Android and an imitated weak PC: [baseline.md](baseline.md).
