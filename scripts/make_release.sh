#!/usr/bin/env bash
# Puts the newest EXE, MSI, portable folder and APK into one new folder with checksums:
#   bash scripts/make_release.sh [folder name in release/]
# It builds nothing, and it never writes into a folder that already exists.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
to="release/${1:-MyShelf}"
win=target/x86_64-pc-windows-msvc/release
apk=apps/readest-app/src-tauri/gen/android/app/build/outputs/apk/arm64/release
[ -e "$to" ] && { echo "$to exists already. Choose another name, for example: bash scripts/make_release.sh MyShelf-2"; exit 1; }
# Exactly one of each is expected. An old file beside the new one would be a mistake.
one() { [ $# = 1 ] && [ -f "$1" ] || { echo "Expected one file, found: $*" >&2; exit 1; }; echo "$1"; }
setup="$(one $win/bundle/nsis/MyShelf_*_x64-setup.exe)"
msi="$(one $win/bundle/msi/MyShelf_*.msi)"
program="$(one $win/myshelf-portable.exe)"
phone="$(one $apk/*.apk)"
mkdir -p "$to/portable"
cp "$setup" "$to/MyShelf-setup.exe"
cp "$msi" "$to/MyShelf.msi"
cp "$program" "$to/portable/MyShelf-portable.exe"
echo '{}' > "$to/portable/settings.json"
cp "$phone" "$to/MyShelf-arm64.apk"
cp README.md LICENSE THIRD-PARTY-LICENSES.md "$to/"
(cd "$to" && sha256sum MyShelf-setup.exe MyShelf.msi portable/MyShelf-portable.exe MyShelf-arm64.apk > SHA256.txt && cat SHA256.txt)
ls -la --time-style=long-iso "$setup" "$msi" "$program" "$phone"
