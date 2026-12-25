#!/usr/bin/env bash
# Runs every check against the real program, one after the other: bash scripts/dev/check_all.sh <exe> <name of the logs> [which ...]
cd "$(dirname "${BASH_SOURCE[0]}")/../.."; source scripts/env.sh > /dev/null
exe="$1"; name="$2"; shift 2; logs=../testdata/logs; mkdir -p "$logs"; tool=crates/myshelf-core/target/release/myshelf-tool.exe
for what in ${@:-library files pdf sync features remove drive normal many}; do
  extra=(); [ "$what" = sync ] && extra=("$tool")
  node "scripts/dev/check_$what.mjs" "$exe" "${extra[@]}" > "$logs/check-$what-$name.log" 2>&1
  echo "$what: exit $? $(grep -c '^ok' "$logs/check-$what-$name.log") ok, $(grep -c '^FAILED' "$logs/check-$what-$name.log") failed, $(grep -c 'PROGRAM CRASHED' "$logs/check-$what-$name.log") crashes"
done
