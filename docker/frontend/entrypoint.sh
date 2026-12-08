#!/bin/sh
set -e

# First boot on a fresh clone: install the locked dependencies.
if [ ! -d node_modules ]; then
    npm ci --no-fund --no-audit
fi

exec "$@"
