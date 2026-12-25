#!/usr/bin/env bash
# Runs all unit tests in two parts at the same time, 2 workers each, and lists only the failures.
MYSHELF="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
source "$MYSHELF/scripts/env.sh"
MYSHELF="$(cygpath -m "$MYSHELF")"
cd "$MYSHELF/apps/readest-app"
logs="$MYSHELF/../testdata/logs"; mkdir -p "$logs"
# Without this, results of an earlier run would be counted when a part ends too early.
rm -f "$logs/unit-1.json" "$logs/unit-2.json"
for part in 1 2; do
  ( s=$SECONDS
    pnpm exec dotenv -e .env -e .env.test.local -- vitest run --shard=$part/2 --maxWorkers=2 --reporter=json --outputFile="$logs/unit-$part.json" > "$logs/unit-$part.log" 2>&1
    echo "part $part exit $? after $((SECONDS-s))s" ) &
done; wait
python -I "$MYSHELF/scripts/dev/unit_failures.py" "$logs/unit-1.json" "$logs/unit-2.json"
