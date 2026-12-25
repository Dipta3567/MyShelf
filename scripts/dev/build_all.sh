#!/usr/bin/env bash
# Builds the screens, the EXE, the MSI and both APKs, and checks the EXE: bash scripts/dev/build_all.sh <name of the logs>
# Takes about 45 minutes. It stops at the first build that fails.
name="$1"; cd "$(dirname "${BASH_SOURCE[0]}")/../.."; source scripts/env.sh > /dev/null
root="$PWD"; logs="$root/../testdata/logs"; mkdir -p "$logs"; no_front='{"build":{"beforeBuildCommand":""}}'
fail() { echo "FAILED: $1"; tail -20 "$2"; exit 1; }
cd apps/readest-app
pnpm build-tauri > "$logs/front-$name.log" 2>&1 || fail screens "$logs/front-$name.log"
echo "screens built"
pnpm tauri build --target x86_64-pc-windows-msvc --bundles nsis --config "$no_front" > "$logs/build-$name.log" 2>&1 || fail EXE "$logs/build-$name.log"
# The portable version is this program. The MSI step below writes its own mark into the same file.
win="$root/target/x86_64-pc-windows-msvc/release"; cp "$win/myshelf.exe" "$win/myshelf-portable.exe"
echo "EXE built"
rm -f "$win"/bundle/msi/*.msi
pnpm tauri bundle --target x86_64-pc-windows-msvc --bundles msi --config src-tauri/wix/msi.conf.json > "$logs/msi-$name.log" 2>&1 || fail MSI "$logs/msi-$name.log"
cp "$win/myshelf-portable.exe" "$win/myshelf.exe"
echo "MSI built"
bash "$root/scripts/dev/check_all.sh" target/x86_64-pc-windows-msvc/release/myshelf.exe "$name"
grep -h "^FAILED" "$logs"/check-*-"$name".log | cut -c1-400
for pair in "aarch64 arm64 aarch64-linux-android" "x86_64 x86_64 x86_64-linux-android"; do
  set -- $pair; log="$logs/apk-$2-$name.log"; library="$root/target/$3/release/libreadestlib.so"
  started=$(date +%s)
  # Ends with an error about a symbolic link. That is expected, but only after the library was built.
  pnpm exec dotenv -e .env.tauri -- tauri android build --apk --split-per-abi -t "$1" --config "$no_front" > "$log" 2>&1
  grep -q "Finished.*release" "$log" && [ -f "$library" ] || fail "library for $2" "$log"
  bash "$root/scripts/android-package.sh" "$2" >> "$log" 2>&1 || fail "APK $2" "$log"
  echo "APK $2 built, library $([ "$(stat -c %Y "$library")" -ge "$started" ] && echo new || echo unchanged)"
done
