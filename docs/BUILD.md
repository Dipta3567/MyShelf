# How to build MyShelf

For Windows 10 or 11, 64-bit. The Windows program and the Android app were both built on such a PC. Other systems were not tried.

You need about 40 GB of free space, 16 GB of memory and an internet connection for the first build. The first build of the Windows program takes 20 to 40 minutes, later ones much less.

## 1. Tools

| Tool | Version that was used | Needed for |
|---|---|---|
| [Git for Windows](https://git-scm.com) with Git Bash | 2.51 | Everything |
| [Node.js](https://nodejs.org) | 24 | Everything |
| [pnpm](https://pnpm.io) | 11.1.1 | Everything |
| [Rust](https://rustup.rs) | 1.100.1 (1.90 or newer) | Everything |
| [Visual Studio Build Tools 2022](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with "Desktop development with C++" | 2022 | Everything |
| [Python](https://www.python.org) | 3.14 | Only the test books and some checks |
| [Java (Temurin)](https://adoptium.net) | 17 | Android |
| Android SDK: platform 36, build-tools, platform-tools, NDK `28.2.13676358` | | Android |

For Android, set `JAVA_HOME`, `ANDROID_HOME` and `NDK_HOME` to your folders.

## 2. Get the source

The submodules are needed, so a ZIP from the green "Code" button is **not** enough. Either take the source archive of a release, or:

```powershell
git clone --recurse-submodules --shallow-submodules https://github.com/Dipta3567/MyShelf.git
```

```powershell
cd MyShelf
```

If you see errors about long file names: `git config --global core.longpaths true`

## 3. Install the packages

All commands are for PowerShell, one after the other. Packages may not run scripts of their own while they are installed. None needs it.

```powershell
pnpm install --frozen-lockfile --ignore-scripts
```

```powershell
cd apps/readest-app
```

Copy the parts of PDF.js. **On Windows this command stops with an error at `npx postcss`.** That is expected, the next two commands do the rest:

```powershell
pnpm setup-vendors
```

```powershell
pnpm exec postcss ../../packages/foliate-js/vendor/pdfjs/annotation_layer_builder.css --no-map -u postcss-nested -o public/vendor/pdfjs/annotation_layer_builder.css
```

```powershell
pnpm exec postcss ../../packages/foliate-js/vendor/pdfjs/text_layer_builder.css --no-map -u postcss-nested -o public/vendor/pdfjs/text_layer_builder.css
```

## 4. Windows program and installer

The screens first (about 2 minutes), then the program:

```powershell
pnpm build-tauri
```

```powershell
pnpm tauri build --target x86_64-pc-windows-msvc --bundles nsis --config '{\"build\":{\"beforeBuildCommand\":\"\"}}'
```

The backslashes are for Windows PowerShell 5.1. In PowerShell 7 and Git Bash leave them out.

| Result | Where (from the main folder) |
|---|---|
| Program | `target\x86_64-pc-windows-msvc\release\myshelf.exe` |
| Installer | `target\x86_64-pc-windows-msvc\release\bundle\nsis\` |

**Portable version:** copy the program into an empty folder and put a file `settings.json` with the text `{}` beside it. The library, notes and settings then stay in that folder.

**MSI (optional):** `pnpm tauri bundle --target x86_64-pc-windows-msvc --bundles msi --config src-tauri/wix/msi.conf.json`. It writes a mark into the program, so copy the portable version first.

## 5. Android app

Once after installing the NDK on Windows:

```powershell
& "C:\Program Files\Git\bin\bash.exe" ../../scripts/android-windows-fix.sh
```

```powershell
rustup target add aarch64-linux-android
```

Build the screens as in step 4, then the library. **It ends with an error about a symbolic link** when Windows does not allow such links. That is expected, the second command does that part:

```powershell
pnpm exec dotenv -e .env.tauri -- tauri android build --apk --split-per-abi -t aarch64 --config '{\"build\":{\"beforeBuildCommand\":\"\"}}'
```

```powershell
& "C:\Program Files\Git\bin\bash.exe" ../../scripts/android-package.sh arm64
```

**Signing:** Android installs only signed apps. The key of the official releases is not in this repository. Make your own with `keytool`, and write its place into `apps/readest-app/src-tauri/gen/android/keystore.properties` (this file is ignored by git):

```text
keyAlias=your-alias
password=your-password
storeFile=C:/your/folder/your-key.jks
```

An app with your key cannot replace an installed MyShelf with another key. Uninstall that one first, after a backup.

## 6. Tests

In `apps/readest-app`:

```powershell
pnpm exec dotenv -e .env -e .env.test.local -- vitest run --maxWorkers=4
```

```powershell
cargo test --release --manifest-path ../../crates/myshelf-core/Cargo.toml
```

```powershell
pnpm lint
```

Known on Windows: three tests in `worktree-merge-main.test.ts` or `iframe-keyboard-selection.browser.test.ts` may fail on Windows, also without the changes of MyShelf, and a few others can reach their time limit on a busy PC. Run such a file alone.

The checks in `scripts/dev/check_*.mjs` press the buttons of the real program. They use only generated books, in a folder `testdata` **beside** the folder of this project, and refuse to work anywhere else. Some tests are not part of this repository.

## Good to know

- `scripts/env.ps1` and `scripts/env.sh` are helpers for one special setup: all tools in a folder `tools` beside this project. Without that folder they use the tools of your PC.
- Do not build and run the Android emulator at the same time with 16 GB of memory.
- `UPSTREAM_CHANGES.md` lists every file of Readest that was changed.
- If you give a changed MyShelf to other people, the AGPL-3.0 asks you to give them your source code too.
