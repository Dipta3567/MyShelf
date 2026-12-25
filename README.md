# MyShelf

**A free, offline library and reader for EPUB, PDF and other books, for Windows and Android.**

> **MyShelf is a modified version of [Readest](https://github.com/readest/readest) (v0.12.26).**
> The reader, the part that shows the books, is the work of the Readest developers. MyShelf is unofficial. It is not made, checked or endorsed by them.
> If you like reading in this app, please support Readest: use it, give it a star, or see the ways to help on [its page](https://github.com/readest/readest).

## What it is, and why I wanted it

I wanted one tidy place for my ebooks that works without the internet and never changes my files. Often the same book exists more than once: another edition, another translation, a file with missing chapters. I wanted to see these copies together, compare them, and know which chapters I had already read.

MyShelf looks into the folders that I choose, lists every file, puts copies of the same book into one group, and shows which copy is more complete. Nothing is hidden or merged. I decide what stays.

Readest is a very good reader. I only changed it to fit my own needs and taste.

## How this was made

| Part | Who |
|---|---|
| The original app, with the whole reader | The [Readest](https://github.com/readest/readest) developers and contributors |
| The idea, the requirements and the decisions | Me, Dipta Dhor ([@Dipta3567](https://github.com/Dipta3567)) |
| The code changes, tests and documents, also this page | [Claude Code](https://claude.com/claude-code), an AI tool by Anthropic, following my instructions |

To be plain about it: **I did not write this code by hand, and I could not have built it alone.** I know Python, C and C++, but not TypeScript, React or Rust. I am using this project to learn how a large program works.

Anthropic did not make or endorse MyShelf.

## What MyShelf adds to Readest

- **A new library.** Every file is shown. Copies of a book stand in one group, and each file keeps its own row. Exact copies are marked "Identical".
- **Comparing copies** side by side: chapters, missing chapters, pages, pictures and size.
- **Chapters read**, not only the last position.
- **Many ways to group**: author, series, format, size, number of chapters, folder and more.
- **New, moved, changed and deleted files** are noticed. A drive that is not connected is shown as such, and its books are not forgotten.
- **Large libraries.** Tested with 10,000 generated books on Windows and on an Android emulator.
- **More formats**: DOCX, ODT, RTF, DOC, CHM, DjVu and CBR open as a copy. The file itself is only read.
- **Wi-Fi sync** between your own devices, encrypted, without a server. It sends reading places, notes and library facts, not the book files.
- **Backups** in one file.
- **Reading aloud with the voices of Windows**, without the internet.
- **Light mode** for weak computers.

The full list, with how each feature was checked, is in [docs/myshelf/features.md](docs/myshelf/features.md).

## What was removed, and why

Readest offers accounts, sync over its cloud and other online services. They are useful for many people. I wanted something smaller that never needs a server, so these parts were taken out:

| Removed | Why |
|---|---|
| Accounts, cloud storage, payments | MyShelf has no server and nothing to sell |
| AI functions and services that need an account or a server | MyShelf should work offline |
| Usage statistics and error reports | Nobody has to receive them |
| Updating itself | The app should not go online by itself |
| Scripts inside books | Safety |

If you want these features, use [Readest](https://github.com/readest/readest).

## Privacy

- No account, no tracking, no advertising.
- **MyShelf makes no connection by itself.** Every online feature, for example dictionaries or book catalogues, has its own switch, and all of them are off at the start. "Offline mode" closes everything at once.
- Pictures from the internet inside a book are blocked until you allow them for that book.
- Your books are only read. The app moves, renames or deletes a file only after you press a button for exactly that and confirm it.

The window of the Windows version is Microsoft's WebView2, a part of Windows. Microsoft updates it, and it may contact Microsoft for that. MyShelf cannot switch this off.

## Download

The files are on the [releases page](https://github.com/Dipta3567/MyShelf/releases).

| Device | File | Note |
|---|---|---|
| Windows 10 and 11, 64-bit | `MyShelf-setup.exe` | Installs for you only, without administrator rights |
| Android 8 or newer, 64-bit ARM | `MyShelf-arm64.apk` | You must allow your browser or file manager to install apps |

- **Version numbers:** the release is called 1.0.0. Inside the app you see 0.12.26, the version of Readest on which it is based.
- **Windows may warn** about an unknown publisher. The programs are not signed, because a certificate costs money. Do not switch your antivirus off for MyShelf. If you are unsure, do not install it, or build it yourself.
- **File types:** installing does not take a file type away from another program. MyShelf appears under "Open with".
- **Uninstalling** on Windows never touches the books in your own folders. Leave "Delete the application data" empty if you want to keep your library, your notes and the books that you copied into the app.

### Check the download

`SHA256.txt` on the releases page has the checksum of each file. In PowerShell:

```powershell
Get-FileHash .\MyShelf-setup.exe
```

The long number must be the same. Capital or small letters do not matter.

## Android permissions

| Permission | Why |
|---|---|
| All files access, storage | To read the book folders that you choose, also on a USB drive or memory card. Android asks you on its own page |
| Internet, network state, Wi-Fi state | Wi-Fi sync, and the online features that you switch on |
| Receive Wi-Fi multicast | To find your other device when you send a book in the same Wi-Fi |
| Notifications, foreground service | Buttons for reading aloud while the screen is off |
| Fingerprint | Only if you use the app lock |
| Vibrate | A short vibration when you select text |
| AnkiDroid database | Only if you send words to AnkiDroid |

It does not ask for camera, location, contacts or microphone.

## Known limits

- **There is no warranty.** Keep a copy of books and notes that matter to you.
- **MyShelf was checked by AI, not by a security professional.** Unknown problems are possible.
- The tests used generated books, on one Windows 11 PC and on an Android emulator.
- **Not tested yet:** a real phone (also reading aloud and Wi-Fi sync there), a real portable drive, an old or 32-bit computer, and a real backup from ReadEra.
- While thousands of books are read for the first time, the window can stop answering for some seconds on a busy PC.
- A damaged or giant book or dictionary can make a window slow or empty.
- MOBI and AZW3 files show no chapters and no cover in the library.
- The app decides by names, authors, chapters and covers which files belong together. It can be wrong. For uncertain matches it says "Maybe the same book", and you decide.

## Build it yourself

[docs/BUILD.md](docs/BUILD.md) has every step. The submodules are needed, so the ZIP of GitHub's "Code" button is not enough.

## Report a problem

- A normal problem: open an [issue](https://github.com/Dipta3567/MyShelf/issues). Say which version you have, what you did and what happened. Please do not attach books that you may not share.
- A security problem: please do not write about it in public. See [SECURITY.md](SECURITY.md).
- Please **do not report problems of MyShelf to the Readest team**. They did not make this version.

This is a hobby project, so answers can take time.

## More documents

| File | Content |
|---|---|
| [NOTICE.md](NOTICE.md) | Where MyShelf comes from and when it was modified |
| [UPSTREAM_CHANGES.md](UPSTREAM_CHANGES.md) | Every file of Readest that was changed |
| [docs/myshelf/library-design.md](docs/myshelf/library-design.md) | How the library works inside |
| [DEPENDENCIES.md](DEPENDENCIES.md) | Tools and packages |
| [docs/README-readest.md](docs/README-readest.md) | The original page of Readest |

## Licence

MyShelf is under the [GNU Affero General Public License, version 3](LICENSE), like Readest. It was modified in December 2026. You may use, change and share it. **If you give it to other people, or let them use it over a network, you must also give them the complete source code under the same licence.**

The licences of all packages, fonts and word lists are in [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md).

## Thanks

- **[Readest](https://github.com/readest/readest)** by Bilingify LLC and its contributors. Without it there would be no MyShelf.
- **[foliate-js](https://github.com/johnfactotum/foliate-js)** by John Factotum, which shows EPUB books
- **[PDF.js](https://github.com/mozilla/pdf.js)** by Mozilla, which shows PDF files
- **[Tauri](https://github.com/tauri-apps/tauri)**, the frame of the app, and **[SQLite](https://www.sqlite.org)**, the database of the library
- The makers of the **fonts**: Bitter, Inter, Literata, Merriweather, Noto, OpenDyslexic, Open Sans, Roboto and Vollkorn
- **[ReadEra](https://readera.org)**, for ideas about a good reading app. No code or artwork of ReadEra was used.
