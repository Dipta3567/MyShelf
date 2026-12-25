#!/usr/bin/env bash
# Tests what the installer does besides copying the program, on made-up file types:
#   bash scripts/dev/check_hooks.sh
# Needs one finished build of the installer, because it uses Tauri's own steps from there.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
out="$(cd ../testdata && pwd -W)/hooks"
mkdir -p "$out"
rm -f "$out/hooks-test.log" "$out/hooks-test.exe"
tauri="$(pwd -W)/target/x86_64-pc-windows-msvc/release/nsis/x64/FileAssociation.nsh"
hooks="$(pwd -W)/apps/readest-app/src-tauri/nsis/installer-hooks.nsh"
MSYS_NO_PATHCONV=1 "$LOCALAPPDATA/tauri/NSIS/makensis.exe" /V2 "/DOUT=${out//\//\\}" "/DTAURI=${tauri//\//\\}" "/DHOOKS=${hooks//\//\\}" "$(pwd -W)/scripts/dev/hooks_test.nsi"
"$out/hooks-test.exe"
cat "$out/hooks-test.log"
if grep -q "WriteReg.*HELPER\|InprocServer32" "$hooks"; then echo "FAILED  the hooks register the helper"; exit 1; fi
! grep -q FAILED "$out/hooks-test.log"
