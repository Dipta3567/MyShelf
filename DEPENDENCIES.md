# Dependencies

## Build tools

All free. How to use them: [docs/BUILD.md](docs/BUILD.md). Licences: [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md).

| Tool | Version | Source | Checked | Why this version |
|---|---|---|---|---|
| Node.js | 24.24.0 | nodejs.org | SHA-256 matched | Readest builds with Node 24 |
| pnpm | 11.1.1 | npm registry | npm integrity check | Fixed in Readest's `package.json` |
| Rust | 1.100.1 | static.rust-lang.org | Installer SHA-256 matched | Stable when Phase 0 started. Readest needs 1.90 or newer |
| Java (Temurin) | 17.0.21.1 | adoptium.net | SHA-256 matched | Readest builds with Java 17 |
| Android command-line tools | build 17093898 | dl.google.com | SHA-1 matched (the only one Google publishes there) | Newest |
| Android NDK | 28.2.13676358 | dl.google.com | Installed | Same as Readest |
| Microsoft C++ Build Tools | 2022 | aka.ms/vs/17 | Microsoft signature valid | Installed. Needed by Rust and named by Readest |

## Packages

Readest's packages come from its lock files `pnpm-lock.yaml` and `Cargo.lock`. Packages for accounts, payments and tracking were removed, packages with known weaknesses got a small update, and the ones below were added.

**Install scripts are all blocked.** Readest allows eight packages to run one. None was needed for the build or the tests.

## Added by MyShelf

The library engine (`crates/myshelf-core`, versions fixed in its `Cargo.lock`) has direct dependencies of its own, and the screens have one. All are free, open source and work offline.

| Package | Why |
|---|---|
| `rusqlite` 0.44.0 (SQLite included) | The library database. The only one Readest did not already use for this |
| `zip`, `quick-xml`, `pdf`, `image`, `imagesize`, `flate2` | Read EPUB, PDF and covers |
| `sha2`, `md-5` | Recognise identical files, and find a book under the reader's own key |
| `regex`, `unicode-normalization`, `percent-encoding`, `serde`, `serde_json` | Names, text and data |
| `walkdir`, `notify`, `memmap2` | Folders, noticing new files, large files |
| `aes-gcm` 0.10, `hkdf` 0.12 | Encrypt the Wi-Fi sync with the code from the screen |
| `if-addrs` 0.15 | Find this device's own address in the Wi-Fi |
| `libchm` 0.3 (MIT) | Read CHM files |
| `rars` 0.13 (Apache-2.0) | Read RAR and CBR files. Only unpacks |
| `djvu-rs` 1.0.0-rc.3 (MIT) | Read DjVu files. A test version: nothing older reads whole pages. It runs only in the separate reading process |
| `cfb` 0.14, `encoding_rs`, `chardetng` 1.0 | Read old DOC files, and texts in old encodings |
| `pulldown-cmark` 0.13 | Read Markdown |
| `base64` 0.22 | Take my own cover picture from the screen |
| `windows`, `windows-core` | Recycle Bin, drive identity, limits for the reading process |

In the screens (`apps/readest-app/package.json`): `jsqr` 1.4.0 (Apache-2.0, no dependencies) reads the QR code from a photo.

Fonts in `apps/readest-app/public/fonts/books`: 10 families from Fontsource 5.3.1, all under the SIL Open Font License. The licence texts are beside them. `scripts/fonts_bundle.py` made the folder.

## Copies with limits

Two packages are copied into this project, because MyShelf sets its own limits for memory in them. Each has a `README.md` that says what was changed.

| Folder | Original | Changed |
|---|---|---|
| `crates/pdf` | `pdf` 0.10.0 (MIT) | A limit for everything that a PDF unpacks |
| `crates/localsend` | `packages/core` of github.com/readest/localsend, revision `1609ca7` (Apache-2.0) | A limit for the length and time of questions from the network |

Both are part of this project now: an update of the original does not arrive by itself.

## Not used any more

`apps/readest-app/extensions/windows-thumbnail` (pictures of covers in the Windows Explorer) is Readest's code. It stays in the folder, but since build 23 it is neither built nor installed. MyShelf shows the covers in its own library.

## Tools that the installers need

Tauri downloads them once and checks their checksum: NSIS 3 for `MyShelf-setup.exe`, WiX 3.14.1 for the MSI. They are in `%LOCALAPPDATA%\tauri`. The finished program does not need them. On the PC where MyShelf is installed, it needs WebView2, which is part of Windows 11 and of an updated Windows 10. If it is missing, the installer gets it from Microsoft (needs the internet).

## Known weaknesses

Check with `python scripts/dev/rust_audit.py Cargo.lock` and `pnpm audit --prod`. Entries that remain belong to other systems, to build tools, or to functions that MyShelf does not use.

## Known build problem on Windows

`pnpm setup-vendors` stops at `npx postcss`: npx computes the wrong folder for the program. In `apps/readest-app`, run these two commands instead:

```powershell
pnpm exec postcss ../../packages/foliate-js/vendor/pdfjs/annotation_layer_builder.css --no-map -u postcss-nested -o public/vendor/pdfjs/annotation_layer_builder.css
```

```powershell
pnpm exec postcss ../../packages/foliate-js/vendor/pdfjs/text_layer_builder.css --no-map -u postcss-nested -o public/vendor/pdfjs/text_layer_builder.css
```
