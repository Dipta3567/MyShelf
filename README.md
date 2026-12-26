# MyShelf

**A free, offline ebook library and reader for EPUB, PDF, and other formats on Windows and Android.**

> **MyShelf is an unofficial, modified version of [Readest](https://github.com/readest/readest) (v0.12.26).**
> The core reading engine is the work of the Readest developers. MyShelf is not affiliated with, reviewed by, or endorsed by them.
> If you enjoy reading in this app, please support Readest—use it, give it a star, or check out ways to contribute on [its GitHub page](https://github.com/readest/readest).

## What it is, and why I built it

I wanted one tidy place for my ebooks that works completely offline and never touches my files. Often the same book exists in multiple copies: another edition, a different translation, or a file with missing chapters. I wanted to see those copies side by side, compare them, and track which chapters I had already read.

MyShelf scans the folders you choose, lists every file, groups copies of the same book together, and shows which copy is more complete. Nothing is hidden or merged automatically—you decide what stays.

Readest is already a great reader. I simply adapted it to fit my own workflow and preferences.

## How this was made

| Part | Who |
|---|---|
| The original app and entire reading engine | The [Readest](https://github.com/readest/readest) developers and contributors |
| The concept, requirements, and design decisions | Me, Dipta Dhor ([@Dipta3567](https://github.com/Dipta3567)) |
| The code changes, tests, documentation, and this page | [Claude Code](https://claude.com/claude-code) by Anthropic, following my instructions |

To be completely transparent: **I did not write this code by hand, and I could not have built it alone.** I know Python, C, and C++, but not TypeScript, React, or Rust. I am using this project to learn how a large desktop and mobile application fits together.

Anthropic did not create or endorse MyShelf.

## What MyShelf adds to Readest

- **A new library view:** Every file is shown. Copies of the same book are grouped together while each file keeps its own row. Exact duplicates are marked **Identical**.
- **Side-by-side copy comparison:** Compare chapters, missing chapters, page counts, images, and file sizes across copies.
- **Chapter-level tracking:** Track which chapters you have finished, not just your last reading position.
- **Flexible grouping:** Group books by author, series, format, file size, chapter count, folder, and more.
- **Live folder monitoring:** Detects new, moved, modified, and deleted files. Disconnected drives are clearly marked without removing their books from your library.
- **Built for large libraries:** Tested with 10,000 generated books on Windows and on an Android emulator.
- **Additional formats:** Opens DOCX, ODT, RTF, DOC, CHM, DjVu, and CBR as read-only copies—your original files are never modified.
- **Serverless Wi-Fi sync:** Encrypted sync between your own devices on the same network. Transfers reading progress, notes, and library metadata (not the book files themselves).
- **Single-file backups:** Export and restore your library data in one file.
- **Offline read-aloud:** Uses built-in Windows voices with no internet connection required.
- **Light mode:** Reduced visual effects for older or lower-powered computers.

The full feature list—including how each feature was tested—is in [docs/myshelf/features.md](docs/myshelf/features.md).

## What was removed, and why

Readest includes accounts, cloud sync, and other online services that are genuinely useful for many readers. Because I wanted a smaller, strictly offline setup with no server dependency, those parts were removed:

| Removed | Why |
|---|---|
| Accounts, cloud storage, and payments | MyShelf has no server and nothing to sell |
| AI tools and services requiring an account or server | Designed to work completely offline |
| Usage telemetry and crash reports | No data needs to be sent anywhere |
| Built-in auto-updater | The app should not connect to the internet on its own |
| Scripts inside books | Security and safety |

If you want those features, please use [Readest](https://github.com/readest/readest).

## Privacy

- No accounts, no tracking, and no ads.
- **No automatic network connections:** Every optional online feature (such as dictionaries or online catalogs) has its own toggle, and all of them start turned off. **Offline mode** disables all of them at once.
- Remote images inside ebooks are blocked until you explicitly allow them for that book.
- Your book folders are read-only by default. MyShelf only moves, renames, or deletes a file when you trigger that specific action and confirm it.

On Windows, the app interface runs on Microsoft WebView2 (a built-in Windows component). Microsoft updates WebView2 through Windows and it may contact Microsoft servers for updates; MyShelf cannot disable that behavior.

## Download

Installers are available on the [releases page](https://github.com/Dipta3567/MyShelf/releases).

| Platform | File | Note |
|---|---|---|
| Windows 10 and 11 (64-bit) | `MyShelf-setup.exe` | Per-user installer; does not require administrator rights |
| Android 8+ (64-bit ARM) | `MyShelf-arm64.apk` | Experimental (emulator-tested only). Requires enabling app installs from your browser or file manager |

- **Version numbers:** The release is tagged `1.0.0`. Inside the app, the version reads `0.12.26` (the base Readest version).
- **Windows SmartScreen warning:** The installers are unsigned because code-signing certificates are expensive. Windows may warn about an unknown publisher. **Do not disable your antivirus for MyShelf.** If you are unsure, do not install the prebuilt binary—build it from source instead.
- **File associations:** Installing MyShelf does not override your default reader for any file type; it simply appears under **Open with**.
- **Uninstalling on Windows:** Never touches the books in your own folders. Leave **Delete the application data** unchecked if you want to keep your library database, notes, and any books copied into the app.

### Verify your download

`SHA256.txt` on the releases page lists the checksum for each release file. On Windows PowerShell, run:

```powershell
Get-FileHash .\MyShelf-setup.exe
```

Verify that the output hash matches `SHA256.txt` (uppercase and lowercase letters do not matter).

## Android permissions

| Permission | Purpose |
|---|---|
| All files access / storage | Read the book folders you select, including on USB drives or SD cards (granted through Android's system settings) |
| Internet, network state, Wi-Fi state | Local Wi-Fi sync and any optional online features you turn on |
| Receive Wi-Fi multicast | Discover your other devices on the same Wi-Fi network for local sync |
| Notifications, foreground service | Playback controls for reading aloud while the screen is off |
| Biometrics / fingerprint | Only if you enable the app lock |
| Vibrate | Subtle haptic feedback when selecting text |
| AnkiDroid database | Only if you export vocabulary words to AnkiDroid |

MyShelf does not request access to your camera, location, contacts, or microphone.

## Known limitations

- **No warranty:** Always keep independent backups of books and notes that matter to you.
- **No professional security audit:** Changes were reviewed with AI tools, not by a security specialist. Unknown bugs or vulnerabilities are possible.
- **Limited test hardware:** Tested with generated books on a single Windows 11 PC and an Android emulator.
- **Not yet tested on:** A physical Android phone (including read-aloud and Wi-Fi sync on real devices), a real external/portable drive, older or 32-bit PCs, or a real ReadEra backup file.
- **First-time scan pauses:** Scanning thousands of books for the first time may briefly freeze the window for a few seconds on a busy PC.
- **Edge-case files:** Corrupted or unusually large books and dictionaries can make the window slow or blank.
- **MOBI / AZW3 metadata:** MOBI and AZW3 files currently show no chapter lists or covers in the library view.
- **Duplicate matching:** Grouping relies on titles, authors, chapters, and covers, so it can occasionally guess wrong. Uncertain matches are labeled **Maybe the same book** so you can decide.

## Build from source

See [docs/BUILD.md](docs/BUILD.md) for complete build instructions. Git submodules are required, so downloading the ZIP from GitHub's **Code** button will not work.

## Report a problem

- **Bugs and general issues:** Open an [issue](https://github.com/Dipta3567/MyShelf/issues) with your version number, steps to reproduce, and what happened. Please do not attach copyrighted books.
- **Security vulnerabilities:** Do not report them publicly—follow the instructions in [SECURITY.md](SECURITY.md).
- **Upstream boundary:** Please **do not report MyShelf issues to the Readest team**. They do not maintain this fork.

This is a personal hobby project, so responses may take time.

## Documentation

| File | Description |
|---|---|
| [NOTICE.md](NOTICE.md) | Origin of MyShelf and modification history |
| [UPSTREAM_CHANGES.md](UPSTREAM_CHANGES.md) | List of every Readest file modified |
| [docs/myshelf/library-design.md](docs/myshelf/library-design.md) | Internal architecture of the library system |
| [DEPENDENCIES.md](DEPENDENCIES.md) | Third-party tools and packages |
| [docs/README-readest.md](docs/README-readest.md) | Original Readest README |

## License

MyShelf is a modified version of Readest (v0.12.26), modified in December 2026, and is licensed under the [GNU Affero General Public License, version 3 (AGPL-3.0)](LICENSE).

You may use, modify, and share it. **If you distribute it to others, or allow others to use it over a network, you must also provide the complete corresponding source code under the same license.**

Licenses for all third-party packages, fonts, and word lists are listed in [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md).

## Thanks

- **[Readest](https://github.com/readest/readest)** by Bilingify LLC and its contributors—without their work, MyShelf would not exist.
- **[foliate-js](https://github.com/johnfactotum/foliate-js)** by John Factotum, for rendering EPUB books.
- **[PDF.js](https://github.com/mozilla/pdf.js)** by Mozilla, for rendering PDF files.
- **[Tauri](https://github.com/tauri-apps/tauri)** for the application framework and **[SQLite](https://www.sqlite.org)** for the library database.
- The creators of the bundled **fonts**: Bitter, Inter, Literata, Merriweather, Noto, OpenDyslexic, Open Sans, Roboto, and Vollkorn.
- **[ReadEra](https://readera.org)**, for inspiring ideas on what makes a great reading app (no code or artwork from ReadEra was used).
