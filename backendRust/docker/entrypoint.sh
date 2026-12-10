#!/bin/sh
set -e

# First boot on a fresh clone: without .env the app assumes production
# (migrate would then ask for confirmation).
if [ ! -f .env ]; then
    cp .env.example .env
fi

exec "$@"
