#!/usr/bin/env bash
# Packages an APK from a Rust library that is already built.
# Tauri wants to make a symbolic link, which Windows allows only with administrator rights or
# "developer mode". A normal copy does the same job, so no Windows setting has to change.
# Usage: bash scripts/android-package.sh arm64|x86_64
set -e
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
source "$root/scripts/env.sh"
case "$1" in
  arm64) abi=arm64-v8a; target=aarch64; triple=aarch64-linux-android; name=Arm64 ;;
  x86_64) abi=x86_64; target=x86_64; triple=x86_64-linux-android; name=X86_64 ;;
  *) echo "Which one: arm64 or x86_64?"; exit 2 ;;
esac
android="$root/apps/readest-app/src-tauri/gen/android"
mkdir -p "$android/app/src/main/jniLibs/$abi"
cp --remove-destination "$root/target/$triple/release/libreadestlib.so" "$android/app/src/main/jniLibs/$abi/"
# Tauri writes these two only when it is compiled itself, so after a new app name they are old.
package=com.myshelf.reader
generated="$android/app/src/main/java/com/myshelf/reader/generated"
sed -e "s/{{package}}/$package/g" -e "s/{{library}}/readestlib/g" "$root/packages/tauri/crates/tauri/mobile/android-codegen/TauriActivity.kt" > "$generated/TauriActivity.kt"
sed "s/\$PACKAGE/$package/g" "$root/packages/tauri/crates/tauri/mobile/proguard-tauri.pro" > "$android/app/proguard-tauri.pro"
rm -rf "$android/app/src/main/java/com/bilingify"
cd "$android"
./gradlew ":app:assemble${name}Release" -PabiList=$abi -ParchList=$1 -PtargetList=$target -x ":app:rustBuild${name}Release" --console=plain
find app/build/outputs/apk -name "*.apk" -exec ls -la {} +
