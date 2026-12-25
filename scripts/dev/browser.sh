#!/usr/bin/env bash
# Tests in a real (invisible) browser: bash scripts/dev/browser.sh [files ...]
# The first run looks through all packages, which takes longer than the 60 seconds that Vitest
# allows. It then gives up, saves nothing, and every later run fails too. Hence the long limit.
cd "$(dirname "${BASH_SOURCE[0]}")/../../apps/readest-app"; source ../../scripts/env.sh > /dev/null
pnpm exec dotenv -e .env -e .env.test.local -- vitest run --config vitest.browser.config.mts --browser.connectTimeout=900000 "$@"
