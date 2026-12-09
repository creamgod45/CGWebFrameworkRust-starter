#!/usr/bin/env bash
# Starts the application binary, runs the Playwright route benchmark against it and stops it.
#
#   cargo build --release
#   scripts/bench/run.sh target/release/cg-component-starter before-debug debug
#   scripts/bench/run.sh target/release/cg-component-starter after-production production precache
#
# Modes: `debug` (APP_DEBUG=true; signs in through /runtime/login so /files can be measured) or
# `production` (APP_DEBUG=false; /files needs a sign-in that only exists in debug, so it's skipped).
# `precache` runs `view:cache` before serving; without it, `view:clear` runs.
# Results go to benchmarks/data/<label>.json; turn them into Markdown with scripts/bench/report.mjs.
set -euo pipefail

BIN=$(realpath "$1") LABEL=$2 MODE=$3 PRECACHE=${4:-}
cd "$(dirname "$0")/../.."

if [ "$MODE" = debug ]; then
    export APP_DEBUG=true APP_ENV=local
    ROUTES="/,/components,/runtime,/files"
    LOGIN=--login
else
    export APP_DEBUG=false APP_ENV=production
    ROUTES="/,/components,/runtime"
    LOGIN=
fi
export LOG_LEVEL=warn

# Builds from before the view cache have no `view:clear`.
"$BIN" view:clear >/dev/null 2>&1 || true
if [ "$PRECACHE" = precache ]; then
    "$BIN" view:cache >/dev/null
fi

"$BIN" serve >"storage/logs/bench-$LABEL.log" 2>&1 &
SERVER=$!
trap 'kill $SERVER 2>/dev/null || true' EXIT
until curl -s -o /dev/null "http://localhost:8000/up"; do sleep 0.5; done

node scripts/bench/routes.mjs --base "http://localhost:8000" --label "$LABEL" --routes "$ROUTES" $LOGIN \
    --out "benchmarks/data/$LABEL.json"
