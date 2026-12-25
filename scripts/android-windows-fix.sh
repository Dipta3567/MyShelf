#!/usr/bin/env bash
# Needed once after installing the Android NDK on Windows.
#
# The crate turso_ext asks for the Windows library "advapi32" whenever it is built ON
# Windows, even when it is built FOR Android. The Android linker then stops with
# "unable to find library -ladvapi32". An empty library with that name satisfies it.
# Nothing from Windows ends up in the app.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
ndk="$ANDROID_HOME/ndk/28.2.13676358/toolchains/llvm/prebuilt/windows-x86_64"
for abi in aarch64-linux-android arm-linux-androideabi x86_64-linux-android i686-linux-android; do
  target="$ndk/sysroot/usr/lib/$abi/libadvapi32.a"
  [ -f "$target" ] || "$ndk/bin/llvm-ar.exe" rc "$target"
  echo "ok $abi"
done
